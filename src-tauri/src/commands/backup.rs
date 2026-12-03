use crate::Db;
use crate::models::{
    Backup, BackupClass, BackupItem, BackupScore, BackupStudent,
};
use rusqlite::{params, Connection};
use std::time::{SystemTime, UNIX_EPOCH};
use tauri::{AppHandle, State};
use tauri_plugin_dialog::DialogExt;

fn now_stamp() -> String {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs().to_string())
        .unwrap_or_else(|_| "0".to_string())
}

fn dump_backup(conn: &Connection) -> Result<Backup, String> {
    let classes = {
        let mut stmt = conn
            .prepare(
                "SELECT id, name, grade, semester, created_at,
                 teacher_name, teacher_phone, counselor_name, counselor_phone
                 FROM classes ORDER BY id",
            )
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map([], |row| {
                Ok(BackupClass {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    grade: row.get(2)?,
                    semester: row.get(3)?,
                    created_at: row.get(4)?,
                    teacher_name: row.get(5)?,
                    teacher_phone: row.get(6)?,
                    counselor_name: row.get(7)?,
                    counselor_phone: row.get(8)?,
                })
            })
            .map_err(|e| e.to_string())?;
        rows.collect::<rusqlite::Result<Vec<_>>>()
            .map_err(|e| e.to_string())?
    };
    let students = {
        let mut stmt = conn
            .prepare(
                "SELECT id, class_id, student_no, name, gender, note, status, created_at, identity_number, height_cm, weight_kg
                 FROM students ORDER BY id",
            )
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map([], |row| {
                Ok(BackupStudent {
                    id: row.get(0)?,
                    class_id: row.get(1)?,
                    student_no: row.get(2)?,
                    name: row.get(3)?,
                    gender: row.get(4)?,
                    note: row.get(5)?,
                    status: row.get(6)?,
                    created_at: row.get(7)?,
                    identity_number: row.get(8)?,
                    height_cm: row.get(9)?,
                    weight_kg: row.get(10)?,
                })
            })
            .map_err(|e| e.to_string())?;
        rows.collect::<rusqlite::Result<Vec<_>>>()
            .map_err(|e| e.to_string())?
    };
    let items = {
        let mut stmt = conn
            .prepare(
                "SELECT id, name, unit, category, sort, direction, bonus_interval, bonus_max, multi_value
                 FROM items ORDER BY id",
            )
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map([], |row| {
                Ok(BackupItem {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    unit: row.get(2)?,
                    category: row.get(3)?,
                    sort: row.get(4)?,
                    direction: row.get(5)?,
                    bonus_interval: row.get(6)?,
                    bonus_max: row.get(7)?,
                    multi_value: row.get(8).unwrap_or(0),
                })
            })
            .map_err(|e| e.to_string())?;
        rows.collect::<rusqlite::Result<Vec<_>>>()
            .map_err(|e| e.to_string())?
    };
    let scores = {
        let mut stmt = conn
            .prepare(
                "SELECT id, student_id, item_id, score_date, value, value2, note, created_at
                 FROM scores ORDER BY id",
            )
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map([], |row| {
                Ok(BackupScore {
                    id: row.get(0)?,
                    student_id: row.get(1)?,
                    item_id: row.get(2)?,
                    score_date: row.get(3)?,
                    value: row.get(4)?,
                    value2: row.get(5).unwrap_or(None),
                    note: row.get(6)?,
                    created_at: row.get(7)?,
                })
            })
            .map_err(|e| e.to_string())?;
        rows.collect::<rusqlite::Result<Vec<_>>>()
            .map_err(|e| e.to_string())?
    };
    Ok(Backup {
        version: 1,
        exported_at: now_stamp(),
        classes,
        students,
        items,
        scores,
    })
}

/// 导出全部数据为 JSON 备份文件(弹出保存对话框)
#[tauri::command]
pub fn export_backup(app: AppHandle, db: State<'_, Db>) -> Result<String, String> {
    let conn = db.inner().0.lock().map_err(|e| e.to_string())?;
    let backup = dump_backup(&conn)?;
    drop(conn);
    let json = serde_json::to_string_pretty(&backup).map_err(|e| e.to_string())?;

    let default_name = format!("tiyu_zhijiao_backup_{}.json", now_stamp());
    let file_path = app
        .dialog()
        .file()
        .set_file_name(&default_name)
        .add_filter("JSON 备份", &["json"])
        .blocking_save_file();

    match file_path {
        Some(fp) => {
            let path = match fp {
                tauri_plugin_dialog::FilePath::Path(p) => p,
                tauri_plugin_dialog::FilePath::Url(_) => {
                    return Err("不支持保存到网络位置".to_string())
                }
            };
            std::fs::write(&path, json).map_err(|e| e.to_string())?;
            Ok(path.to_string_lossy().to_string())
        }
        None => Err("已取消导出".to_string()),
    }
}

/// 从备份 JSON 恢复(弹出打开对话框,恢复前自动覆盖当前数据)
#[tauri::command]
pub fn import_backup(app: AppHandle, db: State<'_, Db>) -> Result<String, String> {
    let file_path = app
        .dialog()
        .file()
        .add_filter("JSON 备份", &["json"])
        .blocking_pick_file();

    let Some(fp) = file_path else {
        return Err("已取消恢复".to_string());
    };
    let path = match fp {
        tauri_plugin_dialog::FilePath::Path(p) => p,
        tauri_plugin_dialog::FilePath::Url(_) => {
            return Err("不支持从网络位置恢复".to_string())
        }
    };

    let raw = std::fs::read_to_string(&path).map_err(|e| format!("读取备份失败:{e}"))?;
    let backup: Backup =
        serde_json::from_str(&raw).map_err(|e| format!("备份文件格式不正确:{e}"))?;

    let mut conn = db.0.lock().map_err(|e| e.to_string())?;
    let tx = conn.transaction().map_err(|e| e.to_string())?;

    // 清空旧数据(注意外键删除顺序)
    tx.execute_batch("DELETE FROM scores; DELETE FROM students; DELETE FROM items; DELETE FROM classes;")
        .map_err(|e| e.to_string())?;

    for c in &backup.classes {
        tx.execute(
            "INSERT INTO classes (id, name, grade, semester, created_at,
             teacher_name, teacher_phone, counselor_name, counselor_phone)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            params![
                c.id,
                c.name,
                c.grade,
                c.semester,
                c.created_at,
                c.teacher_name,
                c.teacher_phone,
                c.counselor_name,
                c.counselor_phone
            ],
        )
        .map_err(|e| e.to_string())?;
    }
    for s in &backup.students {
        tx.execute(
            "INSERT INTO students (id, class_id, student_no, name, gender, note, status, created_at, identity_number, height_cm, weight_kg)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
            params![s.id, s.class_id, s.student_no, s.name, s.gender, s.note, s.status, s.created_at, s.identity_number, s.height_cm, s.weight_kg],
        )
        .map_err(|e| e.to_string())?;
    }
    for i in &backup.items {
        let direction = if i.direction.is_empty() {
            "up".to_string()
        } else {
            i.direction.clone()
        };
        tx.execute(
            "INSERT INTO items (id, name, unit, category, sort, direction, bonus_interval, bonus_max, multi_value)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            params![
                i.id,
                i.name,
                i.unit,
                i.category,
                i.sort,
                direction,
                i.bonus_interval,
                i.bonus_max,
                i.multi_value
            ],
        )
        .map_err(|e| e.to_string())?;
    }
    for sc in &backup.scores {
        tx.execute(
            "INSERT INTO scores (id, student_id, item_id, score_date, value, value2, note, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![
                sc.id,
                sc.student_id,
                sc.item_id,
                sc.score_date,
                sc.value,
                sc.value2,
                sc.note,
                sc.created_at
            ],
        )
        .map_err(|e| e.to_string())?;
    }

    tx.commit().map_err(|e| e.to_string())?;

    Ok(format!(
        "恢复完成:{} 个班级、{} 名学生、{} 个项目、{} 条成绩",
        backup.classes.len(),
        backup.students.len(),
        backup.items.len(),
        backup.scores.len()
    ))
}
