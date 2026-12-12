use base64::{engine::general_purpose::STANDARD, Engine};
use std::{fs, path::{Path, PathBuf}, process::{Command, Output}, time::{SystemTime, UNIX_EPOCH}};
use tauri::AppHandle;
use tauri_plugin_dialog::DialogExt;

#[tauri::command]
pub async fn pick_audio_files(app: AppHandle) -> Result<Vec<String>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let selected = app.dialog().file().set_title("选择音视频文件")
            .add_filter("音视频", &["mp4","mov","avi","mkv","flv","wmv","m4v","mpeg","ts","mp3", "wav", "m4a", "aac", "flac", "ogg", "opus", "wma", "aiff", "amr", "m4b", "webm"])
            .blocking_pick_files().unwrap_or_default();
        selected.into_iter().map(|file| file.into_path()
            .map(|path| path.to_string_lossy().into_owned())
            .map_err(|error| error.to_string())).collect()
    }).await.map_err(|error| error.to_string())?
}

fn command(program: impl AsRef<std::ffi::OsStr>) -> Command {
    let mut cmd = Command::new(program);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x08000000);
    }
    cmd
}

fn check(result: std::io::Result<Output>) -> Result<(), String> {
    let result = result.map_err(|e| format!("无法启动转换程序：{e}"))?;
    if result.status.success() { return Ok(()); }
    let error = String::from_utf8_lossy(&result.stderr);
    Err(format!("转换失败：{}", error.trim().chars().take(700).collect::<String>()))
}

#[derive(Default, Clone, serde::Deserialize)]
pub struct MediaEdit {
    start: f64,
    end: Option<f64>,
    volume: Option<f64>,
}

fn convert(source: &Path, folder: &Path, kind: &str, edit: &MediaEdit) -> Result<(), String> {
    let stem = source.file_stem().ok_or("无法读取文件名")?;
    let extension = source.extension().and_then(|s| s.to_str()).unwrap_or("").to_ascii_lowercase();
    let target = folder.join(stem).with_extension(kind);
    match (extension.as_str(), kind) {
        (_, "mp3" | "wav" | "m4a" | "flac" | "ogg" | "opus") => {
            let program = ffmpeg();
            let mut job = command(program);
            job.args(["-v","error","-nostdin","-n","-protocol_whitelist","file,pipe","-i"]).arg(source);
            if edit.start < 0.0 || edit.end.is_some_and(|end| end <= edit.start) {
                return Err("结束时间须晚于开始时间".into());
            }
            job.arg("-ss").arg(edit.start.to_string());
            if let Some(end) = edit.end { job.arg("-t").arg((end-edit.start).to_string()); }
            let volume = edit.volume.unwrap_or(100.0).clamp(0.0,200.0);
            check(job.args(["-map","0:a:0","-vn","-af",&format!("volume={}",volume/100.0)]).arg(&target).output())
                .map_err(|error| format!("{error}。请确认已安装 FFmpeg，并重新启动体育智教。"))?;
        }
        ("pdf", "docx" | "xlsx" | "pptx" | "png") => {
            let modules = std::env::var_os("LOCALAPPDATA").map(PathBuf::from)
                .ok_or("找不到本机应用数据目录")?.join("TiyuZhijiao").join("conversion-python");
            let script = include_str!("../../../scripts/convert_pdf.py");
            let output = if kind == "png" { folder } else { &target };
            check(command("python.exe").env("PYTHONPATH", modules).env("PYTHONUTF8", "1")
                .args(["-c", script]).arg(source).arg(output).arg(kind).output())
                .map_err(|error| format!("{error}。如缺少 PDF 工具，请运行 scripts/install_document_tools.ps1。"))?;
        }
        ("doc" | "docx" | "odt" | "xls" | "xlsx" | "ods" | "ppt" | "pptx" | "odp", "pdf") => {
            let office = [
                r"C:\Program Files\LibreOffice\program\soffice.com",
                r"C:\Program Files (x86)\LibreOffice\program\soffice.com",
            ].into_iter().find(|p| Path::new(p).is_file());
            if let Some(office) = office {
                let profile = reqwest::Url::from_directory_path(folder.join("lo-profile"))
                    .map_err(|_| "无法创建 LibreOffice 转换环境")?;
                let flag = format!("-env:UserInstallation={profile}");
                check(command(office).arg(flag).args(["--headless", "--convert-to", "pdf", "--outdir"])
                    .arg(folder).arg(source).output())?;
                let _ = fs::remove_dir_all(folder.join("lo-profile"));
            } else {
                let script = include_str!("../../../scripts/office_to_pdf.ps1");
                let bytes: Vec<_> = script.encode_utf16().flat_map(u16::to_le_bytes).collect();
                check(command("powershell.exe").args(["-NoProfile", "-NonInteractive", "-STA", "-EncodedCommand"])
                    .arg(STANDARD.encode(bytes)).env("TIYU_CONVERT_SOURCE", source)
                    .env("TIYU_CONVERT_TARGET", &target).output())?;
            }
        }
        _ => return Err("所选文件格式不支持此转换。".into()),
    }
    if (kind == "png" && fs::read_dir(folder).map_err(|e| e.to_string())?.next().is_none())
        || (kind != "png" && !target.is_file())
    {
        return Err("转换程序没有生成输出文件。".into());
    }
    Ok(())
}

#[tauri::command]
pub async fn convert_documents(app: AppHandle, sources: Vec<String>, kind: String, edit: Option<MediaEdit>) -> Result<Option<String>, String> {
    if sources.is_empty() { return Ok(None); }
    tauri::async_runtime::spawn_blocking(move || {
        let Some(folder) = app.dialog().file().set_title("选择转换结果保存位置").blocking_pick_folder() else {
            return Ok(None);
        };
        let folder = folder.into_path().map_err(|e| e.to_string())?;
        let id = SystemTime::now().duration_since(UNIX_EPOCH).map_err(|e| e.to_string())?.as_millis();
        let batch = folder.join(format!("体育智教转换-{id}"));
        fs::create_dir(&batch).map_err(|e| e.to_string())?;
        for (index, source) in sources.iter().enumerate() {
            let path = fs::canonicalize(source).map_err(|e| e.to_string())?;
            // Office automation expects standard Windows paths instead of verbatim paths.
            let normalized = path.to_string_lossy();
            let source = if let Some(unc) = normalized.strip_prefix(r"\\?\UNC\") {
                PathBuf::from(format!(r"\\{unc}"))
            } else { PathBuf::from(normalized.strip_prefix(r"\\?\").unwrap_or(&normalized)) };
            let output = if sources.len() == 1 { batch.clone() } else { batch.join(format!("{:02}", index + 1)) };
            if output != batch { fs::create_dir(&output).map_err(|e| e.to_string())?; }
            convert(&source, &output, &kind, &edit.clone().unwrap_or_default())
                .map_err(|e| format!("{}：{e}\n输出文件夹：{}", source.display(), batch.display()))?;
        }
        Ok(Some(batch.to_string_lossy().into_owned()))
    }).await.map_err(|e| e.to_string())?
}

fn ffmpeg() -> PathBuf {
            let winget = std::env::var_os("LOCALAPPDATA").map(PathBuf::from)
                .map(|root| root.join("Microsoft/WinGet/Packages"));
            let installed = winget.and_then(|root| fs::read_dir(root).ok()).into_iter().flatten()
                .filter_map(Result::ok).filter(|entry| entry.file_name().to_string_lossy().starts_with("Gyan.FFmpeg_"))
                .filter_map(|entry| fs::read_dir(entry.path()).ok()).flatten().filter_map(Result::ok)
                .map(|entry| entry.path().join("bin/ffmpeg.exe")).find(|path| path.is_file());
            installed.unwrap_or_else(|| PathBuf::from("ffmpeg.exe"))

}

#[tauri::command]
pub async fn preview_media(source: String, start: f64, end: Option<f64>, volume:f64) -> Result<String,String> {
    tauri::async_runtime::spawn_blocking(move || {
        if !Path::new(&source).is_file() || start < 0.0 || end.is_some_and(|v| v<=start) {
            return Err("请检查文件和剪辑时间".into());
        }
        let duration = end.map_or(20.0,|v|(v-start).min(20.0));
        let result = command(ffmpeg()).args(["-v","error","-nostdin","-protocol_whitelist","file,pipe",
            "-ss",&start.to_string(),"-i",&source,"-t",&duration.to_string(),"-map","0:v:0?","-map","0:a:0",
            "-vf","scale=480:-2,fps=15","-c:v","libx264","-preset","ultrafast","-pix_fmt","yuv420p",
            "-af",&format!("volume={}",volume.clamp(0.0,200.0)/100.0),"-c:a","aac",
            "-movflags","frag_keyframe+empty_moov","-f","mp4","pipe:1"]).output().map_err(|_|"请先安装 FFmpeg")?;
        if !result.status.success() || result.stdout.is_empty() {return Err("无法预览，请检查文件是否含音轨及起始位置".into());}
        Ok(STANDARD.encode(result.stdout))
    }).await.map_err(|e| e.to_string())?
}
