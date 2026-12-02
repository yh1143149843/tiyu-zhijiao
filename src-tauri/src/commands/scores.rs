use crate::Db;
use crate::models::{opt_str, ClassScoreRow, ClassSheetAllRow, ScoreEntry, ScoreRecord, ScoreSheetRow};
use rusqlite::params;
use tauri::State;

fn score_from_row(row: &rusqlite::Row) -> rusqlite::Result<ScoreRecord> {
    Ok(ScoreRecord {
        id: row.get(0)?,
        student_id: row.get(1)?,
        item_id: row.get(2)?,
        score_date: row.get(3)?,
        round: row.get(4)?,
        value: row.get(5)?,
        value2: row.get(6).unwrap_or(None),
        note: row.get(7)?,
        created_at: row.get(8)?,
    })
}

/// 批量保存成绩:同一学生同一项目同一天同一轮次已存在时覆盖更新
#[tauri::command]
pub fn save_scores(db: State<'_, Db>, entries: Vec<ScoreEntry>) -> Result<usize, String> {
    let mut conn = db.0.lock().map_err(|e| e.to_string())?;
    let tx = conn.transaction().map_err(|e| e.to_string())?;
    for e in &entries {
        let round = if e.round >= 1 { e.round } else { 1 };
        tx.execute(
            "INSERT INTO scores (student_id, item_id, score_date, round, value, value2, note)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
             ON CONFLICT(student_id, item_id, score_date, round)
             DO UPDATE SET value = excluded.value, value2 = excluded.value2, note = excluded.note",
            params![
                e.student_id,
                e.item_id,
                e.score_date,
                round,
                e.value,
                e.value2,
                opt_str(e.note.clone())
            ],
        )
        .map_err(|e| e.to_string())?;
    }
    tx.commit().map_err(|e| e.to_string())?;
    Ok(entries.len())
}

/// 学生某项目的全部历史成绩(按日期、轮次升序)
#[tauri::command]
pub fn list_student_history(
    db: State<'_, Db>,
    student_id: i64,
    item_id: i64,
) -> Result<Vec<ScoreRecord>, String> {
    let conn = db.inner().0.lock().map_err(|e| e.to_string())?;
    let mut stmt = conn
        .prepare(
            "SELECT id, student_id, item_id, score_date, round, value, value2, note, created_at
             FROM scores WHERE student_id = ?1 AND item_id = ?2
             ORDER BY score_date, round, id",
        )
        .map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map(params![student_id, item_id], |row| score_from_row(row))
        .map_err(|e| e.to_string())?;
    rows.collect::<rusqlite::Result<Vec<_>>>()
        .map_err(|e| e.to_string())
}

/// 班级某项目全部历次成绩(班级进步趋势用,含学生性别)
#[tauri::command]
pub fn list_class_scores(
    db: State<'_, Db>,
    class_id: i64,
    item_id: i64,
) -> Result<Vec<ClassScoreRow>, String> {
    let conn = db.inner().0.lock().map_err(|e| e.to_string())?;
    let mut stmt = conn
        .prepare(
            "SELECT s.id, s.gender, sc.score_date, sc.round, sc.value
             FROM scores sc
             JOIN students s ON s.id = sc.student_id
             WHERE sc.item_id = ?2 AND s.class_id = ?1 AND s.status = '在班'
             ORDER BY sc.score_date, sc.round, s.id",
        )
        .map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map(params![class_id, item_id], |row| {
            Ok(ClassScoreRow {
                student_id: row.get(0)?,
                gender: row.get(1)?,
                score_date: row.get(2)?,
                round: row.get(3)?,
                value: row.get(4)?,
            })
        })
        .map_err(|e| e.to_string())?;
    rows.collect::<rusqlite::Result<Vec<_>>>()
        .map_err(|e| e.to_string())
}

/// 班级成绩单:某班某项目某日期某轮次,每名学生一行(未录入的 value 为 null)
#[tauri::command]
pub fn list_class_sheet(
    db: State<'_, Db>,
    class_id: i64,
    item_id: i64,
    score_date: String,
    round: i64,
) -> Result<Vec<ScoreSheetRow>, String> {
    let conn = db.inner().0.lock().map_err(|e| e.to_string())?;
    let round = if round >= 1 { round } else { 1 };
    let mut stmt = conn
        .prepare(
            "SELECT s.id, s.student_no, s.name, s.gender, sc.value, sc.value2, sc.id
             FROM students s
             LEFT JOIN scores sc
               ON sc.student_id = s.id AND sc.item_id = ?2 AND sc.score_date = ?3 AND sc.round = ?4
             WHERE s.class_id = ?1 AND s.status = '在班'
             ORDER BY s.student_no, s.id",
        )
        .map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map(params![class_id, item_id, score_date, round], |row| {
            Ok(ScoreSheetRow {
                student_id: row.get(0)?,
                student_no: row.get(1)?,
                student_name: row.get(2)?,
                gender: row.get(3)?,
                value: row.get(4)?,
                value2: row.get(5).unwrap_or(None),
                score_id: row.get(6)?,
            })
        })
        .map_err(|e| e.to_string())?;
    rows.collect::<rusqlite::Result<Vec<_>>>()
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn delete_score(db: State<'_, Db>, id: i64) -> Result<(), String> {
    let conn = db.inner().0.lock().map_err(|e| e.to_string())?;
    conn.execute("DELETE FROM scores WHERE id = ?1", params![id])
        .map_err(|e| e.to_string())?;
    Ok(())
}

/// 班级全项目成绩单:每名学生 × 每个项目一行,
/// value 取该生该项目最新一条成绩(未录入为 None)。
/// 前端按学生分组渲染为透视表(学号 | 姓名 | 性别 | 项目1|标准分 | 项目2|标准分 ...)。
#[tauri::command]
pub fn list_class_sheet_all(
    db: State<'_, Db>,
    class_id: i64,
    round: Option<i64>,
) -> Result<Vec<ClassSheetAllRow>, String> {
    let conn = db.inner().0.lock().map_err(|e| e.to_string())?;
    let round_opt = round.map(|r| r.max(1));
    let mut stmt = conn
        .prepare(
            "SELECT s.id, s.student_no, s.name, s.gender,
                    it.id, it.name, it.unit, it.direction,
                    sc.value, sc.value2, sc.note, sc.score_date
             FROM students s
             CROSS JOIN items it
             LEFT JOIN scores sc ON sc.student_id = s.id AND sc.item_id = it.id
               AND sc.id = (SELECT MAX(s2.id) FROM scores s2
                            WHERE s2.student_id = s.id AND s2.item_id = it.id
                              AND (?2 IS NULL OR s2.round = ?2))
             WHERE s.class_id = ?1 AND s.status = '在班'
             ORDER BY s.student_no, s.id, it.sort, it.id",
        )
        .map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map(params![class_id, round_opt], |row| {
            Ok(ClassSheetAllRow {
                student_id: row.get(0)?,
                student_no: row.get(1)?,
                student_name: row.get(2)?,
                gender: row.get(3)?,
                item_id: row.get(4)?,
                item_name: row.get(5)?,
                unit: row.get(6)?,
                direction: row.get(7)?,
                value: row.get(8)?,
                value2: row.get(9).unwrap_or(None),
                note: row.get(10)?,
                score_date: row.get(11)?,
            })
        })
        .map_err(|e| e.to_string())?;
    rows.collect::<rusqlite::Result<Vec<_>>>()
        .map_err(|e| e.to_string())
}
