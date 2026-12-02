use crate::Db;
use crate::models::{TeachingDoc, TeachingDocFile, TeachingDocPayload};
use rusqlite::{params, Connection};
use std::fs;
use std::path::PathBuf;
use tauri::{AppHandle, Manager, State};
use tauri_plugin_dialog::DialogExt;

/// 附件目录:app_data/teaching_docs/
fn docs_dir(app: &AppHandle) -> Result<PathBuf, String> {
    let dir = app
        .path()
        .app_data_dir()
        .map_err(|e| e.to_string())?
        .join("teaching_docs");
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    Ok(dir)
}

fn file_from_row(row: &rusqlite::Row) -> rusqlite::Result<TeachingDocFile> {
    Ok(TeachingDocFile {
        id: row.get(0)?,
        doc_kind: row.get(1)?,
        doc_id: row.get(2)?,
        file_name: row.get(3)?,
        stored_name: row.get(4)?,
        file_type: row.get(5)?,
        uploaded_at: row.get(6)?,
    })
}

/// 上传一个文档/图片到指定教学计划或总结(任意格式,原样保存)
#[tauri::command]
pub fn upload_doc_file(
    app: AppHandle,
    db: State<'_, Db>,
    kind: String,
    doc_id: i64,
    source_path: String,
) -> Result<TeachingDocFile, String> {
    table_for(&kind)?;
    let src = PathBuf::from(&source_path);
    if !src.exists() {
        return Err("文件不存在".to_string());
    }
    let file_name = src
        .file_name()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| "文档".to_string());
    let ext = src
        .extension()
        .map(|e| e.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    let ts = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    let stored = format!("{ts}_{file_name}");
    let dir = docs_dir(&app)?;
    fs::copy(&src, dir.join(&stored)).map_err(|e| format!("复制失败:{e}"))?;
    let conn = db.inner().0.lock().map_err(|e| e.to_string())?;
    conn.execute(
        "INSERT INTO teaching_doc_files (doc_kind, doc_id, file_name, stored_name, file_type)
         VALUES (?1, ?2, ?3, ?4, ?5)",
        params![kind, doc_id, file_name, stored, ext],
    )
    .map_err(|e| e.to_string())?;
    let id = conn.last_insert_rowid();
    conn.query_row(
        "SELECT id, doc_kind, doc_id, file_name, stored_name, file_type, uploaded_at
         FROM teaching_doc_files WHERE id = ?1",
        params![id],
        |row| file_from_row(row),
    )
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn list_doc_files(
    db: State<'_, Db>,
    kind: String,
    doc_id: i64,
) -> Result<Vec<TeachingDocFile>, String> {
    let conn = db.inner().0.lock().map_err(|e| e.to_string())?;
    let mut stmt = conn
        .prepare(
            "SELECT id, doc_kind, doc_id, file_name, stored_name, file_type, uploaded_at
             FROM teaching_doc_files WHERE doc_kind = ?1 AND doc_id = ?2 ORDER BY id",
        )
        .map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map(params![kind, doc_id], |row| file_from_row(row))
        .map_err(|e| e.to_string())?;
    rows.collect::<rusqlite::Result<Vec<_>>>()
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn delete_doc_file(app: AppHandle, db: State<'_, Db>, id: i64) -> Result<(), String> {
    let conn = db.inner().0.lock().map_err(|e| e.to_string())?;
    let stored: Option<String> = conn
        .query_row(
            "SELECT stored_name FROM teaching_doc_files WHERE id = ?1",
            params![id],
            |r| r.get(0),
        )
        .ok();
    conn.execute("DELETE FROM teaching_doc_files WHERE id = ?1", params![id])
        .map_err(|e| e.to_string())?;
    drop(conn);
    if let Some(s) = stored {
        let _ = fs::remove_file(docs_dir(&app)?.join(s));
    }
    Ok(())
}

/// 附件本地完整路径(前端预览用)
#[tauri::command]
pub fn doc_file_path(app: AppHandle, stored_name: String) -> Result<String, String> {
    let p = docs_dir(&app)?.join(&stored_name);
    if p.exists() {
        Ok(p.to_string_lossy().to_string())
    } else {
        Err("附件不存在".to_string())
    }
}

/// 下载附件到用户选择的位置(复制一份)
#[tauri::command]
pub fn download_doc_file(
    app: AppHandle,
    stored_name: String,
    file_name: String,
) -> Result<String, String> {
    let src = docs_dir(&app)?.join(&stored_name);
    if !src.exists() {
        return Err("附件不存在".to_string());
    }
    let target = app
        .dialog()
        .file()
        .set_title("保存附件")
        .set_file_name(&file_name)
        .blocking_save_file();
    match target {
        Some(tauri_plugin_dialog::FilePath::Path(p)) => {
            fs::copy(&src, &p).map_err(|e| format!("保存失败:{e}"))?;
            Ok(p.to_string_lossy().to_string())
        }
        Some(tauri_plugin_dialog::FilePath::Url(_)) => Err("不支持保存到网络位置".to_string()),
        None => Ok(String::new()),
    }
}

/// 教学文档类型:plan=教学计划;summary=教学总结
pub const KIND_PLAN: &str = "plan";
pub const KIND_SUMMARY: &str = "summary";

fn table_for(kind: &str) -> Result<&'static str, String> {
    match kind {
        KIND_PLAN => Ok("teaching_plans"),
        KIND_SUMMARY => Ok("teaching_summaries"),
        _ => Err("kind 必须是 plan 或 summary".to_string()),
    }
}

fn doc_from_row(row: &rusqlite::Row) -> rusqlite::Result<TeachingDoc> {
    Ok(TeachingDoc {
        id: row.get(0)?,
        year: row.get(1)?,
        month: row.get(2)?,
        title: row.get(3)?,
        content: row.get(4)?,
        created_at: row.get(5)?,
    })
}

/// 按类型列出教学计划/总结,可按 年份 和 关键词(标题/内容)搜索;按年月倒序
#[tauri::command]
pub fn list_teaching_docs(
    db: State<'_, Db>,
    kind: String,
    year: Option<i64>,
    keyword: Option<String>,
) -> Result<Vec<TeachingDoc>, String> {
    let table = table_for(&kind)?;
    let conn = db.inner().0.lock().map_err(|e| e.to_string())?;
    let mut sql = format!(
        "SELECT id, year, month, title, content, created_at FROM {table} WHERE sync_deleted = 0"
    );
    let mut cond: Vec<String> = Vec::new();
    let mut args: Vec<Box<dyn rusqlite::ToSql>> = Vec::new();
    if let Some(y) = year {
        cond.push("year = ?".to_string());
        args.push(Box::new(y));
    }
    if let Some(k) = keyword {
        let k = k.trim();
        if !k.is_empty() {
            cond.push("(title LIKE ? OR content LIKE ?)".to_string());
            let pat = format!("%{k}%");
            args.push(Box::new(pat.clone()));
            args.push(Box::new(pat));
        }
    }
    if !cond.is_empty() {
        sql.push_str(" AND ");
        sql.push_str(&cond.join(" AND "));
    }
    sql.push_str(" ORDER BY year DESC, month DESC, id DESC");

    let mut stmt = conn.prepare(&sql).map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map(rusqlite::params_from_iter(args.iter()), |row| {
            doc_from_row(row)
        })
        .map_err(|e| e.to_string())?;
    rows.collect::<rusqlite::Result<Vec<_>>>()
        .map_err(|e| e.to_string())
}

/// 新增/更新一条教学计划或总结(id=0 表示新增)
#[tauri::command]
pub fn save_teaching_doc(
    db: State<'_, Db>,
    kind: String,
    id: i64,
    payload: TeachingDocPayload,
) -> Result<TeachingDoc, String> {
    let table = table_for(&kind)?;
    let conn = db.inner().0.lock().map_err(|e| e.to_string())?;
    if payload.title.trim().is_empty() {
        return Err("请填写标题".to_string());
    }
    if id > 0 {
        conn.execute(
            &format!(
                "UPDATE {table} SET year = ?1, month = ?2, title = ?3, content = ?4, sync_updated = max(sync_updated + 1, {NOW_MS}) WHERE id = ?5 AND sync_deleted = 0"
            ),
            params![payload.year, payload.month, payload.title.trim(), payload.content, id],
        )
        .map_err(|e| e.to_string())?;
        fetch_doc(&conn, &table, id)
    } else {
        conn.execute(
            &format!(
                "INSERT INTO {table} (year, month, title, content) VALUES (?1, ?2, ?3, ?4)"
            ),
            params![payload.year, payload.month, payload.title.trim(), payload.content],
        )
        .map_err(|e| e.to_string())?;
        fetch_doc(&conn, &table, conn.last_insert_rowid())
    }
}

fn fetch_doc(conn: &Connection, table: &str, id: i64) -> Result<TeachingDoc, String> {
    conn.query_row(
        &format!(
            "SELECT id, year, month, title, content, created_at FROM {table} WHERE id = ?1 AND sync_deleted = 0"
        ),
        params![id],
        |row| doc_from_row(row),
    )
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn delete_teaching_doc(db: State<'_, Db>, kind: String, id: i64) -> Result<(), String> {
    let table = table_for(&kind)?;
    let conn = db.inner().0.lock().map_err(|e| e.to_string())?;
    conn.execute(
        &format!("UPDATE {table} SET sync_deleted = 1, sync_updated = max(sync_updated + 1, {NOW_MS}) WHERE id = ?1 AND sync_deleted = 0"),
        params![id],
    )
        .map_err(|e| e.to_string())?;
    Ok(())
}

const NOW_MS: &str = "CAST((julianday('now')-2440587.5)*86400000 AS INTEGER)";

#[derive(serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SyncTeachingDoc {
    id: String,
    kind: String,
    year: i64,
    month: i64,
    title: String,
    content: String,
    updated_at: i64,
    deleted: bool,
}

#[tauri::command]
pub fn sync_export_teaching(db: State<'_, Db>) -> Result<Vec<SyncTeachingDoc>, String> {
    let conn = db.inner().0.lock().map_err(|e| e.to_string())?;
    let mut docs = Vec::new();
    for kind in [KIND_PLAN, KIND_SUMMARY] {
        let table = table_for(kind)?;
        let mut statement = conn.prepare(&format!(
            "SELECT sync_id, year, month, title, content, sync_updated, sync_deleted FROM {table}"
        )).map_err(|e| e.to_string())?;
        let rows = statement.query_map([], |row| {
            let deleted: bool = row.get(6)?;
            Ok(SyncTeachingDoc {
                id: row.get(0)?, kind: kind.into(), year: row.get(1)?, month: row.get(2)?,
                title: row.get(3)?, content: if deleted { String::new() } else { row.get(4)? },
                updated_at: row.get(5)?, deleted,
            })
        }).map_err(|e| e.to_string())?;
        for row in rows {
            docs.push(row.map_err(|e| e.to_string())?);
        }
    }
    Ok(docs)
}

#[tauri::command]
pub fn sync_import_teaching(db: State<'_, Db>, docs: Vec<SyncTeachingDoc>) -> Result<usize, String> {
    let mut conn = db.inner().0.lock().map_err(|e| e.to_string())?;
    let tx = conn.transaction().map_err(|e| e.to_string())?;
    let mut count = 0;
    for doc in docs {
        let table = table_for(&doc.kind)?;
        if doc.id.len() != 32 || !doc.id.bytes().all(|b| b.is_ascii_hexdigit())
            || !(0..=12).contains(&doc.month) || !(1..=9999).contains(&doc.year)
            || doc.title.trim().is_empty() || doc.updated_at < 0 {
            return Err("教学文档数据格式有误".into());
        }
        count += tx.execute(&format!(
            "INSERT INTO {table}(sync_id, year, month, title, content, sync_updated, sync_deleted)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
             ON CONFLICT(sync_id) DO UPDATE SET year=excluded.year, month=excluded.month,
                 title=excluded.title, content=CASE WHEN excluded.sync_deleted THEN {table}.content ELSE excluded.content END,
                 sync_updated=excluded.sync_updated, sync_deleted=excluded.sync_deleted
             WHERE excluded.sync_updated > {table}.sync_updated"
        ), params![doc.id, doc.year, doc.month, doc.title, doc.content, doc.updated_at, doc.deleted])
        .map_err(|e| e.to_string())?;
    }
    tx.commit().map_err(|e| e.to_string())?;
    Ok(count)
}
