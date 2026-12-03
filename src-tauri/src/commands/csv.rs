use crate::Db;
use crate::models::{
    CsvImportResult, ScoreImportRow, ScoreParseRow, StudentImportRow, StudentParseRow,
};
use rusqlite::{params, OptionalExtension};
use std::io::{Read, Write};
use tauri::{AppHandle, State};
use tauri_plugin_dialog::DialogExt;

// =====================================================================
// 成绩文档导入(拖拽/选择文件):支持 CSV / Excel(xlsx,xls) / Word(docx) / 文本(txt)
// 行格式:学号 + 成绩(可含姓名、备注;成绩可为纯数字或 分:秒 时间格式)
// =====================================================================

/// 解析一行(单元格或单段文本)为 (学号, 成绩)
fn parse_score_line(cells: &[String]) -> Option<(String, f64)> {
    if cells.is_empty() {
        return None;
    }
    let joined = cells.join(" ");
    // 表头检测:含"学号/姓名/成绩"等关键词且没有数字,跳过
    if (joined.contains("学号")
        || joined.contains("姓名")
        || joined.contains("序号")
        || joined.contains("成绩")
        || joined.contains("备注"))
        && !joined.chars().any(|c| c.is_ascii_digit())
    {
        return None;
    }
    // 把单元格按空白/常见分隔符拆平
    let mut flat: Vec<String> = Vec::new();
    for c in cells {
        for part in c.split(|ch: char| {
            ch.is_whitespace() || ch == ',' || ch == '，' || ch == '、' || ch == '\t' || ch == '|'
        }) {
            let t = part.trim();
            if !t.is_empty() {
                flat.push(t.to_string());
            }
        }
    }
    if flat.is_empty() {
        return None;
    }
    // 收集所有数值 token(数字或分:秒时间)
    let mut nums: Vec<(String, f64)> = Vec::new();
    for t in &flat {
        if let Ok(v) = t.parse::<f64>() {
            nums.push((t.clone(), v));
        } else if let Some(v) = parse_time_sec(t) {
            nums.push((t.clone(), v));
        }
    }
    if nums.len() < 2 {
        return None;
    }
    let no = nums[0].0.clone();
    let value = nums[nums.len() - 1].1;
    Some((no, value))
}

/// 解析 3'55" / 3:55 / 3分55秒 形式的时间成绩为秒
fn parse_time_sec(t: &str) -> Option<f64> {
    let t = t
        .replace('"', "")
        .replace('分', ":")
        .replace('秒', "")
        .replace('\'', ":")
        .replace('’', ":");
    let parts: Vec<&str> = t.split(':').collect();
    if parts.len() == 2 {
        let m: f64 = parts[0].trim().parse().ok()?;
        let s: f64 = parts[1].trim().parse().ok()?;
        if m >= 0.0 && s >= 0.0 && s < 60.0 {
            return Some(m * 60.0 + s);
        }
    }
    None
}

/// 数字或 分:秒 时间格式 → 秒
fn parse_number_or_time(t: &str) -> Option<f64> {
    t.trim()
        .parse::<f64>()
        .ok()
        .or_else(|| parse_time_sec(t.trim()))
}

// =====================================================================
// 按表头列名导入:只识别 学号/姓名/性别/状态/备注(学生)与 学号/成绩/备注(成绩),
// 表格里的其它列一律忽略,不进库、不进备注。
// =====================================================================

struct HeaderMap {
    no: Option<usize>,
    name: Option<usize>,
    gender: Option<usize>,
    status: Option<usize>,
    note: Option<usize>,
    value: Option<usize>,
}

fn cell_contains(t: &str, words: &[&str]) -> bool {
    words.iter().any(|w| t.contains(w))
}

/// 从表头行识别各列位置;命中任一关键词视为有表头,否则返回 None
fn detect_header(cells: &[String]) -> Option<HeaderMap> {
    let mut hm = HeaderMap {
        no: None,
        name: None,
        gender: None,
        status: None,
        note: None,
        value: None,
    };
    let mut hit = false;
    for (i, c) in cells.iter().enumerate() {
        let t = c.trim();
        if t.is_empty() {
            continue;
        }
        if hm.no.is_none() && cell_contains(t, &["学号", "学籍号", "序号", "编号"]) {
            hm.no = Some(i);
            hit = true;
        } else if hm.name.is_none() && (t.contains("姓名") || t.contains("名字")) {
            hm.name = Some(i);
            hit = true;
        } else if hm.gender.is_none() && t.contains("性别") {
            hm.gender = Some(i);
            hit = true;
        } else if hm.status.is_none() && t.contains("状态") {
            hm.status = Some(i);
            hit = true;
        } else if hm.note.is_none()
            && (t.contains("备注") || t.contains("说明") || (t.chars().count() <= 3 && t.contains("注")))
        {
            hm.note = Some(i);
            hit = true;
        } else if hm.value.is_none()
            && cell_contains(
                t,
                &["成绩", "得分", "分数", "个数", "次数", "个", "秒", "米", "厘米", "毫升", "肺活量", "仰卧", "跳绳", "跑"],
            )
        {
            hm.value = Some(i);
            hit = true;
        }
    }
    if hit {
        Some(hm)
    } else {
        None
    }
}

fn cell_at<'a>(cells: &'a [String], idx: Option<usize>) -> Option<String> {
    idx.and_then(|i| cells.get(i))
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

fn normalize_status(s: &str) -> String {
    let t = s.trim();
    if t.contains("转") || t.contains("离") || t.contains("退") {
        "转出".to_string()
    } else {
        "在班".to_string()
    }
}

/// 按表头列解析学生行 → (学号, 姓名, 性别, 状态, 备注);姓名列必填
fn parse_student_row_h(
    cells: &[String],
    hm: &HeaderMap,
) -> Option<(Option<String>, String, Option<String>, Option<String>, Option<String>)> {
    let name = cell_at(cells, hm.name)?;
    if name.is_empty() {
        return None;
    }
    let no = cell_at(cells, hm.no);
    let gender = cell_at(cells, hm.gender).and_then(|g| normalize_gender(&g));
    let status = cell_at(cells, hm.status).map(|s| normalize_status(&s));
    let note = cell_at(cells, hm.note);
    Some((no, name, gender, status, note))
}

/// 按表头列解析成绩行 → (学号, 成绩, 备注);学号列与成绩列必填
fn parse_score_row_h(cells: &[String], hm: &HeaderMap) -> Option<(String, f64, Option<String>)> {
    let no = cell_at(cells, hm.no)?;
    let raw = cell_at(cells, hm.value)?;
    let value = parse_number_or_time(&raw)?;
    let note = cell_at(cells, hm.note);
    Some((no, value, note))
}

/// 解析学生名单原始行(带表头):有表头按列取 学号/姓名/性别/状态/备注,其它列忽略;
/// 无表头回退到启发式(学号-姓名-性别-[备注])
fn parse_student_rows(
    rows: &[Vec<String>],
) -> Vec<(Option<String>, String, Option<String>, Option<String>, Option<String>)> {
    let hm = rows.first().and_then(|r| detect_header(r));
    let mut out = Vec::new();
    for (i, cells) in rows.iter().enumerate() {
        if i == 0 && hm.is_some() {
            continue;
        }
        if let Some(h) = &hm {
            if let Some(r) = parse_student_row_h(cells, h) {
                out.push(r);
            }
        } else if let Some((no, name, gender, note)) = parse_student_line(cells) {
            out.push((
                if no.is_empty() { None } else { Some(no) },
                name,
                gender,
                None,
                note,
            ));
        }
    }
    out
}

fn read_csv_rows(path: &str) -> Result<Vec<Vec<String>>, String> {
    let mut rdr = csv::ReaderBuilder::new()
        .has_headers(true)
        .from_path(path)
        .map_err(|e| format!("读取 CSV 失败:{e}"))?;
    let mut rows = Vec::new();
    for rec in rdr.records() {
        let rec = match rec {
            Ok(r) => r,
            Err(_) => continue,
        };
        rows.push(rec.iter().map(|s| s.to_string()).collect());
    }
    if rows.is_empty() {
        return Err("CSV 中没有可读取的数据行".to_string());
    }
    Ok(rows)
}

fn read_excel_rows(path: &str) -> Result<Vec<Vec<String>>, String> {
    use calamine::{open_workbook_auto, Data, Reader};
    let mut wb = open_workbook_auto(path)
        .map_err(|e| format!("无法打开 Excel 文件:{e}"))?;
    let names = wb.sheet_names().to_vec();
    let first = names
        .first()
        .ok_or("Excel 文件中没有工作表".to_string())?;
    let range = wb
        .worksheet_range(first)
        .map_err(|e| format!("读取工作表失败:{e}"))?;
    let mut rows = Vec::new();
    for row in range.rows() {
        let cells: Vec<String> = row
            .iter()
            .map(|c| match c {
                Data::Int(i) => i.to_string(),
                Data::Float(f) => trim_num(*f),
                Data::String(s) => s.clone(),
                Data::Bool(b) => {
                    if *b { "1".to_string() } else { "0".to_string() }
                }
                _ => String::new(),
            })
            .collect();
        rows.push(cells);
    }
    if rows.is_empty() {
        return Err("Excel 中没有可读取的数据行".to_string());
    }
    Ok(rows)
}

fn read_docx_rows(path: &str) -> Result<Vec<Vec<String>>, String> {
    let raw = std::fs::File::open(path).map_err(|e| format!("打开文件失败:{e}"))?;
    let mut archive = zip::ZipArchive::new(raw).map_err(|_| {
        "无法解析该文件,请确认是 Word 文档;旧版 .doc 请先在 Word 中另存为 .docx 再导入".to_string()
    })?;
    let mut xml = String::new();
    archive
        .by_name("word/document.xml")
        .map_err(|_| "Word 文档内容为空或格式不完整".to_string())?
        .read_to_string(&mut xml)
        .map_err(|e| format!("读取文档内容失败:{e}"))?;
    let blocks = split_blocks(&xml);
    if blocks.is_empty() {
        return Err("Word 文档中没有可读取的内容".to_string());
    }
    Ok(blocks)
}

fn read_txt_rows(path: &str) -> Result<Vec<Vec<String>>, String> {
    let content = std::fs::read_to_string(path).map_err(|e| format!("读取文本失败:{e}"))?;
    let mut rows = Vec::new();
    for line in content.lines() {
        if !line.trim().is_empty() {
            rows.push(vec![line.to_string()]);
        }
    }
    if rows.is_empty() {
        return Err("文本文件为空".to_string());
    }
    Ok(rows)
}

/// 弹出文件选择框,返回所选成绩文档路径(取消返回 null)
#[tauri::command]
pub fn pick_import_file(app: AppHandle) -> Result<Option<String>, String> {
    let fp = app
        .dialog()
        .file()
        .add_filter("成绩文档", &["csv", "xlsx", "xls", "docx", "txt"])
        .blocking_pick_file();
    match fp {
        Some(tauri_plugin_dialog::FilePath::Path(p)) => Ok(Some(p.to_string_lossy().to_string())),
        Some(tauri_plugin_dialog::FilePath::Url(_)) => Err("不支持从网络位置导入".to_string()),
        None => Ok(None),
    }
}

/// 通用文件选择(课表附件、获奖照片等任意格式),返回绝对路径列表;取消返回空
#[tauri::command]
pub fn pick_any_files(
    app: AppHandle,
    multiple: bool,
    title: Option<String>,
) -> Result<Vec<String>, String> {
    let mut dlg = app.dialog().file();
    if let Some(t) = title {
        if !t.trim().is_empty() {
            dlg = dlg.set_title(&t);
        }
    }
    let picked: Option<Vec<tauri_plugin_dialog::FilePath>> = if multiple {
        dlg.blocking_pick_files()
    } else {
        dlg.blocking_pick_file().map(|o| vec![o])
    };
    match picked {
        Some(list) => {
            let mut out = Vec::new();
            for fp in list {
                match fp {
                    tauri_plugin_dialog::FilePath::Path(p) => {
                        out.push(p.to_string_lossy().to_string())
                    }
                    tauri_plugin_dialog::FilePath::Url(_) => {
                        return Err("不支持从网络位置选择文件".to_string())
                    }
                }
            }
            Ok(out)
        }
        None => Ok(Vec::new()),
    }
}

/// 导入成绩文档(前端拖拽或选择文件后传入路径):
/// 支持 .csv / .xlsx / .xls / .docx / .txt。有表头时按列名取 学号/成绩/备注,
/// 其它列一律忽略;无表头按"学号 + 成绩"启发式逐行解析。
/// 同班同学生同日同项目同轮次重复导入自动覆盖。
#[tauri::command]
pub fn import_scores_file(
    db: State<'_, Db>,
    class_id: i64,
    item_id: i64,
    score_date: String,
    path: String,
    round: Option<i64>,
) -> Result<CsvImportResult, String> {
    let round = round.unwrap_or(1).max(1);
    let parsed = parse_score_doc(&path)?;
    let mut conn = db.0.lock().map_err(|e| e.to_string())?;
    let tx = conn.transaction().map_err(|e| e.to_string())?;

    let mut inserted = 0usize;
    let mut skipped = 0usize;
    for (student_no, value, note) in &parsed {
        let student_id: Option<i64> = tx
            .query_row(
                "SELECT id FROM students WHERE class_id = ?1 AND student_no = ?2 LIMIT 1",
                params![class_id, student_no],
                |r| r.get(0),
            )
            .ok();
        let Some(student_id) = student_id else {
            skipped += 1;
            continue;
        };
        tx.execute(
            "INSERT INTO scores (student_id, item_id, score_date, round, value, note)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)
             ON CONFLICT(student_id, item_id, score_date, round)
             DO UPDATE SET value = excluded.value, note = excluded.note",
            params![student_id, item_id, score_date, round, value, note],
        )
        .map_err(|e| e.to_string())?;
        inserted += 1;
    }
    tx.commit().map_err(|e| e.to_string())?;
    Ok(CsvImportResult {
        inserted,
        updated: 0,
        skipped,
        message: format!(
            "文档导入完成:共解析 {inserted} 条成绩,跳过 {skipped} 行(无对应学号或格式不符)"
        ),
    })
}

/// 读取成绩文档原始行(csv/xlsx/xls/docx/txt)
fn read_score_doc(path: &str) -> Result<Vec<Vec<String>>, String> {
    let p = std::path::Path::new(path);
    let ext = p
        .extension()
        .and_then(|e| e.to_str())
        .map(|s| s.to_lowercase())
        .unwrap_or_default();
    match ext.as_str() {
        "csv" => read_csv_rows(path),
        "xlsx" | "xls" => read_excel_rows(path),
        "docx" | "doc" => read_docx_rows(path),
        "txt" => read_txt_rows(path),
        _ => Err(format!(
            "暂不支持 {ext} 格式的文档,请使用 CSV / Excel(xlsx,xls) / Word(docx) / 文本(txt)"
        )),
    }
}

/// 从原始行中解析出 (学号, 成绩, 备注) 列表;有表头按列名匹配,其它列忽略
fn parse_score_doc(path: &str) -> Result<Vec<(String, f64, Option<String>)>, String> {
    let rows = read_score_doc(path)?;
    let hm = rows.first().and_then(|r| detect_header(r));
    let mut out = Vec::new();
    for (i, cells) in rows.iter().enumerate() {
        if i == 0 && hm.is_some() {
            continue;
        }
        if let Some(h) = &hm {
            if let Some((no, value, note)) = parse_score_row_h(cells, h) {
                out.push((no, value, note));
            }
        } else if let Some((no, value)) = parse_score_line(cells) {
            out.push((no, value, None));
        }
    }
    Ok(out)
}

/// 解析成绩文档并返回预览行(不写库):
/// 每行标注 ok=true(可导入)或 ok=false(学号未找到/格式不符),供前端确认修改。
#[tauri::command]
pub fn parse_scores_file(
    db: State<'_, Db>,
    class_id: i64,
    path: String,
) -> Result<Vec<ScoreParseRow>, String> {
    let parsed = parse_score_doc(&path)?;
    let conn = db.inner().0.lock().map_err(|e| e.to_string())?;
    let mut out = Vec::new();
    for (student_no, value, note) in &parsed {
        let matched: Option<(Option<String>, Option<String>)> = conn
            .query_row(
                "SELECT name, gender FROM students WHERE class_id = ?1 AND student_no = ?2 LIMIT 1",
                params![class_id, student_no],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .ok();
        match matched {
            Some((name, gender)) => out.push(ScoreParseRow {
                student_no: student_no.clone(),
                student_name: name,
                gender,
                value: *value,
                note: note.clone(),
                ok: true,
                reason: None,
            }),
            None => out.push(ScoreParseRow {
                student_no: student_no.clone(),
                student_name: None,
                gender: None,
                value: *value,
                note: note.clone(),
                ok: false,
                reason: Some("该班没有这个学号的学生".to_string()),
            }),
        }
    }
    Ok(out)
}

/// 批量保存成绩(前端预览确认后调用):按学号匹配班级学生,同一学生同日同项目覆盖。
#[tauri::command]
pub fn import_scores_rows(
    db: State<'_, Db>,
    class_id: i64,
    item_id: i64,
    score_date: String,
    rows: Vec<ScoreImportRow>,
    round: Option<i64>,
) -> Result<CsvImportResult, String> {
    let round = round.unwrap_or(1).max(1);
    let mut conn = db.0.lock().map_err(|e| e.to_string())?;
    let tx = conn.transaction().map_err(|e| e.to_string())?;
    let mut inserted = 0usize;
    let mut skipped = 0usize;
    for row in &rows {
        let student_id: Option<i64> = tx
            .query_row(
                "SELECT id FROM students WHERE class_id = ?1 AND student_no = ?2 LIMIT 1",
                params![class_id, row.student_no.trim()],
                |r| r.get(0),
            )
            .ok();
        let Some(student_id) = student_id else {
            skipped += 1;
            continue;
        };
        let note = row
            .note
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty());
        tx.execute(
            "INSERT INTO scores (student_id, item_id, score_date, round, value, note)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)
             ON CONFLICT(student_id, item_id, score_date, round)
             DO UPDATE SET value = excluded.value, note = excluded.note",
            params![student_id, item_id, score_date, round, row.value, note],
        )
        .map_err(|e| e.to_string())?;
        inserted += 1;
    }
    tx.commit().map_err(|e| e.to_string())?;
    Ok(CsvImportResult {
        inserted,
        updated: 0,
        skipped,
        message: format!("已保存 {inserted} 条成绩,跳过 {skipped} 行(无对应学号)"),
    })
}

/// 从 docx 的 document.xml 提取所有 w:t 文本节点(按文档顺序)
fn docx_texts(xml: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = xml;
    while let Some(pos) = rest.find("<w:t") {
        let start = match rest[pos..].find('>') {
            Some(p) => pos + p + 1,
            None => break,
        };
        let end = match rest[start..].find("</w:t>") {
            Some(p) => start + p,
            None => break,
        };
        out.push(rest[start..end].replace("&amp;", "&").replace("&lt;", "<").replace("&gt;", ">"));
        rest = &rest[end..];
    }
    out
}

/// 把 XML 片段切分为单元格/段落,返回每块的文本(顺序保留)
fn split_blocks(xml: &str) -> Vec<Vec<String>> {
    // 优先按表格行 <w:tr> 切;每行内按 <w:tc> 切成单元格
    let mut blocks: Vec<Vec<String>> = Vec::new();
    for tr in xml.split("<w:tr") {
        if tr.contains("</w:tr>") {
            let row = tr.split("</w:tr>").next().unwrap_or("");
            let mut cells: Vec<String> = Vec::new();
            for tc in row.split("<w:tc") {
                if let Some(end) = tc.find("</w:tc>") {
                    let cell_xml = &tc[..end];
                    cells.push(docx_texts(cell_xml).join(""));
                }
            }
            blocks.push(cells);
        } else if !tr.trim().is_empty() && !tr.starts_with('>') {
            // 非表格内容:按段落切
            for p in tr.split("<w:p") {
                if let Some(end) = p.find("</w:p>") {
                    let text = docx_texts(&p[..end]).join("");
                    if !text.trim().is_empty() {
                        blocks.push(vec![text.trim().to_string()]);
                    }
                }
            }
        }
    }
    blocks
}

/// 解析一行(表格单元格或单段文本)为学生字段
fn parse_student_line(cells: &[String]) -> Option<(String, String, Option<String>, Option<String>)> {
    if cells.is_empty() {
        return None;
    }
    let mut no = String::new();
    let mut name = String::new();
    let mut gender: Option<String> = None;
    let mut notes: Vec<String> = Vec::new();

    // 表头检测:出现"姓名/学号/序号/性别"且该行没有可作为学号的数字,跳过
    let joined = cells.join(" ");
    if (joined.contains("姓名") || joined.contains("学号") || joined.contains("序号") || joined.contains("性别"))
        && !cells.iter().any(|c| !c.trim().is_empty() && c.trim().chars().all(|ch| ch.is_ascii_digit()))
    {
        return None;
    }

    for c in cells {
        let t = c.trim();
        if t.is_empty() {
            continue;
        }
        if t.chars().all(|ch| ch.is_ascii_digit()) && no.is_empty() {
            no = t.to_string();
        } else if t == "男" || t == "女" {
            if gender.is_none() {
                gender = Some(t.to_string());
            }
        } else if name.is_empty() && t.chars().count() >= 2 && t.chars().count() <= 4 {
            name = t.to_string();
        } else {
            notes.push(t.to_string());
        }
    }
    // 纯文本行(无表格):按空白/分隔符拆后再走同一规则
    if name.is_empty() && cells.len() == 1 {
        // 第一轮可能把整行误当备注塞进 notes,拆 token 前先清掉
        if notes.len() == 1 && notes[0] == joined {
            notes.clear();
        }
        let tokens: Vec<String> = joined
            .split(|ch: char| ch.is_whitespace() || ch == ',' || ch == '，' || ch == '、' || ch == '\t' || ch == '|')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();
        if tokens.len() >= 2 {
            for t in tokens {
                if t.chars().all(|ch| ch.is_ascii_digit()) && no.is_empty() {
                    no = t;
                } else if t == "男" || t == "女" {
                    if gender.is_none() {
                        gender = Some(t);
                    }
                } else if name.is_empty() && t.chars().count() >= 2 && t.chars().count() <= 4 {
                    name = t;
                } else {
                    notes.push(t);
                }
            }
        }
    }
    if name.is_empty() {
        return None;
    }
    let note = if notes.is_empty() {
        None
    } else {
        Some(notes.join(" "))
    };
    Some((no, name, gender, note))
}

/// 导入 Word(.docx)学生名单:优先解析表格,其次按段落行;
/// 有表头按 学号/姓名/性别/状态/备注 列名取值,其它列忽略;按学号匹配更新,否则新增
#[tauri::command]
pub fn import_students_docx(
    app: AppHandle,
    db: State<'_, Db>,
    class_id: i64,
) -> Result<CsvImportResult, String> {
    let fp = app
        .dialog()
        .file()
        .add_filter("Word 文档", &["docx", "doc"])
        .blocking_pick_file();
    let path = match fp {
        Some(tauri_plugin_dialog::FilePath::Path(p)) => p,
        Some(tauri_plugin_dialog::FilePath::Url(_)) => return Err("不支持从网络位置导入".to_string()),
        None => return Err("已取消导入".to_string()),
    };

    let raw = std::fs::File::open(&path).map_err(|e| format!("打开文件失败:{e}"))?;
    let mut archive = zip::ZipArchive::new(raw).map_err(|_| {
        "无法解析该文件,请确认是 Word 文档;旧版 .doc 请先在 Word 中另存为 .docx 再导入".to_string()
    })?;
    let mut xml = String::new();
    archive
        .by_name("word/document.xml")
        .map_err(|_| "Word 文档内容为空或格式不完整".to_string())?
        .read_to_string(&mut xml)
        .map_err(|e| format!("读取文档内容失败:{e}"))?;

    let blocks = split_blocks(&xml);
    let rows = parse_roster_rows(&blocks);
    if rows.is_empty() {
        return Err("文档中没有识别到学生行,请检查表格是否有 学号/姓名/性别 等表头".to_string());
    }
    import_students_rows_inner(&db, class_id, &rows)
}

/// 根据扩展名读取学生名单文件的原始行(统一入口)
fn read_student_rows(path: &str) -> Result<Vec<Vec<String>>, String> {
    let p = std::path::Path::new(path);
    let ext = p
        .extension()
        .and_then(|e| e.to_str())
        .map(|s| s.to_lowercase())
        .unwrap_or_default();
    match ext.as_str() {
        "csv" => read_csv_rows(path),
        "xlsx" | "xls" => read_excel_rows(path),
        "docx" | "doc" => read_docx_rows(path),
        "txt" => read_txt_rows(path),
        _ => Err(format!(
            "暂不支持 {ext} 格式的文件,请使用 CSV / Excel(xlsx,xls) / Word(docx) / 文本(txt)"
        )),
    }
}

/// 选择学生名单文件(多格式)
#[tauri::command]
pub fn pick_students_file(app: AppHandle) -> Result<Option<String>, String> {
    let fp = app
        .dialog()
        .file()
        .add_filter("名单文件", &["csv", "xlsx", "xls", "docx", "txt"])
        .blocking_pick_file();
    match fp {
        Some(tauri_plugin_dialog::FilePath::Path(p)) => Ok(Some(p.to_string_lossy().to_string())),
        Some(tauri_plugin_dialog::FilePath::Url(_)) => Err("不支持从网络位置导入".to_string()),
        None => Ok(None),
    }
}

/// 解析学生名单文件(拖拽或选择),返回预览行,不写库。
/// 支持 CSV / Excel(xlsx,xls) / Word(docx) / 文本(txt)。
/// 有表头按列名取 学号/姓名/性别/状态/备注,其它列一律忽略;无表头按启发式。
#[tauri::command]
pub fn parse_students_file(path: String) -> Result<Vec<StudentParseRow>, String> {
    let rows = read_student_rows(&path)?;
    let mut out: Vec<StudentParseRow> = parse_roster_rows(&rows).into_iter().map(|row| StudentParseRow {
        student_no: row.student_no, name: row.name, gender: row.gender, note: row.note, status: row.status,
        identity_number: row.identity_number, height_cm: row.height_cm, weight_kg: row.weight_kg,
        measurements: row.measurements, ok: true,
    }).collect();
    if out.is_empty() {
        // 一行都识别不出:把剩余行原样列出并标记无法识别,方便用户看到问题
        let mut seen = 0usize;
        for cells in &rows {
            let joined = cells.join(" ").trim().to_string();
            if joined.is_empty() {
                continue;
            }
            if out.iter().any(|r| r.name == joined) {
                continue;
            }
            out.push(StudentParseRow {
                student_no: None,
                name: joined,
                gender: None,
                note: None,
                status: None,
                identity_number: None, height_cm: None, weight_kg: None, measurements: Default::default(),
                ok: false,
            });
            seen += 1;
            if seen > 50 {
                break;
            }
        }
    }
    Ok(out)
}

/// 批量保存学生名单(前端预览确认后调用):按学号匹配更新,否则新增
#[tauri::command]
pub fn import_students_rows(
    db: State<'_, Db>,
    class_id: i64,
    rows: Vec<StudentImportRow>,
) -> Result<CsvImportResult, String> {
    import_students_rows_inner(&db, class_id, &rows)
}

/// 一键导入学生名单文件(选择文件后直接导入,无预览):
/// 支持 CSV / Excel(xlsx,xls) / Word(docx) / 文本(txt);按列名只取 学号/姓名/性别/状态/备注
#[tauri::command]
pub fn import_students_file(
    db: State<'_, Db>,
    class_id: i64,
    path: String,
) -> Result<CsvImportResult, String> {
    let rows = read_student_rows(&path)?;
    let list = parse_roster_rows(&rows);
    if list.is_empty() {
        return Err("文件中没有识别到学生行,请检查是否有 学号/姓名/性别 等表头".to_string());
    }
    import_students_rows_inner(&db, class_id, &list)
}

const ROSTER_ITEMS: &[(&str, &[&str])] = &[
    ("肺活量", &["肺活量"]),
    ("50米跑", &["50米跑", "50m跑"]),
    ("坐位体前屈", &["坐位体前屈", "坐姿体前屈"]),
    ("1分钟跳绳", &["跳绳"]),
    ("1分钟仰卧起坐", &["仰卧起坐"]),
    ("50米×8往返跑", &["50米×8", "50米x8", "50米*8", "50米8", "8×50米", "8x50米"]),
];

fn parse_roster_rows(rows: &[Vec<String>]) -> Vec<StudentImportRow> {
    let header = rows.iter().enumerate().find_map(|(index, row)| {
        let map = detect_header(row)?;
        let name = row.get(map.name?)?.trim();
        matches!(name, "姓名" | "学生姓名" | "学生名字" | "名字").then_some((index, row, map))
    });
    let Some((start, headings, map)) = header else {
        return parse_student_rows(rows).into_iter().map(|(student_no,name,gender,status,note)| StudentImportRow {
            student_no,name,gender,status,note,identity_number:None,height_cm:None,weight_kg:None,measurements:Default::default(),
        }).collect();
    };
    let headings: Vec<_> = headings.iter().map(|text| text.to_lowercase().replace('＊', "*").replace('✕', "×").replace('ｘ', "x").split_whitespace().collect::<String>()).collect();
    let find = |names: &[&str]| headings.iter().position(|header| {
        !cell_contains(header, &["标准分", "得分", "等级", "评分"]) && cell_contains(header, names)
    });
    let identity = find(&["身份证", "证件号码", "证件号", "公民身份号码"]);
    let height = find(&["身高"]);
    let weight = find(&["体重"]);
    rows[start+1..].iter().filter_map(|cells| {
        let (student_no, name, mut gender, status, note) = parse_student_row_h(cells, &map)?;
        if matches!(name.as_str(), "姓名" | "学生姓名" | "合计" | "平均") { return None; }
        let identity_number = cell_at(cells, identity).map(|s| s.trim_start_matches('\'').trim().to_owned());
        if gender.is_none() {
            gender = identity_number.as_deref().and_then(|id| {
                let bytes = id.as_bytes();
                if bytes.len() != 18 || !bytes[..17].iter().all(u8::is_ascii_digit) || !(bytes[17].is_ascii_digit() || matches!(bytes[17], b'X' | b'x')) { return None; }
                Some(if (bytes[16] - b'0') % 2 == 0 { "女" } else { "男" }.to_string())
            });
        }
        let parse = |index| cell_at(cells, index).and_then(|text| parse_number_or_time(&text)).filter(|value| value.is_finite() && *value >= 0.0);
        Some(StudentImportRow {
            student_no, name, gender, status, note, identity_number,
            height_cm: parse(height).filter(|value| *value > 0.0),
            weight_kg: parse(weight).filter(|value| *value > 0.0),
            measurements: ROSTER_ITEMS.iter().filter_map(|(name, aliases)| {
                parse(find(aliases)).map(|value| (name.to_string(), value))
            }).collect(),
        })
    }).collect()
}

/// 共享的写库逻辑(供 import_students_rows / import_students_file / import_students_docx 复用)
fn import_students_rows_inner(
    db: &State<'_, Db>,
    class_id: i64,
    rows: &[StudentImportRow],
) -> Result<CsvImportResult, String> {
    let mut conn = db.0.lock().map_err(|e| e.to_string())?;
    let tx = conn.transaction().map_err(|e| e.to_string())?;
    let mut inserted = 0usize;
    let mut updated = 0usize;
    for row in rows {
        let name = row.name.trim().to_string();
        if name.is_empty() {
            continue;
        }
        let no = row.student_no.as_deref().map(str::trim).filter(|s| !s.is_empty());
        let gender = row.gender.as_deref().and_then(normalize_gender);
        let note = row
            .note
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(|s| s.to_string());
        let status = row
            .status
            .as_deref()
            .map(normalize_status)
            .unwrap_or_else(|| "在班".to_string());
        let identity = row.identity_number.as_deref().map(str::trim).filter(|value| !value.is_empty());
        let mut existing = None;
        if let Some(identity) = identity {
            existing = tx.query_row("SELECT id FROM students WHERE class_id=?1 AND identity_number=?2", params![class_id, identity], |r| r.get::<_,i64>(0)).optional().map_err(|e| e.to_string())?;
        }
        if existing.is_none() {
            if let Some(student_no) = no {
                existing = tx.query_row("SELECT id FROM students WHERE class_id=?1 AND student_no=?2 AND name=?3", params![class_id, student_no, name], |r| r.get(0)).optional().map_err(|e| e.to_string())?;
            }
        }
        if existing.is_none() {
            existing = tx.query_row(
                "SELECT MIN(id) FROM students WHERE class_id=?1 AND name=?2 AND (?3 IS NULL OR identity_number IS NULL OR identity_number=?3) HAVING COUNT(*)=1",
                params![class_id, name, identity], |r| r.get(0),
            ).optional().map_err(|e| e.to_string())?;
        }
        let sid = if let Some(sid) = existing {
            tx.execute("UPDATE students SET gender=COALESCE(?1,gender), note=COALESCE(?2,note),
                 status=COALESCE(?3,status), identity_number=COALESCE(?4,identity_number),
                 height_cm=COALESCE(?5,height_cm), weight_kg=COALESCE(?6,weight_kg) WHERE id=?7",
                params![gender, note, row.status.as_ref().map(|_| &status), identity, row.height_cm, row.weight_kg, sid],
            ).map_err(|e| e.to_string())?;
            updated += 1;
            sid
        } else {
            tx.execute("INSERT INTO students (class_id,student_no,name,gender,note,status,identity_number,height_cm,weight_kg)
                VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9)",
                params![class_id,no,name,gender,note,status,identity,row.height_cm,row.weight_kg],
            ).map_err(|e| e.to_string())?;
            inserted += 1;
            tx.last_insert_rowid()
        };
        for (item, value) in &row.measurements {
            if !ROSTER_ITEMS.iter().any(|(name,_)| name == item) || !value.is_finite() || *value < 0.0 { continue; }
            tx.execute("INSERT INTO scores(student_id,item_id,score_date,round,value)
                SELECT ?1,id,date('now','localtime'),1,?3 FROM items
                WHERE name=?2 OR (?2='1分钟跳绳' AND name='跳绳' AND NOT EXISTS (SELECT 1 FROM items WHERE name=?2))
                ON CONFLICT(student_id,item_id,score_date,round) DO NOTHING", params![sid,item,value],
            ).map_err(|e| e.to_string())?;
        }
    }
    tx.commit().map_err(|e| e.to_string())?;
    Ok(CsvImportResult {
        inserted,
        updated,
        skipped: 0,
        message: format!("导入完成:新增 {inserted} 人,更新 {updated} 人"),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn xml_with_table(rows: &[&[&str]]) -> String {
        let mut x = String::from("<w:document><w:body>");
        x.push_str("<w:tbl><w:tblPr><w:tblW/></w:tblPr>");
        for row in rows {
            x.push_str("<w:tr><w:tc><w:p><w:r><w:t>");
            x.push_str(&row.join("</w:t></w:r></w:p></w:tc><w:tc><w:p><w:r><w:t>"));
            x.push_str("</w:t></w:r></w:p></w:tc></w:tr>");
        }
        x.push_str("</w:tbl></w:body></w:document>");
        x
    }

    #[test]
    fn parses_docx_table() {
        let xml = xml_with_table(&[
            &["学号", "姓名", "性别", "备注"],
            &["20260101", "张三", "男", ""],
            &["20260102", "李四", "女", "体委"],
        ]);
        let blocks = split_blocks(&xml);
        assert_eq!(blocks.len(), 3, "表头 + 2 行数据共 3 块");
        // 表头行应被解析器拒绝
        assert!(parse_student_line(&blocks[0]).is_none(), "表头应被跳过");
        let row0 = parse_student_line(&blocks[1]).unwrap();
        assert_eq!((row0.0.as_str(), row0.1.as_str(), row0.2.as_deref(), row0.3.as_deref()), ("20260101", "张三", Some("男"), None));
        let row1 = parse_student_line(&blocks[2]).unwrap();
        assert_eq!((row1.0.as_str(), row1.1.as_str(), row1.2.as_deref(), row1.3.as_deref()), ("20260102", "李四", Some("女"), Some("体委")));
    }

    #[test]
    fn parses_plain_text_lines() {
        let xml = "<w:document><w:body><w:p><w:r><w:t>1 王五 男</w:t></w:r></w:p><w:p><w:r><w:t>2 赵六 女 备注A</w:t></w:r></w:p></w:body></w:document>";
        let blocks = split_blocks(xml);
        assert_eq!(blocks.len(), 2);
        let r0 = parse_student_line(&blocks[0]).unwrap();
        assert_eq!((r0.0.as_str(), r0.1.as_str(), r0.2.as_deref()), ("1", "王五", Some("男")));
        let r1 = parse_student_line(&blocks[1]).unwrap();
        assert_eq!((r1.0.as_str(), r1.1.as_str(), r1.2.as_deref(), r1.3.as_deref()), ("2", "赵六", Some("女"), Some("备注A")));
    }

    #[test]
    fn handles_empty_and_header_only() {
        assert!(parse_student_line(&[]).is_none());
        assert!(parse_student_line(&["序号".to_string(), "姓名".to_string()]).is_none());
        // 单列文本 "姓名" 表头
        assert!(parse_student_line(&["姓名".to_string()]).is_none());
    }

    #[test]
    fn header_detect_and_column_filter() {
        // 带无关列的表头:只取 学号/姓名/性别/状态/备注,其它列忽略
        let rows: Vec<Vec<String>> = vec![
            vec!["序号".into(), "姓名".into(), "性别".into(), "出生日期".into(), "状态".into(), "备注".into(), "家长电话".into()],
            vec!["1".into(), "张三".into(), "男".into(), "2016-01-01".into(), "在班".into(), "体委".into(), "13900001111".into()],
            vec!["2".into(), "李四".into(), "女".into(), "2016-05-05".into(), "转出".into(), "".into(), "13900002222".into()],
        ];
        let parsed = parse_student_rows(&rows);
        assert_eq!(parsed.len(), 2, "表头行应被跳过,数据行2条");
        let (no0, name0, gender0, status0, note0) = &parsed[0];
        assert_eq!(no0.as_deref(), Some("1"));
        assert_eq!(name0, "张三");
        assert_eq!(gender0.as_deref(), Some("男"));
        assert_eq!(status0.as_deref(), Some("在班"));
        assert_eq!(note0.as_deref(), Some("体委"));
        // 无关列(出生日期、家长电话)没有被塞进备注
        assert_eq!(note0.as_deref(), Some("体委"));
        let (_, _, _, status1, note1) = &parsed[1];
        assert_eq!(status1.as_deref(), Some("转出"));
        assert!(note1.is_none());
    }

    #[test]
    fn score_header_detect_ignores_extra_columns() {
        // 成绩表:学号/姓名/成绩 + 无关数字列(如 序号 2),只取 学号 与 成绩列
        let rows: Vec<Vec<String>> = vec![
            vec!["学号".into(), "姓名".into(), "成绩".into(), "序号".into()],
            vec!["20260101".into(), "张三".into(), "132".into(), "8".into()],
            vec!["20260102".into(), "李四".into(), "3:55".into(), "9".into()],
        ];
        let hm = detect_header(&rows[0]).expect("应识别表头");
        assert_eq!(hm.no, Some(0));
        assert_eq!(hm.value, Some(2));
        let r0 = parse_score_row_h(&rows[1], &hm).unwrap();
        assert_eq!((r0.0.as_str(), r0.1), ("20260101", 132.0));
        let r1 = parse_score_row_h(&rows[2], &hm).unwrap();
        assert_eq!((r1.0.as_str(), r1.1), ("20260102", 235.0));
    }

    #[test]
    fn student_header_no_header_fallback() {
        // 无表头(纯文本行)仍按启发式解析;状态列不存在 → None(写库时默认在班)
        let rows: Vec<Vec<String>> = vec![
            vec!["1".into(), "王五".into(), "男".into()],
            vec!["2".into(), "赵六".into(), "女".into(), "备注A".into()],
        ];
        let parsed = parse_student_rows(&rows);
        assert_eq!(parsed.len(), 2);
        assert_eq!(parsed[0].1, "王五");
        assert_eq!(parsed[0].3, None);
        assert_eq!(parsed[1].3, None);
        assert_eq!(parsed[1].4.as_deref(), Some("备注A"));
    }
}

/// 数值转字符串并去掉多余的小数尾零(如 10.50 -> 10.5, 8.0 -> 8)
fn trim_num(v: f64) -> String {
    let s = format!("{v}");
    if s.contains('.') {
        let t = s.trim_end_matches('0').trim_end_matches('.');
        if t.is_empty() || t == "-" {
            "0".to_string()
        } else {
            t.to_string()
        }
    } else {
        s
    }
}

/// 导出前先写入 UTF-8 BOM,保证 Excel 直接打开不乱码
fn file_with_bom(path: &std::path::Path) -> Result<std::fs::File, String> {
    let mut f = std::fs::File::create(path).map_err(|e| format!("创建文件失败:{e}"))?;
    f.write_all(b"\xEF\xBB\xBF")
        .map_err(|e| format!("写入文件失败:{e}"))?;
    Ok(f)
}

fn pick_save_path(app: &AppHandle, default_name: &str) -> Result<std::path::PathBuf, String> {
    let fp = app
        .dialog()
        .file()
        .set_file_name(default_name)
        .add_filter("CSV 文件", &["csv"])
        .blocking_save_file();
    match fp {
        Some(tauri_plugin_dialog::FilePath::Path(p)) => Ok(p),
        Some(tauri_plugin_dialog::FilePath::Url(_)) => Err("不支持保存到网络位置".to_string()),
        None => Err("已取消导出".to_string()),
    }
}

fn pick_open_path(app: &AppHandle) -> Result<std::path::PathBuf, String> {
    let fp = app
        .dialog()
        .file()
        .add_filter("CSV 文件", &["csv"])
        .blocking_pick_file();
    match fp {
        Some(tauri_plugin_dialog::FilePath::Path(p)) => Ok(p),
        Some(tauri_plugin_dialog::FilePath::Url(_)) => Err("不支持从网络位置导入".to_string()),
        None => Err("已取消导入".to_string()),
    }
}

fn normalize_gender(s: &str) -> Option<String> {
    match s.trim() {
        "男" | "男性" | "1" | "M" | "m" | "male" | "Male" => Some("男".to_string()),
        "女" | "女性" | "2" | "F" | "f" | "female" | "Female" => Some("女".to_string()),
        _ => None,
    }
}

/// 导出班级学生名单 CSV(列:学号,姓名,性别,备注)
#[tauri::command]
pub fn export_students_csv(
    app: AppHandle,
    db: State<'_, Db>,
    class_id: i64,
) -> Result<String, String> {
    let conn = db.inner().0.lock().map_err(|e| e.to_string())?;
    let mut stmt = conn
        .prepare(
            "SELECT student_no, name, gender, note FROM students
             WHERE class_id = ?1 AND status = '在班' ORDER BY student_no, id",
        )
        .map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map(params![class_id], |r| {
            Ok((
                r.get::<_, Option<String>>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, Option<String>>(2)?,
                r.get::<_, Option<String>>(3)?,
            ))
        })
        .map_err(|e| e.to_string())?
        .collect::<rusqlite::Result<Vec<_>>>()
        .map_err(|e| e.to_string())?;

    let path = pick_save_path(&app, "学生名单.csv")?;
    let f = file_with_bom(&path)?;
    let mut wtr = csv::WriterBuilder::new().from_writer(f);
    wtr.write_record(["学号", "姓名", "性别", "备注"])
        .map_err(|e| e.to_string())?;
    for (no, name, gender, note) in &rows {
        wtr.write_record([
            no.as_deref().unwrap_or(""),
            name,
            gender.as_deref().unwrap_or(""),
            note.as_deref().unwrap_or(""),
        ])
        .map_err(|e| e.to_string())?;
    }
    wtr.flush().map_err(|e| e.to_string())?;
    Ok(format!("已导出 {} 名学生", rows.len()))
}

/// 导入班级学生名单 CSV:有表头按列名取 学号/姓名/性别/状态/备注,其它列忽略;
/// 无表头按第1~4列(学号,姓名,性别,备注)。按学号匹配,已存在则更新,不存在则新增
#[tauri::command]
pub fn import_students_csv(
    app: AppHandle,
    db: State<'_, Db>,
    class_id: i64,
) -> Result<CsvImportResult, String> {
    let path = pick_open_path(&app)?;
    let mut rdr = csv::ReaderBuilder::new()
        .has_headers(true)
        .from_path(&path)
        .map_err(|e| format!("读取 CSV 失败:{e}"))?;
    let header_cells: Vec<String> = rdr
        .headers()
        .map_err(|e| format!("读取表头失败:{e}"))?
        .iter()
        .map(|s| s.to_string())
        .collect();
    let hm = detect_header(&header_cells);

    let mut conn = db.0.lock().map_err(|e| e.to_string())?;
    let tx = conn.transaction().map_err(|e| e.to_string())?;

    let mut inserted = 0usize;
    let mut updated = 0usize;
    let mut skipped = 0usize;
    for rec in rdr.records() {
        let rec = match rec {
            Ok(r) => r,
            Err(_) => {
                skipped += 1;
                continue;
            }
        };
        let cells: Vec<String> = rec.iter().map(|s| s.to_string()).collect();
        let (student_no, name_raw, gender_raw, status_raw, note_raw) = if let Some(h) = &hm {
            (
                cell_at(&cells, h.no),
                cell_at(&cells, h.name),
                cell_at(&cells, h.gender),
                cell_at(&cells, h.status),
                cell_at(&cells, h.note),
            )
        } else {
            let get = |i: usize| cells.get(i).map(|s| s.trim().to_string()).filter(|s| !s.is_empty());
            (get(0), get(1), get(2), None, get(3))
        };
        let Some(student_no) = student_no else {
            skipped += 1;
            continue;
        };
        let Some(name) = name_raw else {
            skipped += 1;
            continue;
        };
        let gender = gender_raw.as_deref().and_then(normalize_gender);
        let status = status_raw.as_deref().map(normalize_status).unwrap_or_else(|| "在班".to_string());
        let note = note_raw;
        let existing: Option<i64> = tx
            .query_row(
                "SELECT id FROM students WHERE class_id = ?1 AND student_no = ?2 LIMIT 1",
                params![class_id, student_no],
                |r| r.get(0),
            )
            .ok();
        match existing {
            Some(sid) => {
                tx.execute(
                    "UPDATE students SET name = ?1, gender = ?2, note = ?3, status = ?4 WHERE id = ?5",
                    params![name, gender, note, status, sid],
                )
                .map_err(|e| e.to_string())?;
                updated += 1;
            }
            None => {
                tx.execute(
                    "INSERT INTO students (class_id, student_no, name, gender, note, status, created_at)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, datetime('now','localtime'))",
                    params![class_id, student_no, name, gender, note, status],
                )
                .map_err(|e| e.to_string())?;
                inserted += 1;
            }
        }
    }
    tx.commit().map_err(|e| e.to_string())?;
    Ok(CsvImportResult {
        inserted,
        updated,
        skipped,
        message: format!("导入完成:新增 {inserted} 人,更新 {updated} 人,跳过 {skipped} 行"),
    })
}

/// 保存文本文件(前端生成 CSV 等内容后传入,弹出保存对话框;UTF-8 BOM 便于 Excel 识别中文)
#[tauri::command]
pub fn save_text_file(
    app: AppHandle,
    content: String,
    default_name: String,
) -> Result<String, String> {
    let path = pick_save_path(&app, &default_name)?;
    let mut bytes = vec![0xEFu8, 0xBB, 0xBF];
    bytes.extend_from_slice(content.as_bytes());
    std::fs::write(&path, bytes).map_err(|e| e.to_string())?;
    Ok(format!("已保存到 {}", path.display()))
}

/// 读取文件并以 Base64 返回(文档格式转换:图片/PDF 等二进制文件在前端处理)
#[tauri::command]
pub fn read_file_base64(source_path: String) -> Result<String, String> {
    use base64::{engine::general_purpose::STANDARD, Engine};
    let bytes = std::fs::read(&source_path).map_err(|e| format!("读取文件失败:{e}"))?;
    Ok(STANDARD.encode(bytes))
}

/// 保存任意二进制文件(图片/PDF 等,弹出保存对话框,扩展名由 default_name 决定)
#[tauri::command]
pub fn save_binary_file(
    app: AppHandle,
    bytes: Vec<u8>,
    default_name: String,
) -> Result<String, String> {
    let fp = app
        .dialog()
        .file()
        .set_file_name(&default_name)
        .blocking_save_file();
    let path = match fp {
        Some(tauri_plugin_dialog::FilePath::Path(p)) => p,
        Some(tauri_plugin_dialog::FilePath::Url(_)) => {
            return Err("不支持保存到网络位置".to_string())
        }
        None => return Err("已取消保存".to_string()),
    };
    std::fs::write(&path, bytes).map_err(|e| e.to_string())?;
    Ok(format!("已保存到 {}", path.display()))
}

/// Excel 第一个工作表 → CSV 文本并弹出保存(文档格式转换用)
#[tauri::command]
pub fn xlsx_to_csv(app: AppHandle, source_path: String) -> Result<String, String> {
    let rows = read_excel_rows(&source_path)?;
    let mut out = String::new();
    for r in &rows {
        let cols: Vec<String> = r
            .iter()
            .map(|s| {
                if s.contains(',') || s.contains('"') || s.contains('\n') {
                    format!("\"{}\"", s.replace('"', "\"\""))
                } else {
                    s.clone()
                }
            })
            .collect();
        out.push_str(&cols.join(","));
        out.push('\n');
    }
    let name = std::path::Path::new(&source_path)
        .file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| "表格".to_string());
    save_text_file(app, out, format!("{name}.csv"))
}

/// 导出班级某日某轮次某项目的成绩 CSV(列:学号,姓名,成绩,备注)
#[tauri::command]
pub fn export_scores_csv(
    app: AppHandle,
    db: State<'_, Db>,
    class_id: i64,
    item_id: i64,
    score_date: String,
    round: Option<i64>,
) -> Result<String, String> {
    let round = round.unwrap_or(1).max(1);
    let conn = db.inner().0.lock().map_err(|e| e.to_string())?;
    let mut stmt = conn
        .prepare(
            "SELECT s.student_no, s.name, sc.value, sc.note
             FROM students s
             LEFT JOIN scores sc ON sc.student_id = s.id AND sc.item_id = ?2 AND sc.score_date = ?3 AND sc.round = ?4
             WHERE s.class_id = ?1 AND s.status = '在班'
             ORDER BY s.student_no, s.id",
        )
        .map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map(params![class_id, item_id, score_date, round], |r| {
            Ok((
                r.get::<_, Option<String>>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, Option<f64>>(2)?,
                r.get::<_, Option<String>>(3)?,
            ))
        })
        .map_err(|e| e.to_string())?
        .collect::<rusqlite::Result<Vec<_>>>()
        .map_err(|e| e.to_string())?;

    let path = pick_save_path(&app, format!("成绩_{score_date}.csv").as_str())?;
    let f = file_with_bom(&path)?;
    let mut wtr = csv::WriterBuilder::new().from_writer(f);
    wtr.write_record(["学号", "姓名", "成绩", "备注"])
        .map_err(|e| e.to_string())?;
    for (no, name, value, note) in &rows {
        wtr.write_record([
            no.as_deref().unwrap_or(""),
            name,
            &value.map(|v| trim_num(v)).unwrap_or_default(),
            note.as_deref().unwrap_or(""),
        ])
        .map_err(|e| e.to_string())?;
    }
    wtr.flush().map_err(|e| e.to_string())?;
    Ok(format!("已导出 {} 条成绩", rows.len()))
}

/// 导入班级某日某轮次某项目的成绩 CSV:有表头按列名取 学号/成绩/备注,其它列忽略;
/// 无表头按第1~3列(学号,成绩,备注);同日同轮次重复导入会覆盖
#[tauri::command]
pub fn import_scores_csv(
    app: AppHandle,
    db: State<'_, Db>,
    class_id: i64,
    item_id: i64,
    score_date: String,
    round: Option<i64>,
) -> Result<CsvImportResult, String> {
    let round = round.unwrap_or(1).max(1);
    let path = pick_open_path(&app)?;
    let mut rdr = csv::ReaderBuilder::new()
        .has_headers(true)
        .from_path(&path)
        .map_err(|e| format!("读取 CSV 失败:{e}"))?;
    let header_cells: Vec<String> = rdr
        .headers()
        .map_err(|e| format!("读取表头失败:{e}"))?
        .iter()
        .map(|s| s.to_string())
        .collect();
    let hm = detect_header(&header_cells);

    let mut conn = db.0.lock().map_err(|e| e.to_string())?;
    let tx = conn.transaction().map_err(|e| e.to_string())?;

    let mut inserted = 0usize;
    let mut skipped = 0usize;
    for rec in rdr.records() {
        let rec = match rec {
            Ok(r) => r,
            Err(_) => {
                skipped += 1;
                continue;
            }
        };
        let cells: Vec<String> = rec.iter().map(|s| s.to_string()).collect();
        let (student_no, value, note) = if let Some(h) = &hm {
            match parse_score_row_h(&cells, h) {
                Some((no, v, n)) => (Some(no), Some(v), n),
                None => (None, None, None),
            }
        } else {
            let get = |i: usize| cells.get(i).map(|s| s.trim().to_string()).filter(|s| !s.is_empty());
            let v = get(1).and_then(|s| parse_number_or_time(&s));
            let no = get(0);
            let note = get(2);
            match (no, v) {
                (Some(no), Some(v)) => (Some(no), Some(v), note),
                _ => (None, None, None),
            }
        };
        let (Some(student_no), Some(value)) = (student_no, value) else {
            skipped += 1;
            continue;
        };
        let student_id: Option<i64> = tx
            .query_row(
                "SELECT id FROM students WHERE class_id = ?1 AND student_no = ?2 LIMIT 1",
                params![class_id, student_no],
                |r| r.get(0),
            )
            .ok();
        let Some(student_id) = student_id else {
            skipped += 1;
            continue;
        };
        tx.execute(
            "INSERT INTO scores (student_id, item_id, score_date, round, value, note)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)
             ON CONFLICT(student_id, item_id, score_date, round)
             DO UPDATE SET value = excluded.value, note = excluded.note",
            params![student_id, item_id, score_date, round, value, note],
        )
        .map_err(|e| e.to_string())?;
        inserted += 1;
    }
    tx.commit().map_err(|e| e.to_string())?;
    Ok(CsvImportResult {
        inserted,
        updated: 0,
        skipped,
        message: format!("导入完成:{inserted} 条成绩已保存,跳过 {skipped} 行"),
    })
}
