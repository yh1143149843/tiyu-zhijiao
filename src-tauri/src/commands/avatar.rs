use base64::{engine::general_purpose::STANDARD, Engine};
use std::{fs, process::Command};
use tauri_plugin_dialog::DialogExt;

#[tauri::command]
pub async fn save_avatar_video(app: tauri::AppHandle, request: tauri::ipc::Request<'_>) -> Result<(), String> {
    let tauri::ipc::InvokeBody::Raw(buffer) = request.body() else {
        return Err("未收到视频文件。".into());
    };
    if !buffer.starts_with(&[0x1a, 0x45, 0xdf, 0xa3]) || buffer.len() > 64 * 1024 * 1024 {
        return Err("视频内容无效或文件过大。".into());
    }
    let video = buffer.to_vec();
    tauri::async_runtime::spawn_blocking(move || {
        let selected = app.dialog().file().set_file_name("体育数字人.webm")
            .add_filter("WebM 视频", &["webm"]).blocking_save_file()
            .ok_or("已取消保存")?;
        let path = selected.into_path().map_err(|error| error.to_string())?;
        fs::write(path, video).map_err(|error| error.to_string())
    }).await.map_err(|error| error.to_string())?
}

#[tauri::command]
pub async fn avatar_voice(text: String, style: String) -> Result<serde_json::Value, String> {
    if text.trim().is_empty() || text.chars().count() > 2200 || !matches!(style.as_str(), "boy" | "young" | "older") {
        return Err("请填写不超过 2200 字的讲稿，并选择声音风格。".into());
    }
    tauri::async_runtime::spawn_blocking(move || {
        let mut nonce = [0; 8];
        getrandom::fill(&mut nonce).map_err(|error| error.to_string())?;
        let dir = std::env::temp_dir().join(format!("tiyu-avatar-{:016x}", u64::from_le_bytes(nonce)));
        fs::create_dir(&dir).map_err(|error| error.to_string())?;
        let result = (|| -> Result<serde_json::Value, String> {
            let input = dir.join("script.txt");
            let audio = dir.join("voice.wav");
            fs::write(&input, text).map_err(|error| error.to_string())?;
            let script: Vec<_> = include_str!("../../../scripts/avatar_voice.ps1")
                .encode_utf16().flat_map(u16::to_le_bytes).collect();
            let mut command = Command::new("powershell.exe");
            #[cfg(windows)]
            {
                use std::os::windows::process::CommandExt;
                command.creation_flags(0x08000000);
            }
            let output = command.args(["-NoProfile", "-NonInteractive", "-EncodedCommand"])
                .arg(STANDARD.encode(script))
                .env("TIYU_AVATAR_TEXT", input).env("TIYU_AVATAR_STYLE", style).env("TIYU_AVATAR_WAV", &audio)
                .output().map_err(|error| error.to_string())?;
            if !output.status.success() {
                return Err("Windows 中文语音合成失败。请检查系统是否已安装简体中文语音。".into());
            }
            let info: serde_json::Value = serde_json::from_slice(&output.stdout).map_err(|error| error.to_string())?;
            let wav = fs::read(audio).map_err(|error| error.to_string())?;
            if wav.len() > 9_601_024 { return Err("合成语音超过 5 分钟，请缩短讲稿。".into()); }
            Ok(serde_json::json!({"audio":STANDARD.encode(wav),"cues":info["cues"]}))
        })();
        let _ = fs::remove_dir_all(dir);
        result
    }).await.map_err(|error| error.to_string())?
}
