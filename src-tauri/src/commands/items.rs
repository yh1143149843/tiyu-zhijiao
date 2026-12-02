use crate::Db;
use crate::models::{opt_str, Item, ItemPayload};
use rusqlite::{params, Connection};
use tauri::State;

fn item_from_row(row: &rusqlite::Row) -> rusqlite::Result<Item> {
    Ok(Item {
        id: row.get(0)?,
        name: row.get(1)?,
        unit: row.get(2)?,
        category: row.get(3)?,
        sort: row.get(4)?,
        direction: row.get(5)?,
        bonus_interval: row.get(6)?,
        bonus_max: row.get(7)?,
        enabled: row.get(8)?,
        multi_value: row.get(9).unwrap_or(0),
    })
}

fn fetch_item(conn: &Connection, id: i64) -> Result<Item, String> {
    conn.query_row(
        "SELECT id, name, unit, category, sort, direction, bonus_interval, bonus_max, enabled, multi_value
         FROM items WHERE id = ?1",
        params![id],
        |row| item_from_row(row),
    )
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn list_items(db: State<'_, Db>) -> Result<Vec<Item>, String> {
    let conn = db.inner().0.lock().map_err(|e| e.to_string())?;
    let mut stmt = conn
        .prepare(
            "SELECT id, name, unit, category, sort, direction, bonus_interval, bonus_max, enabled, multi_value
             FROM items ORDER BY sort, id",
        )
        .map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map([], |row| item_from_row(row))
        .map_err(|e| e.to_string())?;
    rows.collect::<rusqlite::Result<Vec<_>>>()
        .map_err(|e| e.to_string())
}

/// 启用/停用项目:停用后不出现在成绩录入/成绩单/趋势,数据和标准保留,可随时恢复
#[tauri::command]
pub fn set_item_enabled(db: State<'_, Db>, id: i64, enabled: bool) -> Result<Item, String> {
    let conn = db.inner().0.lock().map_err(|e| e.to_string())?;
    conn.execute(
        "UPDATE items SET enabled = ?1 WHERE id = ?2",
        params![if enabled { 1 } else { 0 }, id],
    )
    .map_err(|e| e.to_string())?;
    fetch_item(&conn, id)
}

fn normalize_direction(d: &str) -> Result<String, String> {
    match d.trim() {
        "up" => Ok("up".to_string()),
        "down" => Ok("down".to_string()),
        "range" => Ok("range".to_string()),
        _ => Err("评分方向只能是 up(越高越好)、down(越低越好)或 range(区间达标)".to_string()),
    }
}

#[tauri::command]
pub fn create_item(db: State<'_, Db>, payload: ItemPayload) -> Result<Item, String> {
    let name = payload.name.trim().to_string();
    if name.is_empty() {
        return Err("项目名称不能为空".to_string());
    }
    let unit = opt_str(payload.unit);
    let category = opt_str(payload.category);
    let direction = normalize_direction(&payload.direction)?;
    let multi_value = if payload.multi_value == 1 { 1 } else { 0 };
    let conn = db.inner().0.lock().map_err(|e| e.to_string())?;
    let max_sort: i64 = conn
        .query_row("SELECT COALESCE(MAX(sort), 0) FROM items", [], |r| r.get(0))
        .map_err(|e| e.to_string())?;
    let insert = conn.execute(
        "INSERT INTO items (name, unit, category, sort, direction, bonus_interval, bonus_max, multi_value)
         VALUES (?1, ?2, ?3, ?4, ?5, NULL, NULL, ?6)",
        params![name, unit, category, max_sort + 1, direction, multi_value],
    );
    if let Err(e) = insert {
        if is_constraint_violation(&e) {
            return Err("已存在同名项目".to_string());
        }
        return Err(e.to_string());
    }
    let id = conn.last_insert_rowid();
    fetch_item(&conn, id)
}

/// 编辑项目:名称、单位、分类、评分方向、是否双值(左眼/右眼)
#[tauri::command]
pub fn update_item(
    db: State<'_, Db>,
    id: i64,
    name: String,
    unit: String,
    category: String,
    direction: String,
    multi_value: i64,
) -> Result<Item, String> {
    let name = name.trim().to_string();
    if name.is_empty() {
        return Err("项目名称不能为空".to_string());
    }
    let unit = opt_str(unit);
    let category = opt_str(category);
    let direction = normalize_direction(&direction)?;
    let multi_value = if multi_value == 1 { 1 } else { 0 };
    let conn = db.inner().0.lock().map_err(|e| e.to_string())?;
    let upd = conn.execute(
        "UPDATE items SET name = ?1, unit = ?2, category = ?3, direction = ?4, multi_value = ?5 WHERE id = ?6",
        params![name, unit, category, direction, multi_value, id],
    );
    if let Err(e) = upd {
        if is_constraint_violation(&e) {
            return Err("已存在同名项目".to_string());
        }
        return Err(e.to_string());
    }
    fetch_item(&conn, id)
}

#[tauri::command]
pub fn delete_item(db: State<'_, Db>, id: i64) -> Result<(), String> {
    let conn = db.inner().0.lock().map_err(|e| e.to_string())?;
    let used: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM scores WHERE item_id = ?1",
            params![id],
            |r| r.get(0),
        )
        .map_err(|e| e.to_string())?;
    if used > 0 {
        return Err("该项目已有成绩记录,为防止误删数据,禁止删除".to_string());
    }
    conn.execute("DELETE FROM items WHERE id = ?1", params![id])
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
