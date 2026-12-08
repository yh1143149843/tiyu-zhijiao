use std::{fs, io::Cursor, path::Path, process::Command};

const ENGINE: &[u8] = include_bytes!("../../../vendor/ppt-master-engine.zip");
const ADAPTER: &str = include_str!("../../../scripts/render_unit_ppt.py");

fn validate_slide(svg: &str) -> Result<(), String> {
    use quick_xml::events::Event;
    let mut xml = quick_xml::Reader::from_str(svg);
    loop {
        match xml.read_event().map_err(|e| e.to_string())? {
            Event::Start(node) | Event::Empty(node) => {
                if !matches!(node.name().as_ref(), b"svg" | b"rect" | b"text") {
                    return Err("课件包含不支持的绘图元素。".into());
                }
                for attr in node.attributes() {
                    let attr = attr.map_err(|e| e.to_string())?;
                    if !matches!(attr.key.as_ref(), b"xmlns" | b"width" | b"height" | b"viewBox" |
                        b"x" | b"y" | b"fill" | b"font-size" | b"font-family" | b"font-weight") {
                        return Err("课件包含不支持的绘图属性。".into());
                    }
                }
            }
            Event::Text(_) | Event::End(_) => {}
            Event::Eof => return Ok(()),
            _ => return Err("课件包含不支持的 XML 内容。".into()),
        }
    }
}

fn export(root: &Path, slides: &[String], animated: bool) -> Result<Vec<u8>, String> {
    let engine = root.join("engine");
    let mut archive = zip::ZipArchive::new(Cursor::new(ENGINE)).map_err(|e| e.to_string())?;
    archive.extract(&engine).map_err(|e| e.to_string())?;
    let source = root.join("slides");
    fs::create_dir(&source).map_err(|e| e.to_string())?;
    for (index, slide) in slides.iter().enumerate() {
        validate_slide(slide)?;
        fs::write(source.join(format!("{:03}.svg", index+1)), slide).map_err(|e| e.to_string())?;
    }

    let python_modules = std::env::var_os("LOCALAPPDATA")
        .map(std::path::PathBuf::from)
        .ok_or("找不到本机应用数据目录")?.join("TiyuZhijiao").join("ppt-master-python");
    let dest = root.join("lesson.pptx");
    let mut command = Command::new("python.exe");
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x08000000);
    }
    let output = command.env("PYTHONPATH", python_modules).env("PYTHONUTF8", "1")
        .args(["-B", "-c", ADAPTER]).arg(&engine).arg(&source).arg(&dest)
        .arg(if animated {"1"} else {"0"})
        .output().map_err(|e| format!("无法启动 PPT Master，请安装 Python。{e}"))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let detail = stderr.lines().rev().find(|line| !line.trim().is_empty()).unwrap_or("转换未完成");
        return Err(format!("PPT Master 导出失败：{detail}"));
    }
    fs::read(dest).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn render_unit_ppt_master(slides: Vec<String>, animated: bool) -> Result<Vec<u8>, String> {
    if slides.is_empty() || slides.len() > 160 || slides.iter().any(|svg| svg.len() > 64_000) {
        return Err("课件页数或单页内容超出导出范围。".into());
    }
    tauri::async_runtime::spawn_blocking(move || {
        let mut nonce = [0_u8; 8];
        getrandom::fill(&mut nonce).map_err(|e| e.to_string())?;
        let root = std::env::temp_dir().join(format!("tiyu-ppt-{:016x}", u64::from_le_bytes(nonce)));
        fs::create_dir(&root).map_err(|e| e.to_string())?;
        let result = export(&root, &slides, animated);
        let _ = fs::remove_dir_all(root);
        result
    }).await.map_err(|e| e.to_string())?
}
