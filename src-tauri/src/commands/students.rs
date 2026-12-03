use crate::Db;
use crate::models::{opt_str, Student, StudentPayload};
use rusqlite::{params, Connection};
use tauri::State;

fn student_from_row(row: &rusqlite::Row) -> rusqlite::Result<Student> {
    Ok(Student {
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
}

fn fetch_student(conn: &Connection, id: i64) -> Result<Student, String> {
    conn.query_row(
        "SELECT id, class_id, student_no, name, gender, note, status, created_at, identity_number, height_cm, weight_kg
         FROM students WHERE id = ?1",
        params![id],
        |row| student_from_row(row),
    )
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn list_students(db: State<'_, Db>, class_id: i64) -> Result<Vec<Student>, String> {
    let conn = db.inner().0.lock().map_err(|e| e.to_string())?;
    let mut stmt = conn
        .prepare(
            "SELECT id, class_id, student_no, name, gender, note, status, created_at, identity_number, height_cm, weight_kg
             FROM students WHERE class_id = ?1 ORDER BY CASE WHEN student_no <> '' AND student_no NOT GLOB '*[^0-9]*' THEN CAST(student_no AS INTEGER) END NULLS LAST, student_no, id",
        )
        .map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map(params![class_id], |row| student_from_row(row))
        .map_err(|e| e.to_string())?;
    rows.collect::<rusqlite::Result<Vec<_>>>()
        .map_err(|e| e.to_string())
}

fn measurement(raw: Option<&str>, label: &str) -> Result<Option<f64>, String> {
    let Some(text) = raw.map(str::trim).filter(|text| !text.is_empty()) else { return Ok(None); };
    let value = text.parse::<f64>().map_err(|_| format!("{label}请输入数字"))?;
    if !value.is_finite() || value <= 0.0 { return Err(format!("{label}须大于 0")); }
    Ok(Some(value))
}

#[tauri::command]
pub fn create_student(
    db: State<'_, Db>,
    payload: StudentPayload,
) -> Result<Student, String> {
    let name = payload.name.trim().to_string();
    if name.is_empty() {
        return Err("学生姓名不能为空".to_string());
    }
    let student_no = opt_str(payload.student_no);
    let gender = opt_str(payload.gender);
    let note = opt_str(payload.note);
    let height = measurement(payload.height_cm.as_deref(), "身高")?;
    let weight = measurement(payload.weight_kg.as_deref(), "体重")?;
    let conn = db.inner().0.lock().map_err(|e| e.to_string())?;
    conn.execute(
        "INSERT INTO students (class_id, student_no, name, gender, note, identity_number, height_cm, weight_kg)
         VALUES (?1, ?2, ?3, ?4, ?5, NULLIF(TRIM(?6), ''), ?7, ?8)",
        params![payload.class_id, student_no, name, gender, note, payload.identity_number, height, weight],
    )
    .map_err(|e| e.to_string())?;
    let id = conn.last_insert_rowid();
    fetch_student(&conn, id)
}

#[tauri::command]
pub fn update_student(
    db: State<'_, Db>,
    id: i64,
    payload: StudentPayload,
) -> Result<Student, String> {
    let name = payload.name.trim().to_string();
    if name.is_empty() {
        return Err("学生姓名不能为空".to_string());
    }
    let student_no = opt_str(payload.student_no);
    let gender = opt_str(payload.gender);
    let note = opt_str(payload.note);
    let height = measurement(payload.height_cm.as_deref(), "身高")?;
    let weight = measurement(payload.weight_kg.as_deref(), "体重")?;
    let conn = db.inner().0.lock().map_err(|e| e.to_string())?;
    let affected = conn
        .execute(
            "UPDATE students SET class_id = ?1, student_no = ?2, name = ?3, gender = ?4, note = ?5,
             identity_number = CASE WHEN ?7 IS NULL THEN identity_number ELSE NULLIF(TRIM(?7), '') END,
             height_cm = CASE WHEN ?8 THEN ?9 ELSE height_cm END,
             weight_kg = CASE WHEN ?10 THEN ?11 ELSE weight_kg END
             WHERE id = ?6",
            params![payload.class_id, student_no, name, gender, note, id, payload.identity_number, payload.height_cm.is_some(), height, payload.weight_kg.is_some(), weight],
        )
        .map_err(|e| e.to_string())?;
    if affected == 0 {
        return Err("学生不存在".to_string());
    }
    fetch_student(&conn, id)
}

#[tauri::command]
pub fn delete_student(db: State<'_, Db>, id: i64) -> Result<(), String> {
    let conn = db.inner().0.lock().map_err(|e| e.to_string())?;
    conn.execute("DELETE FROM students WHERE id = ?1", params![id])
        .map_err(|e| e.to_string())?;
    Ok(())
}
