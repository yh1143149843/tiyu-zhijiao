use crate::Db;
use crate::models::{opt_str, StandardPayload, StandardRow};
use rusqlite::params;
use tauri::State;

fn standard_from_row(row: &rusqlite::Row) -> rusqlite::Result<StandardRow> {
    Ok(StandardRow {
        id: row.get(0)?,
        item_id: row.get(1)?,
        grade: row.get(2)?,
        gender: row.get(3)?,
        score: row.get(4)?,
        threshold: row.get(5)?,
        low: row.get(6)?,
    })
}

const STD_COLS: &str = "id, item_id, grade, gender, score, threshold, low";

/// 某项目的全部评分标准(按年级、性别、得分排序)
#[tauri::command]
pub fn list_standards(db: State<'_, Db>, item_id: i64) -> Result<Vec<StandardRow>, String> {
    let conn = db.inner().0.lock().map_err(|e| e.to_string())?;
    let mut stmt = conn
        .prepare(&format!(
            "SELECT {STD_COLS} FROM standards WHERE item_id = ?1 ORDER BY grade, gender, score DESC, low"
        ))
        .map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map(params![item_id], |row| standard_from_row(row))
        .map_err(|e| e.to_string())?;
    rows.collect::<rusqlite::Result<Vec<_>>>()
        .map_err(|e| e.to_string())
}

/// 新增一条标准(教师自定义项目/自定义标准时使用;区间型项目可传 low)
#[tauri::command]
pub fn add_standard(db: State<'_, Db>, payload: StandardPayload) -> Result<StandardRow, String> {
    let grade = opt_str(payload.grade).ok_or("年级不能为空")?;
    let gender = opt_str(payload.gender).ok_or("性别不能为空")?;
    if !matches!(gender.as_str(), "男" | "女") {
        return Err("性别只能是男或女".to_string());
    }
    if !(0..=100).contains(&payload.score) {
        return Err("得分档需在 0~100 之间".to_string());
    }
    let conn = db.inner().0.lock().map_err(|e| e.to_string())?;
    let insert = conn.execute(
        "INSERT INTO standards (item_id, grade, gender, score, threshold, low)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![
            payload.item_id,
            grade,
            gender,
            payload.score,
            payload.threshold,
            payload.low
        ],
    );
    if let Err(e) = insert {
        if is_constraint_violation(&e) {
            return Err("该年级、性别、得分档的标准已存在".to_string());
        }
        return Err(e.to_string());
    }
    let id = conn.last_insert_rowid();
    conn.query_row(
        &format!("SELECT {STD_COLS} FROM standards WHERE id = ?1"),
        params![id],
        |row| standard_from_row(row),
    )
    .map_err(|e| e.to_string())
}

/// 修改某条标准的达标线(教师可根据本校情况微调;区间型项目可同时传 low,
/// 需要">=下限"的档位(如 BMI 肥胖)传 threshold=None 即可)
#[tauri::command]
pub fn update_standard(
    db: State<'_, Db>,
    id: i64,
    threshold: Option<f64>,
    low: Option<f64>,
) -> Result<(), String> {
    let conn = db.inner().0.lock().map_err(|e| e.to_string())?;
    conn.execute(
        "UPDATE standards SET threshold = ?1, low = ?2 WHERE id = ?3",
        params![threshold, low, id],
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

/// 删除一条标准
#[tauri::command]
pub fn delete_standard(db: State<'_, Db>, id: i64) -> Result<(), String> {
    let conn = db.inner().0.lock().map_err(|e| e.to_string())?;
    conn.execute("DELETE FROM standards WHERE id = ?1", params![id])
        .map_err(|e| e.to_string())?;
    Ok(())
}

fn is_constraint_violation(e: &rusqlite::Error) -> bool {
    matches!(
        e,
        rusqlite::Error::SqliteFailure(ffi_err, _)
            if ffi_err.code == rusqlite::ErrorCode::ConstraintViolation
    )
}
