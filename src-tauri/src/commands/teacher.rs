use crate::Db;
use crate::models::{Award, AwardPayload, TeacherProfile};
use rusqlite::{params, Connection};
use std::fs;
use std::path::PathBuf;
use tauri::{AppHandle, Manager, State};

/// 照片目录:app_data/photos/(原样保存,支持任意格式,不转码)
fn photos_dir(app: &AppHandle) -> Result<PathBuf, String> {
    let dir = app
        .path()
        .app_data_dir()
        .map_err(|e| e.to_string())?
        .join("photos");
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    Ok(dir)
}

/// 把所选文件复制到照片目录,返回存储文件名(时间戳_原文件名)
#[tauri::command]
pub fn upload_photo(app: AppHandle, source_path: String) -> Result<String, String> {
    let src = PathBuf::from(&source_path);
    if !src.exists() {
        return Err("文件不存在".to_string());
    }
    let file_name = src
        .file_name()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| "photo".to_string());
    let ts = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    let stored = format!("{ts}_{file_name}");
    let dir = photos_dir(&app)?;
    let dest = dir.join(&stored);
    fs::copy(&src, &dest).map_err(|e| format!("复制失败:{e}"))?;
    Ok(stored)
}

/// 返回照片目录下某文件的完整路径(前端用于预览/打开)
#[tauri::command]
pub fn photo_path(app: AppHandle, stored_name: String) -> Result<String, String> {
    let dir = photos_dir(&app)?;
    let p = dir.join(&stored_name);
    if p.exists() {
        Ok(p.to_string_lossy().to_string())
    } else {
        Err("照片不存在".to_string())
    }
}

#[tauri::command]
pub fn get_teacher_profile(db: State<'_, Db>) -> Result<TeacherProfile, String> {
    let conn = db.inner().0.lock().map_err(|e| e.to_string())?;
    let row = conn.query_row(
        "SELECT name, school, subject, phone, email, note, birth_date, ethnicity, hometown, education, degree, teaching_stage, job_title, teaching_since, research, certificates, experience, specialties FROM teacher_profile WHERE id = 1",
        [],
        |r| {
            Ok(TeacherProfile {
                name: r.get(0)?,
                school: r.get(1)?,
                subject: r.get(2)?,
                phone: r.get(3)?,
                email: r.get(4)?,
                note: r.get(5)?,
                birth_date: r.get(6)?,
                ethnicity: r.get(7)?,
                hometown: r.get(8)?,
                education: r.get(9)?,
                degree: r.get(10)?,
                teaching_stage: r.get(11)?,
                job_title: r.get(12)?,
                teaching_since: r.get(13)?,
                research: r.get(14)?,
                certificates: r.get(15)?,
                experience: r.get(16)?,
                specialties: r.get(17)?,

            })
        },
    );
    match row {
        Ok(p) => Ok(p),
        Err(rusqlite::Error::QueryReturnedNoRows) => Ok(TeacherProfile {
            name: String::new(),
            school: String::new(),
            subject: String::new(),
            phone: String::new(),
            email: String::new(),
            note: String::new(),
            birth_date: String::new(),
            ethnicity: String::new(),
            hometown: String::new(),
            education: String::new(),
            degree: String::new(),
            teaching_stage: String::new(),
            job_title: String::new(),
            teaching_since: String::new(),
            research: String::new(),
            certificates: String::new(),
            experience: String::new(),
            specialties: String::new(),

        }),
        Err(e) => Err(e.to_string()),
    }
}

#[tauri::command]
pub fn save_teacher_profile(
    db: State<'_, Db>,
    profile: TeacherProfile,
) -> Result<TeacherProfile, String> {
    let conn = db.inner().0.lock().map_err(|e| e.to_string())?;
    conn.execute(
        "INSERT INTO teacher_profile (id, name, school, subject, phone, email, note, birth_date, ethnicity, hometown, education, degree, teaching_stage, job_title, teaching_since, research, certificates, experience, specialties)
         VALUES (1, ?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18)
         ON CONFLICT(id) DO UPDATE SET
           name=excluded.name, school=excluded.school, subject=excluded.subject,
           phone=excluded.phone, email=excluded.email, note=excluded.note,
           birth_date=excluded.birth_date,
           ethnicity=excluded.ethnicity,
           hometown=excluded.hometown,
           education=excluded.education,
           degree=excluded.degree,
           teaching_stage=excluded.teaching_stage,
           job_title=excluded.job_title,
           teaching_since=excluded.teaching_since,
           research=excluded.research,
           certificates=excluded.certificates,
           experience=excluded.experience,
           specialties=excluded.specialties",
        params![
            profile.name.trim(),
            profile.school.trim(),
            profile.subject.trim(),
            profile.phone.trim(),
            profile.email.trim(),
            profile.note,
            profile.birth_date.trim(),
            profile.ethnicity.trim(),
            profile.hometown.trim(),
            profile.education.trim(),
            profile.degree.trim(),
            profile.teaching_stage.trim(),
            profile.job_title.trim(),
            profile.teaching_since.trim(),
            profile.research.trim(),
            profile.certificates.trim(),
            profile.experience.trim(),
            profile.specialties.trim(),
        ],
    )
    .map_err(|e| e.to_string())?;
    Ok(profile)
}

#[tauri::command]
pub fn list_awards(db: State<'_, Db>) -> Result<Vec<Award>, String> {
    let conn = db.inner().0.lock().map_err(|e| e.to_string())?;
    // 按获奖时间先后(升序)排列,便于回顾成长历程
    let mut stmt = conn
        .prepare("SELECT id, award_date, title, level, photos, description, created_at FROM awards ORDER BY award_date ASC, id ASC")
        .map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map([], |row| {
            let photos_json: String = row.get(4)?;
            let photos: Vec<String> = serde_json::from_str(&photos_json).unwrap_or_default();
            Ok(Award {
                id: row.get(0)?,
                award_date: row.get(1)?,
                title: row.get(2)?,
                level: row.get(3)?,
                photos,
                description: row.get(5)?,
                created_at: row.get(6)?,
            })
        })
        .map_err(|e| e.to_string())?;
    rows.collect::<rusqlite::Result<Vec<_>>>()
        .map_err(|e| e.to_string())
}

/// 新增/更新获奖记录。photos 为空时保留原照片,payload.remove_photos 指定要删除的照片
#[tauri::command]
pub fn save_award(
    app: AppHandle,
    db: State<'_, Db>,
    id: i64,
    payload: AwardPayload,
    photos: Vec<String>,
) -> Result<Award, String> {
    if payload.title.trim().is_empty() {
        return Err("请填写获奖名称".to_string());
    }
    let conn = db.inner().0.lock().map_err(|e| e.to_string())?;
    let mut final_photos: Vec<String> = photos;
    if id > 0 {
        // 编辑:合并已有照片(去掉要删除的)
        let old: String = conn
            .query_row(
                "SELECT photos FROM awards WHERE id = ?1",
                params![id],
                |r| r.get(0),
            )
            .map_err(|e| e.to_string())?;
        let old_photos: Vec<String> = serde_json::from_str(&old).unwrap_or_default();
        let mut merged: Vec<String> = old_photos;
        if !payload.remove_photos.is_empty() {
            merged.retain(|p| !payload.remove_photos.contains(p));
            remove_photo_files(&app, &payload.remove_photos)?;
        }
        for p in final_photos.drain(..) {
            if !merged.contains(&p) {
                merged.push(p);
            }
        }
        final_photos = merged;
        conn.execute(
            "UPDATE awards SET award_date = ?1, title = ?2, level = ?3, photos = ?4, description = ?5 WHERE id = ?6",
            params![
                payload.award_date,
                payload.title.trim(),
                payload.level,
                serde_json::to_string(&final_photos).map_err(|e| e.to_string())?,
                payload.description,
                id
            ],
        )
        .map_err(|e| e.to_string())?;
        fetch_award(&conn, id)
    } else {
        conn.execute(
            "INSERT INTO awards (award_date, title, level, photos, description) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![
                payload.award_date,
                payload.title.trim(),
                payload.level,
                serde_json::to_string(&final_photos).map_err(|e| e.to_string())?,
                payload.description
            ],
        )
        .map_err(|e| e.to_string())?;
        fetch_award(&conn, conn.last_insert_rowid())
    }
}

fn fetch_award(conn: &Connection, id: i64) -> Result<Award, String> {
    conn.query_row(
        "SELECT id, award_date, title, level, photos, description, created_at FROM awards WHERE id = ?1",
        params![id],
        |row| {
            let photos_json: String = row.get(4)?;
            let photos: Vec<String> = serde_json::from_str(&photos_json).unwrap_or_default();
            Ok(Award {
                id: row.get(0)?,
                award_date: row.get(1)?,
                title: row.get(2)?,
                level: row.get(3)?,
                photos,
                description: row.get(5)?,
                created_at: row.get(6)?,
            })
        },
    )
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn delete_award(app: AppHandle, db: State<'_, Db>, id: i64) -> Result<(), String> {
    let conn = db.inner().0.lock().map_err(|e| e.to_string())?;
    let photos: String = conn
        .query_row(
            "SELECT photos FROM awards WHERE id = ?1",
            params![id],
            |r| r.get(0),
        )
        .map_err(|e| e.to_string())?;
    conn.execute("DELETE FROM awards WHERE id = ?1", params![id])
        .map_err(|e| e.to_string())?;
    drop(conn);
    let list: Vec<String> = serde_json::from_str(&photos).unwrap_or_default();
    remove_photo_files(&app, &list)?;
    Ok(())
}

fn remove_photo_files(app: &AppHandle, names: &[String]) -> Result<(), String> {
    let dir = photos_dir(app)?;
    for n in names {
        let p = dir.join(n);
        if p.exists() {
            let _ = fs::remove_file(p);
        }
    }
    Ok(())
}

/// 读取文本类文档内容(txt/docx),供"上传后自动读出文字并填入获奖描述"
#[tauri::command]
pub fn parse_text_file(source_path: String) -> Result<String, String> {
    let src = PathBuf::from(&source_path);
    if !src.exists() {
        return Err("文件不存在".to_string());
    }
    let ext = src
        .extension()
        .map(|e| e.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    match ext.as_str() {
        "txt" | "md" => read_txt(&src),
        "docx" => read_docx(&src),
        _ => Err(format!(
            "暂不支持自动读取 .{ext} 的文字(图片/PDF 请打开原文件查看,并把要点粘贴到描述框)"
        )),
    }
}

fn read_txt(src: &std::path::Path) -> Result<String, String> {
    let bytes = fs::read(src).map_err(|e| e.to_string())?;
    // 优先 UTF-8;中文系统常用 GBK 编码,失败时按 GBK 解码
    match String::from_utf8(bytes.clone()) {
        Ok(s) => Ok(s.trim().to_string()),
        Err(_) => {
            use encoding_rs::GBK;
            let (cow, _, _) = GBK.decode(&bytes);
            Ok(cow.into_owned().trim().to_string())
        }
    }
}

fn read_docx(src: &std::path::Path) -> Result<String, String> {
    let file = fs::File::open(src).map_err(|e| e.to_string())?;
    let mut archive = zip::ZipArchive::new(file).map_err(|e| format!("无法打开文档:{e}"))?;
    let mut xml = String::new();
    {
        use std::io::Read;
        let mut entry = archive
            .by_name("word/document.xml")
            .map_err(|_| "文档格式异常(word/document.xml 缺失)".to_string())?;
        entry
            .read_to_string(&mut xml)
            .map_err(|e| e.to_string())?;
    }
    // 提取 <w:t ...>文字</w:t>,遇到段落结束 </w:p> 换行
    let mut out = String::new();
    let mut rest = xml.as_str();
    while !rest.is_empty() {
        if let Some(start) = rest.find("<w:t") {
            if let Some(p_end) = rest.find("</w:p>") {
                if p_end < start {
                    out.push('\n');
                    rest = &rest[p_end + 6..];
                    continue;
                }
            }
            let after = &rest[start..];
            if let Some(tag_end) = after.find('>') {
                let content_start = tag_end + 1;
                let content = &after[content_start..];
                if let Some(end) = content.find("</w:t>") {
                    out.push_str(&content[..end]);
                    rest = &after[content_start + end + 6..];
                    continue;
                }
            }
        }
        if let Some(p_end) = rest.find("</w:p>") {
            out.push('\n');
            rest = &rest[p_end + 6..];
            continue;
        }
        break;
    }
    let text: String = out.chars().filter(|&c| c != '\u{0}').collect();
    let text = text.trim().to_string();
    if text.is_empty() {
        Err("文档中没有可读取的文字(可能是扫描图片型文档)".to_string())
    } else {
        Ok(text)
    }
}
