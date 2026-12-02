use crate::Db;
use crate::models::{opt_str, Class, ClassPayload};
use rusqlite::{params, Connection};
use tauri::State;

fn class_from_row(row: &rusqlite::Row) -> rusqlite::Result<Class> {
    Ok(Class {
        id: row.get(0)?,
        name: row.get(1)?,
        grade: row.get(2)?,
        semester: row.get(3)?,
        student_count: row.get(4)?,
        last_score_date: row.get(5)?,
        created_at: row.get(6)?,
        teacher_name: row.get(7)?,
        teacher_phone: row.get(8)?,
        counselor_name: row.get(9)?,
        counselor_phone: row.get(10)?,
    })
}

const CLASS_SELECT: &str = "SELECT c.id, c.name, c.grade, c.semester,
    (SELECT COUNT(*) FROM students s WHERE s.class_id = c.id AND s.status = '在班'),
    (SELECT MAX(sc.score_date) FROM scores sc JOIN students s2 ON s2.id = sc.student_id WHERE s2.class_id = c.id),
    c.created_at,
    c.teacher_name, c.teacher_phone, c.counselor_name, c.counselor_phone
    FROM classes c";

fn fetch_class(conn: &Connection, id: i64) -> Result<Class, String> {
    conn.query_row(
        &format!("{CLASS_SELECT} WHERE c.id = ?1"),
        params![id],
        |row| class_from_row(row),
    )
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn list_classes(db: State<'_, Db>) -> Result<Vec<Class>, String> {
    let conn = db.inner().0.lock().map_err(|e| e.to_string())?;
    let mut stmt = conn
        .prepare(&format!("{CLASS_SELECT} ORDER BY c.id DESC"))
        .map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map([], |row| class_from_row(row))
        .map_err(|e| e.to_string())?;
    rows.collect::<rusqlite::Result<Vec<_>>>()
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn create_class(db: State<'_, Db>, payload: ClassPayload) -> Result<Class, String> {
    let name = payload.name.trim().to_string();
    if name.is_empty() {
        return Err("班级名称不能为空".to_string());
    }
    let grade = opt_str(payload.grade);
    let semester = opt_str(payload.semester);
    let teacher_name = opt_str(payload.teacher_name.unwrap_or_default());
    let teacher_phone = opt_str(payload.teacher_phone.unwrap_or_default());
    let counselor_name = opt_str(payload.counselor_name.unwrap_or_default());
    let counselor_phone = opt_str(payload.counselor_phone.unwrap_or_default());
    let conn = db.inner().0.lock().map_err(|e| e.to_string())?;
    conn.execute(
        "INSERT INTO classes (name, grade, semester, teacher_name, teacher_phone, counselor_name, counselor_phone)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        params![name, grade, semester, teacher_name, teacher_phone, counselor_name, counselor_phone],
    )
    .map_err(|e| e.to_string())?;
    let id = conn.last_insert_rowid();
    fetch_class(&conn, id)
}

#[tauri::command]
pub fn update_class(
    db: State<'_, Db>,
    id: i64,
    payload: ClassPayload,
) -> Result<Class, String> {
    let name = payload.name.trim().to_string();
    if name.is_empty() {
        return Err("班级名称不能为空".to_string());
    }
    let grade = opt_str(payload.grade);
    let semester = opt_str(payload.semester);
    let teacher_name = opt_str(payload.teacher_name.unwrap_or_default());
    let teacher_phone = opt_str(payload.teacher_phone.unwrap_or_default());
    let counselor_name = opt_str(payload.counselor_name.unwrap_or_default());
    let counselor_phone = opt_str(payload.counselor_phone.unwrap_or_default());
    let conn = db.inner().0.lock().map_err(|e| e.to_string())?;
    let affected = conn
        .execute(
            "UPDATE classes SET name = ?1, grade = ?2, semester = ?3,
             teacher_name = ?4, teacher_phone = ?5, counselor_name = ?6, counselor_phone = ?7
             WHERE id = ?8",
            params![name, grade, semester, teacher_name, teacher_phone, counselor_name, counselor_phone, id],
        )
        .map_err(|e| e.to_string())?;
    if affected == 0 {
        return Err("班级不存在".to_string());
    }
    fetch_class(&conn, id)
}

#[tauri::command]
pub fn delete_class(db: State<'_, Db>, id: i64) -> Result<(), String> {
    let conn = db.inner().0.lock().map_err(|e| e.to_string())?;
    conn.execute("DELETE FROM classes WHERE id = ?1", params![id])
        .map_err(|e| e.to_string())?;
    Ok(())
}
