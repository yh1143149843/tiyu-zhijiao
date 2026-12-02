use crate::Db;
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use tauri::State;

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Class { id: String, name: String, grade: Option<String> }
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Student { id: String, class_id: String, number: String, name: String, gender: Option<String> }
#[derive(Serialize, Deserialize)]
struct Slot { day: i64, period: i64, subject: String, detail: String }
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Score { student_id: String, item: String, date: String, value: f64, round: i64 }
#[derive(Serialize, Deserialize)]
pub struct Snapshot { version: u8, slots: Vec<Slot>, classes: Vec<Class>, students: Vec<Student>, scores: Vec<Score> }

const ITEMS: [(&str, &str); 6] = [
    ("跳绳", "1分钟跳绳"), ("50米跑", "50米跑"), ("坐位体前屈", "坐位体前屈"),
    ("立定跳远", "立定跳远"), ("肺活量", "肺活量"), ("仰卧起坐", "1分钟仰卧起坐"),
];
const MAP_KEY: &str = "device_sync_ids";

#[derive(Default, Serialize, Deserialize)]
struct Ids { classes: HashMap<i64, String>, students: HashMap<i64, String> }

fn load_ids(conn: &Connection) -> Result<Ids, String> {
    let raw: Option<String> = conn.query_row("SELECT value FROM app_settings WHERE key=?1", [MAP_KEY], |r| r.get(0))
        .optional().map_err(|e| e.to_string())?;
    raw.map_or_else(|| Ok(Ids::default()), |s| serde_json::from_str(&s).map_err(|e| e.to_string()))
}
fn save_ids(conn: &Connection, ids: &Ids) -> Result<(), String> {
    let payload = serde_json::to_string(ids).map_err(|e| e.to_string())?;
    conn.execute("INSERT INTO app_settings(key,value)VALUES(?1,?2) ON CONFLICT(key) DO UPDATE SET value=excluded.value",
        params![MAP_KEY,payload]).map_err(|e| e.to_string())?;
    Ok(())
}
fn wire_id(map: &mut HashMap<i64, String>, id: i64) -> Result<String, String> {
    if let Some(value) = map.get(&id) { return Ok(value.clone()); }
    let mut bytes = [0u8; 16];
    getrandom::fill(&mut bytes).map_err(|e| e.to_string())?;
    let key = bytes.iter().map(|b| format!("{b:02x}")).collect::<String>();
    map.insert(id, key.clone());
    Ok(key)
}
fn query<R>(conn: &Connection, sql: &str, make: impl FnMut(&rusqlite::Row<'_>) -> rusqlite::Result<R>) -> Result<Vec<R>, String> {
    let mut stmt = conn.prepare(sql).map_err(|e| e.to_string())?;
    let rows = stmt.query_map([], make).map_err(|e| e.to_string())?;
    rows.collect::<rusqlite::Result<Vec<_>>>().map_err(|e| e.to_string())
}
fn mapped_item(name: &str) -> Option<&'static str> {
    ITEMS.iter().find(|(mobile, desktop)| *mobile == name || *desktop == name).map(|(mobile, _)| *mobile)
}

#[tauri::command]
pub fn sync_export(db: State<'_, Db>) -> Result<Snapshot, String> {
    let conn = db.0.lock().map_err(|e| e.to_string())?;
    let mut ids = load_ids(&conn)?;
    let mut classes = Vec::new();
    for (id, name, grade) in query(&conn, "SELECT id,name,grade FROM classes ORDER BY id", |r| Ok((r.get(0)?,r.get(1)?,r.get(2)?)))? {
        classes.push(Class { id: wire_id(&mut ids.classes,id)?, name, grade });
    }
    let mut students = Vec::new();
    let mut numbers = HashSet::new();
    for (id, class, mut number, name, gender) in query(&conn,
        "SELECT id,class_id,COALESCE(NULLIF(trim(student_no),''),'W-'||id),name,gender FROM students WHERE status='在班' ORDER BY id",
        |r| Ok((r.get::<_,i64>(0)?,r.get::<_,i64>(1)?,r.get::<_,String>(2)?,r.get(3)?,r.get(4)?)))? {
        if !numbers.insert((class,number.clone())) { number = format!("W-{id}"); }
        students.push(Student { id: wire_id(&mut ids.students,id)?, class_id: ids.classes[&class].clone(), number, name, gender });
    }
    let active: HashSet<_> = students.iter().map(|row| row.id.as_str()).collect();
    let mut scores = Vec::new();
    let mut score_keys = HashSet::new();
    for (id,item,date,value,round) in query(&conn,
        "SELECT s.student_id,i.name,s.score_date,s.value,s.round FROM scores s JOIN items i ON i.id=s.item_id ORDER BY s.id",
        |r| Ok((r.get::<_,i64>(0)?,r.get::<_,String>(1)?,r.get::<_,String>(2)?,r.get::<_,f64>(3)?,r.get::<_,i64>(4)?)))? {
        if let (Some(id),Some(item)) = (ids.students.get(&id),mapped_item(&item)) {
            if active.contains(id.as_str()) && score_keys.insert((id.clone(),item,date.clone(),round)) {
                scores.push(Score { student_id:id.clone(), item:item.into(), date,value,round });
            }
        }
    }
    let slots = query(&conn,
        "SELECT day_of_week,period,subject,trim(class_name||' '||location||' '||note) FROM schedule_cells WHERE trim(subject)<>''",
        |r| Ok(Slot {day:r.get(0)?,period:r.get(1)?,subject:r.get(2)?,detail:r.get(3)?}))?;
    save_ids(&conn,&ids)?;
    Ok(Snapshot {version:1, slots,classes,students,scores})
}

fn find_id(map: &HashMap<i64,String>, key: &str) -> Option<i64> {
    map.iter().find_map(|(id, remote)| (remote == key).then_some(*id))
}

#[tauri::command]
pub fn sync_import(db: State<'_, Db>, input: Snapshot) -> Result<usize, String> {
    if input.version != 1 || input.students.len() > 20000 || input.scores.len() > 20000
        || input.classes.len() > 20000 || input.slots.len() > 140
    { return Err("不支持此云端快照。".into()); }
    let mut conn = db.0.lock().map_err(|e| e.to_string())?;
    let tx = conn.transaction().map_err(|e| e.to_string())?;
    let mut ids = load_ids(&tx)?;
    let mut classes = HashMap::new();
    let mut students = HashMap::new();
    for class in &input.classes {
        if class.id.is_empty() || class.name.trim().is_empty() || classes.contains_key(&class.id) {
            return Err("云端班级数据无效。".into());
        }
        let known = find_id(&ids.classes,&class.id).map_or(Ok(None), |id| {
            tx.query_row("SELECT id FROM classes WHERE id=?1",[id],|r|r.get::<_,i64>(0)).optional()
        }).map_err(|e| e.to_string())?;
        let id = if let Some(id) = known {
            tx.execute("UPDATE classes SET name=?1,grade=COALESCE(?2,grade) WHERE id=?3",params![class.name,class.grade,id]).map_err(|e|e.to_string())?;
            id
        } else {
            tx.execute("INSERT INTO classes(name,grade) VALUES(?1,?2)", params![class.name,class.grade]).map_err(|e|e.to_string())?;
            tx.last_insert_rowid()
        };
        ids.classes.insert(id,class.id.clone());
        classes.insert(class.id.clone(),id);
    }
    for student in &input.students {
        let class = classes.get(&student.class_id).ok_or("学生所属班级缺失。")?;
        if student.id.is_empty() || student.name.trim().is_empty() || students.contains_key(&student.id) {
            return Err("云端学生数据无效。".into());
        }
        let gender = student.gender.as_deref().filter(|v| matches!(*v,"男"|"女"));
        let known = find_id(&ids.students,&student.id).map_or(Ok(None), |id| {
            tx.query_row("SELECT id FROM students WHERE id=?1",[id],|r|r.get::<_,i64>(0)).optional()
        }).map_err(|e| e.to_string())?;
        let id = if let Some(id) = known {
            tx.execute("UPDATE students SET class_id=?1,student_no=?2,name=?3,gender=COALESCE(?4,gender) WHERE id=?5",
                params![class,student.number,student.name,gender,id]).map_err(|e|e.to_string())?;
            id
        } else {
            tx.execute("INSERT INTO students(class_id,student_no,name,gender) VALUES(?1,?2,?3,?4)",
                params![class,student.number,student.name,gender]).map_err(|e|e.to_string())?;
            tx.last_insert_rowid()
        };
        ids.students.insert(id,student.id.clone());
        students.insert(student.id.clone(),id);
    }
    for slot in &input.slots {
        if !(1..=7).contains(&slot.day) || !(1..=20).contains(&slot.period) || slot.subject.trim().is_empty() {
            return Err("云端课表数据无效。".into());
        }
        // Keep desktop fields when the round-trip text already matches.
        tx.execute("INSERT INTO schedule_cells(day_of_week,period,subject,note)VALUES(?1,?2,?3,?4)
          ON CONFLICT(day_of_week,period) DO UPDATE SET subject=excluded.subject,
          note=CASE WHEN trim(class_name||' '||location||' '||note)=excluded.note THEN note ELSE excluded.note END,
          class_name=CASE WHEN trim(class_name||' '||location||' '||note)=excluded.note THEN class_name ELSE '' END,
          location=CASE WHEN trim(class_name||' '||location||' '||note)=excluded.note THEN location ELSE '' END",
          params![slot.day,slot.period,slot.subject,slot.detail]).map_err(|e|e.to_string())?;
    }
    for score in &input.scores {
        if !score.value.is_finite() || score.value<0.0 || !(1..=99).contains(&score.round) || score.date.len()!=10 {
            return Err("云端成绩数据无效。".into());
        }
        let student = students.get(&score.student_id).ok_or("成绩对应学生缺失。")?;
        let (_, desktop) = ITEMS.iter().find(|(mobile,_)| *mobile == score.item).ok_or("不支持这个体测项目。")?;
        let item: i64 = tx.query_row("SELECT id FROM items WHERE name IN (?1,?2) ORDER BY name=?1 DESC LIMIT 1",
            params![desktop,score.item], |r|r.get(0)).map_err(|e|e.to_string())?;
        tx.execute("INSERT INTO scores(student_id,item_id,score_date,round,value)VALUES(?1,?2,?3,?4,?5)
          ON CONFLICT(student_id,item_id,score_date,round) DO UPDATE SET value=excluded.value",
          params![student,item,score.date,score.round,score.value]).map_err(|e|e.to_string())?;
    }
    save_ids(&tx,&ids)?;
    tx.commit().map_err(|e|e.to_string())?;
    Ok(input.classes.len()+input.students.len()+input.slots.len()+input.scores.len())
}
