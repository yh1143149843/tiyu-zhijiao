use crate::Db;
use rusqlite::{params, Connection};
use tauri::State;
use std::process::Command;

/// 用系统默认程序打开本地文件(图片/文档/表格等),通过资源管理器,不经过 shell 解析
#[tauri::command]
pub fn open_local_file(path: String) -> Result<(), String> {
    let p = std::path::PathBuf::from(&path);
    if !p.exists() {
        return Err("文件不存在".to_string());
    }
    Command::new("explorer")
        .arg(&p)
        .spawn()
        .map_err(|e| format!("打开失败:{e}"))?;
    Ok(())
}

fn get_json(conn: &Connection, key: &str) -> Option<String> {
    conn.query_row(
        "SELECT value FROM app_settings WHERE key = ?1",
        params![key],
        |r| r.get(0),
    )
    .ok()
}

fn set_json(conn: &Connection, key: &str, value: &str) -> Result<(), String> {
    conn.execute(
        "INSERT INTO app_settings (key, value) VALUES (?1, ?2)
         ON CONFLICT(key) DO UPDATE SET value = excluded.value",
        params![key, value],
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

/// 导航板块顺序(板块 key 数组)。未设置时返回默认顺序
#[tauri::command]
pub fn get_menu_order(db: State<'_, Db>) -> Result<Vec<String>, String> {
    let conn = db.inner().0.lock().map_err(|e| e.to_string())?;
    Ok(get_json(&conn, "menu_order")
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_else(default_menu_order))
}

fn default_menu_order() -> Vec<String> {
    vec![
        "classes".into(),
        "scores".into(),
        "teaching-plans".into(),
        "teaching-summaries".into(),
        "teacher-profile".into(),
        "schedule".into(),
        "electives".into(),
        "teams".into(),
        "analytics".into(),
        "ai-assistant".into(),
        "settings".into(),
    ]
}

#[tauri::command]
pub fn save_menu_order(db: State<'_, Db>, order: Vec<String>) -> Result<Vec<String>, String> {
    let conn = db.inner().0.lock().map_err(|e| e.to_string())?;
    let json = serde_json::to_string(&order).map_err(|e| e.to_string())?;
    set_json(&conn, "menu_order", &json)?;
    Ok(order)
}

/// 课表空格行(在两节之间插入的空白备注行):[{after: 节次, text: 备注}]
#[tauri::command]
pub fn get_schedule_blanks(db: State<'_, Db>) -> Result<Vec<serde_json::Value>, String> {
    let conn = db.inner().0.lock().map_err(|e| e.to_string())?;
    Ok(get_json(&conn, "schedule_blanks")
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default())
}

#[tauri::command]
pub fn save_schedule_blanks(
    db: State<'_, Db>,
    blanks: Vec<serde_json::Value>,
) -> Result<Vec<serde_json::Value>, String> {
    let conn = db.inner().0.lock().map_err(|e| e.to_string())?;
    let json = serde_json::to_string(&blanks).map_err(|e| e.to_string())?;
    set_json(&conn, "schedule_blanks", &json)?;
    Ok(blanks)
}
