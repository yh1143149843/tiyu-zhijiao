use serde_json::json;

fn path_exists(paths: &[&str]) -> bool {
    paths.iter().any(|p| std::path::Path::new(p).exists())
}

/// 检测本机已安装的文档/音视频转换引擎
/// soffice=LibreOffice(Word/PPT/Excel→PDF 等);wps=WPS Office;ffmpeg=音视频转换
#[tauri::command]
pub fn detect_engines() -> Result<serde_json::Value, String> {
    let soffice = path_exists(&[
        r"C:\Program Files\LibreOffice\program\soffice.exe",
        r"C:\Program Files (x86)\LibreOffice\program\soffice.exe",
    ]);
    let wps_dir = path_exists(&[
        r"C:\Users\Administrator\AppData\Local\Kingsoft\WPS Office",
        r"C:\Program Files\Kingsoft\WPS Office",
        r"C:\Program Files (x86)\Kingsoft\WPS Office",
    ]);
    let wps = wps_dir && path_exists(&[
        r"C:\Users\Administrator\AppData\Local\Kingsoft\WPS Office\ksolaunch.exe",
        r"C:\Program Files\Kingsoft\WPS Office\ksolaunch.exe",
        r"C:\Program Files (x86)\Kingsoft\WPS Office\ksolaunch.exe",
    ]);
    let ffmpeg = path_exists(&[
        r"C:\ffmpeg\bin\ffmpeg.exe",
        r"C:\tools\ffmpeg\bin\ffmpeg.exe",
        r"D:\ffmpeg\bin\ffmpeg.exe",
        r"E:\ffmpeg\bin\ffmpeg.exe",
        r"F:\ffmpeg\bin\ffmpeg.exe",
    ]) || which("ffmpeg");
    Ok(json!({
        "soffice": soffice,
        "wps": wps,
        "ffmpeg": ffmpeg,
    }))
}

fn which(name: &str) -> bool {
    #[cfg(windows)]
    {
        let out = std::process::Command::new("where.exe")
            .arg(name)
            .output();
        matches!(out, Ok(o) if o.status.success())
    }
    #[cfg(not(windows))]
    {
        false
    }
}
