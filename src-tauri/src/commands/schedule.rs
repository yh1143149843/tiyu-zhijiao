use crate::Db;
use crate::models::{ScheduleCell, ScheduleCellPayload, ScheduleFile, ScheduleParseResult};
use rusqlite::params;
use std::fs;
use std::path::PathBuf;
use tauri::{AppHandle, Manager, State};

fn files_dir(app: &AppHandle) -> Result<PathBuf, String> {
    let dir = app
        .path()
        .app_data_dir()
        .map_err(|e| e.to_string())?
        .join("schedules");
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    Ok(dir)
}

fn cell_from_row(row: &rusqlite::Row) -> rusqlite::Result<ScheduleCell> {
    Ok(ScheduleCell {
        id: row.get(0)?,
        day_of_week: row.get(1)?,
        period: row.get(2)?,
        subject: row.get(3)?,
        class_name: row.get(4)?,
        location: row.get(5)?,
        note: row.get(6)?,
    })
}

#[tauri::command]
pub fn list_schedule_cells(db: State<'_, Db>) -> Result<Vec<ScheduleCell>, String> {
    let conn = db.inner().0.lock().map_err(|e| e.to_string())?;
    let mut stmt = conn
        .prepare(
            "SELECT id, day_of_week, period, subject, class_name, location, note
             FROM schedule_cells ORDER BY day_of_week, period",
        )
        .map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map([], |row| cell_from_row(row))
        .map_err(|e| e.to_string())?;
    rows.collect::<rusqlite::Result<Vec<_>>>()
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn clear_schedule_cells(db: State<'_, Db>) -> Result<usize, String> {
    let conn = db.inner().0.lock().map_err(|e| e.to_string())?;
    conn.execute("DELETE FROM schedule_cells", [])
        .map_err(|e| e.to_string())
}

/// 保存一格课表:subject 为空表示清空该格(删除行)
#[tauri::command]
pub fn save_schedule_cell(
    db: State<'_, Db>,
    payload: ScheduleCellPayload,
) -> Result<ScheduleCell, String> {
    let conn = db.inner().0.lock().map_err(|e| e.to_string())?;
    if payload.day_of_week < 1 || payload.day_of_week > 7 || payload.period < 1 {
        return Err("星期或节次不合法".to_string());
    }
    let subject = payload.subject.trim().to_string();
    if subject.is_empty() {
        conn.execute(
            "DELETE FROM schedule_cells WHERE day_of_week = ?1 AND period = ?2",
            params![payload.day_of_week, payload.period],
        )
        .map_err(|e| e.to_string())?;
        return Err("__cleared".to_string());
    }
    conn.execute(
        "INSERT INTO schedule_cells (day_of_week, period, subject, class_name, location, note)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)
         ON CONFLICT(day_of_week, period) DO UPDATE SET
           subject=excluded.subject, class_name=excluded.class_name,
           location=excluded.location, note=excluded.note",
        params![
            payload.day_of_week,
            payload.period,
            subject,
            payload.class_name.trim(),
            payload.location.trim(),
            payload.note.trim()
        ],
    )
    .map_err(|e| e.to_string())?;
    conn.query_row(
        "SELECT id, day_of_week, period, subject, class_name, location, note
         FROM schedule_cells WHERE day_of_week = ?1 AND period = ?2",
        params![payload.day_of_week, payload.period],
        |row| cell_from_row(row),
    )
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn list_schedule_files(db: State<'_, Db>) -> Result<Vec<ScheduleFile>, String> {
    let conn = db.inner().0.lock().map_err(|e| e.to_string())?;
    let mut stmt = conn
        .prepare(
            "SELECT id, file_name, stored_name, file_type, uploaded_at
             FROM schedule_files ORDER BY id DESC",
        )
        .map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map([], |row| {
            Ok(ScheduleFile {
                id: row.get(0)?,
                file_name: row.get(1)?,
                stored_name: row.get(2)?,
                file_type: row.get(3)?,
                uploaded_at: row.get(4)?,
            })
        })
        .map_err(|e| e.to_string())?;
    rows.collect::<rusqlite::Result<Vec<_>>>()
        .map_err(|e| e.to_string())
}

/// 上传课表文件(图片/Excel/Word 等任意格式,原样保存)
#[tauri::command]
pub fn upload_schedule_file(
    app: AppHandle,
    db: State<'_, Db>,
    source_path: String,
) -> Result<ScheduleFile, String> {
    let src = PathBuf::from(&source_path);
    if !src.exists() {
        return Err("文件不存在".to_string());
    }
    let file_name = src
        .file_name()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| "schedule".to_string());
    let ext = src
        .extension()
        .map(|e| e.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    let ts = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    let stored = format!("{ts}_{file_name}");
    let dir = files_dir(&app)?;
    fs::copy(&src, dir.join(&stored)).map_err(|e| format!("复制失败:{e}"))?;
    let conn = db.inner().0.lock().map_err(|e| e.to_string())?;
    conn.execute(
        "INSERT INTO schedule_files (file_name, stored_name, file_type) VALUES (?1, ?2, ?3)",
        params![file_name, stored, ext],
    )
    .map_err(|e| e.to_string())?;
    let id = conn.last_insert_rowid();
    conn.query_row(
        "SELECT id, file_name, stored_name, file_type, uploaded_at FROM schedule_files WHERE id = ?1",
        params![id],
        |row| {
            Ok(ScheduleFile {
                id: row.get(0)?,
                file_name: row.get(1)?,
                stored_name: row.get(2)?,
                file_type: row.get(3)?,
                uploaded_at: row.get(4)?,
            })
        },
    )
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn schedule_file_path(app: AppHandle, stored_name: String) -> Result<String, String> {
    let dir = files_dir(&app)?;
    let p = dir.join(&stored_name);
    if p.exists() {
        Ok(p.to_string_lossy().to_string())
    } else {
        Err("文件不存在".to_string())
    }
}

#[tauri::command]
pub fn delete_schedule_file(
    app: AppHandle,
    db: State<'_, Db>,
    id: i64,
) -> Result<(), String> {
    let conn = db.inner().0.lock().map_err(|e| e.to_string())?;
    let stored: Option<String> = conn
        .query_row(
            "SELECT stored_name FROM schedule_files WHERE id = ?1",
            params![id],
            |r| r.get(0),
        )
        .ok();
    conn.execute("DELETE FROM schedule_files WHERE id = ?1", params![id])
        .map_err(|e| e.to_string())?;
    drop(conn);
    if let Some(s) = stored {
        let _ = fs::remove_file(files_dir(&app)?.join(s));
    }
    Ok(())
}

/// 解析课表文件(CSV / Excel)为 星期×节次 网格,可识别表头列名
#[tauri::command]
pub fn parse_schedule_file(
    db: State<'_, Db>,
    source_path: String,
) -> Result<ScheduleParseResult, String> {
    let p = PathBuf::from(&source_path);
    if !p.exists() {
        return Err("文件不存在".to_string());
    }
    let grid = read_grid(&p)?;
    if grid.is_empty() {
        return Ok(ScheduleParseResult {
            cells: Vec::new(),
            message: "文件中没有可识别的内容".to_string(),
        });
    }
    // 表头识别:寻找"星期/周几/节次/科目/班级/地点/备注"等列
    let header_index = grid.iter().position(|row| {
        row.iter().filter(|cell| day_heading(cell).is_some()).count() >= 2
            || (row.iter().any(|cell| matches!(cell.trim(), "星期" | "周几" | "周"))
                && row.iter().any(|cell| cell.contains('节')))
    }).unwrap_or(0);
    let header = &grid[header_index];
    let mut idx_day: Option<usize> = None;
    let mut idx_period: Option<usize> = None;
    let mut idx_subject: Option<usize> = None;
    let mut idx_class: Option<usize> = None;
    let mut idx_loc: Option<usize> = None;
    let mut idx_note: Option<usize> = None;
    for (i, h) in header.iter().enumerate() {
        let h = h.trim();
        if idx_day.is_none() && (h.contains("星期") || h == "周几" || h == "周") {
            idx_day = Some(i);
        } else if idx_period.is_none() && h.contains("节") {
            idx_period = Some(i);
        } else if idx_subject.is_none() && (h.contains("科目") || h.contains("课程") || h.contains("内容")) {
            idx_subject = Some(i);
        } else if idx_class.is_none() && (h.contains("班级")) {
            idx_class = Some(i);
        } else if idx_loc.is_none() && (h.contains("地点") || h.contains("场地")) {
            idx_loc = Some(i);
        } else if idx_note.is_none() && h.contains("备注") {
            idx_note = Some(i);
        }
    }

    let day_columns: Vec<_> = header.iter().enumerate()
        .filter_map(|(column, label)| day_heading(label).map(|day| (column, day)))
        .collect();
    if day_columns.len() >= 2 || (day_columns.len() == 1 && idx_day.is_none()) {
        let first_day = day_columns[0].0;
        let rows = &grid[header_index + 1..];
        let numbered = rows.iter().any(|row| row.iter().take(first_day).any(|v| parse_period(v).is_some()));
        let mut cells = Vec::new();
        let mut breaks = Vec::new();
        let mut last_period = 0;
        for row in rows {
            let explicit = row.iter().take(first_day).find_map(|value| parse_period(value));
            let occupied = day_columns.iter().any(|(column, _)| row.get(*column).is_some_and(|value| !value.trim().is_empty()));
            if !occupied && explicit.is_none() {
                if last_period > 0 {
                    if let Some(label) = row.iter().take(first_day).rev().find(|value| !value.trim().is_empty()) {
                        breaks.push(serde_json::json!({"after":last_period,"text":label.trim()}));
                    }
                }
                continue;
            }
            if numbered && explicit.is_none() && occupied {
                let label = row.iter().take(first_day).find(|value| !value.trim().is_empty());
                if let Some(label) = label {
                    let arrangements: Vec<_> = day_columns.iter().filter_map(|&(column, day)| {
                        let text = row.get(column)?.trim();
                        (!text.is_empty()).then(|| horizontal_cell(day, last_period, text))
                    }).collect();
                    breaks.push(serde_json::json!({
                        "after": last_period, "text": label.split_whitespace().collect::<String>(),
                        "cells": arrangements
                    }));
                }
                continue;
            }
            let period = match explicit {
                Some(period) => period,
                None if !numbered => last_period + 1,
                None => continue,
            };
            last_period = period;
            for &(column, day) in &day_columns {
                let text = row.get(column).map(|v| v.trim()).unwrap_or_default();
                if !text.is_empty() { cells.push(horizontal_cell(day, period, text)); }
            }
        }
        if !cells.is_empty() { save_import(&db, &cells, breaks, false)?; }
        let message = if cells.is_empty() { "没有识别到可导入的课程".into() }
            else { format!("已生成周课表，导入 {} 项安排", cells.len()) };
        return Ok(ScheduleParseResult { cells, message });
    }

    if idx_subject.is_none() {
        return Ok(ScheduleParseResult {
            cells: Vec::new(),
            message: "未能识别表头(需要 星期/节次/科目 等列,或表头为 周一~周日 的横向课表)。已把文件保存为附件,请参照图片在下方网格中手动填写。"
                .to_string(),
        });
    }
    let mut cells: Vec<ScheduleCellPayload> = Vec::new();
    let mut skipped = 0usize;
    for row in grid.iter().skip(header_index + 1) {
        let get = |i: Option<usize>| -> String {
            i.and_then(|ix| row.get(ix))
                .map(|s: &String| s.trim().to_string())
                .unwrap_or_default()
        };
        let day_raw = get(idx_day);
        let period_raw = get(idx_period);
        let subject = get(idx_subject);
        if subject.is_empty() {
            continue;
        }
        let day = parse_day(&day_raw).unwrap_or_else(|| day_raw.parse::<i64>().unwrap_or(0));
        let period = parse_period(&period_raw).unwrap_or(0);
        if day < 1 || day > 7 || period < 1 {
            skipped += 1;
            continue;
        }
        cells.push(ScheduleCellPayload {
            day_of_week: day,
            period,
            subject,
            class_name: get(idx_class),
            location: get(idx_loc),
            note: get(idx_note),
        });
    }
    let mut msg = format!("识别出 {} 节课", cells.len());
    if skipped > 0 {
        msg.push_str(&format!(",跳过 {} 行(星期/节次无法识别)", skipped));
    }
    save_import(&db, &cells, Vec::new(), false)?;
    Ok(ScheduleParseResult { cells, message: msg })
}

#[tauri::command]
pub async fn recognize_schedule_photo(source_path: String) -> Result<serde_json::Value, String> {
    tauri::async_runtime::spawn_blocking(move || {
        use base64::{engine::general_purpose::STANDARD, Engine};
        use std::os::windows::process::CommandExt;
        if let Some(python) = std::env::var_os("LOCALAPPDATA").map(std::path::PathBuf::from)
            .map(|p| p.join("TiyuZhijiao/schedule-ocr/Scripts/python.exe")).filter(|p|p.is_file()) {
            let run = std::process::Command::new(python)
                .args(["-I","-X","utf8","-c",include_str!("schedule_photo.py"),&source_path])
                .creation_flags(0x08000000).output();
            if let Ok(out)=run {
                if out.status.success() {
                    if let Ok(grid)=serde_json::from_slice::<serde_json::Value>(&out.stdout) {
                        if grid["words"].as_array().is_some_and(|v|!v.is_empty()){return Ok(grid);}
                    }
                }
            }
        }
        let script = include_str!("schedule_ocr.ps1").trim_start_matches('\u{feff}');
        let script = format!("& {{ {script} }} $env:TIYU_SCHEDULE_PHOTO");
        let encoded = STANDARD.encode(script.encode_utf16().flat_map(u16::to_le_bytes).collect::<Vec<_>>());
        let output = std::process::Command::new("powershell.exe")
            .args(["-NoProfile", "-NonInteractive", "-EncodedCommand", &encoded])
            .env("TIYU_SCHEDULE_PHOTO", source_path)
            .creation_flags(0x08000000)
            .output()
            .map_err(|e| e.to_string())?;
        if !output.status.success() {
            let details = String::from_utf8_lossy(&output.stderr);
            if details.contains("Chinese OCR language unavailable") {
                return Err("请先在 Windows 的语言设置中安装中文（简体）的光学字符识别功能。".into());
            }
            return Err("无法识别此图片，请检查图片格式和清晰度。".into());
        }
        serde_json::from_slice(&output.stdout).map_err(|e| e.to_string())
    }).await.map_err(|e| e.to_string())?
}

#[tauri::command]
pub fn import_schedule_photo(db: State<'_, Db>, cells: Vec<ScheduleCellPayload>, blanks: Vec<serde_json::Value>, replace: bool) -> Result<(), String> {
    if cells.is_empty() || cells.iter().any(|c| !(1..=7).contains(&c.day_of_week) || !(1..=99).contains(&c.period) || c.subject.trim().is_empty()) {
        return Err("请核对星期、节次和课程名称。".into());
    }
    let mut positions = std::collections::HashSet::new();
    if cells.iter().any(|cell| !positions.insert((cell.day_of_week, cell.period))) {
        return Err("同一星期和节次出现了多个课程，请先核对。".into());
    }
    save_import(&db, &cells, blanks, replace)
}

fn save_import(db: &State<'_, Db>, cells: &[ScheduleCellPayload], breaks: Vec<serde_json::Value>, replace: bool) -> Result<(), String> {
    let mut conn = db.inner().0.lock().map_err(|e| e.to_string())?;
    let tx = conn.transaction().map_err(|e| e.to_string())?;
    if replace {
        tx.execute("DELETE FROM schedule_cells", []).map_err(|e| e.to_string())?;
        tx.execute("DELETE FROM app_settings WHERE key='schedule_blanks'", []).map_err(|e| e.to_string())?;
    }
    for c in cells {
        tx.execute(
            "INSERT INTO schedule_cells (day_of_week, period, subject, class_name, location, note)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)
             ON CONFLICT(day_of_week, period) DO UPDATE SET subject=excluded.subject,
                 class_name=excluded.class_name, location=excluded.location, note=excluded.note",
            params![c.day_of_week,c.period,c.subject,c.class_name,c.location,c.note]
        ).map_err(|e| e.to_string())?;
    }
    if !breaks.is_empty() {
        use rusqlite::OptionalExtension;
        let raw: Option<String> = tx.query_row("SELECT value FROM app_settings WHERE key='schedule_blanks'", [], |r| r.get(0))
            .optional().map_err(|e| e.to_string())?;
        let mut existing: Vec<serde_json::Value> = raw.and_then(|v| serde_json::from_str(&v).ok()).unwrap_or_default();
        for entry in breaks {
            existing.retain(|old| !same_schedule_row(old, &entry));
            existing.push(entry);
        }
        tx.execute("INSERT INTO app_settings(key,value) VALUES ('schedule_blanks',?1)
             ON CONFLICT(key) DO UPDATE SET value=excluded.value", [existing_to_json(&existing)?])
            .map_err(|e| e.to_string())?;
    }
    tx.commit().map_err(|e| e.to_string())
}

fn same_schedule_row(a: &serde_json::Value, b: &serde_json::Value) -> bool {
    fn heading(row: &serde_json::Value) -> String {
        row["text"].as_str().unwrap_or_default()
            .split(['(', '（']).next().unwrap_or_default()
            .chars().filter(|c| !c.is_whitespace()).collect()
    }
    a["after"] == b["after"] && a["cells"].is_array() == b["cells"].is_array()
        && heading(a) == heading(b)
}

fn existing_to_json(values: &[serde_json::Value]) -> Result<String, String> {
    serde_json::to_string(values).map_err(|e| e.to_string())
}

fn day_heading(text: &str) -> Option<i64> {
    let label = text.trim();
    if label.starts_with("周") || label.starts_with("星期") { parse_day(label) } else { None }
}

fn parse_period(text: &str) -> Option<i64> {
    let number = text.trim().trim_start_matches('第').trim_end_matches('节').trim().parse::<i64>().ok()?;
    (1..=12).contains(&number).then_some(number)
}

fn horizontal_cell(day: i64, period: i64, text: &str) -> ScheduleCellPayload {
    let text = text.replace('（', "(").replace('）', ")");
    let mut subject = text.trim();
    let mut note = String::new();
    let mut class_name = String::new();
    if let Some((before, tail)) = subject.strip_suffix(')').and_then(|s| s.rsplit_once('(')) {
        if (tail.contains(':') || tail.contains('：')) && tail.chars().any(|c| c.is_ascii_digit()) {
            note = tail.trim().replace('：', ":");
            subject = before.trim();
        }
    }
    if let Some((before, tail)) = subject.strip_suffix(')').and_then(|s| s.rsplit_once('(')) {
        if tail.ends_with('班') && !before.trim().is_empty() {
            class_name = tail.trim().to_string();
            subject = before.trim();
        }
    }
    ScheduleCellPayload { day_of_week: day, period, subject: subject.to_string(), class_name, location: String::new(), note }
}

fn parse_day(s: &str) -> Option<i64> {
    let s = s.trim();
    if s == "周一" || s == "星期一" {
        Some(1)
    } else if s == "周二" || s == "星期二" {
        Some(2)
    } else if s == "周三" || s == "星期三" {
        Some(3)
    } else if s == "周四" || s == "星期四" {
        Some(4)
    } else if s == "周五" || s == "星期五" {
        Some(5)
    } else if s == "周六" || s == "星期六" {
        Some(6)
    } else if s == "周日" || s == "星期日" || s == "周天" {
        Some(7)
    } else {
        s.parse::<i64>().ok()
    }
}

/// 读取 CSV / xlsx / xls 为字符串网格
fn read_grid(p: &PathBuf) -> Result<Vec<Vec<String>>, String> {
    let ext = p
        .extension()
        .map(|e| e.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    match ext.as_str() {
        "csv" | "txt" => {
            let content = fs::read_to_string(p).map_err(|e| e.to_string())?;
            let mut rdr = csv::ReaderBuilder::new()
                .has_headers(false)
                .flexible(true)
                .from_reader(content.as_bytes());
            let mut out = Vec::new();
            for rec in rdr.records() {
                let rec = rec.map_err(|e| e.to_string())?;
                out.push(rec.iter().map(|s| s.to_string()).collect());
            }
            Ok(out)
        }
        "xlsx" | "xls" => {
            use calamine::Reader;
            let mut wb = calamine::open_workbook_auto(p).map_err(|e| e.to_string())?;
            let name = wb.sheet_names().into_iter().next().unwrap_or_default();
            let range = wb
                .worksheet_range(&name)
                .map_err(|e| format!("读取工作表失败:{e}"))?;
            let mut out = Vec::new();
            for row in range.rows() {
                out.push(
                    row.iter()
                        .map(|c| match c {
                            calamine::Data::Empty => String::new(),
                            calamine::Data::String(s) => s.clone(),
                            calamine::Data::Float(f) => {
                                if f.fract() == 0.0 {
                                    format!("{}", *f as i64)
                                } else {
                                    format!("{f}")
                                }
                            }
                            calamine::Data::Int(i) => i.to_string(),
                            calamine::Data::Bool(b) => b.to_string(),
                            calamine::Data::Error(_) => String::new(),
                            calamine::Data::DateTime(d) => d.to_string(),
                            _ => String::new(),
                        })
                        .collect(),
                );
            }
            Ok(out)
        }
        _ => Err("仅支持 CSV 或 Excel 文件自动识别,图片等请作为附件上传后手动填写".to_string()),
    }
}
