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

#[tauri::command]
pub async fn lip_sync(request: tauri::ipc::Request<'_>) -> Result<serde_json::Value,String> {
    let tauri::ipc::InvokeBody::Raw(buffer)=request.body() else {return Err("需要 WAV 音频".into())};
    if !buffer.starts_with(b"RIFF") || buffer.get(8..12)!=Some(b"WAVE") || buffer.len()>9_600_044 {
        return Err("请提供五分钟内的配音".into());
    }
    let wav=buffer.to_vec();
    tauri::async_runtime::spawn_blocking(move || {
        let bundled=std::env::current_exe().ok().and_then(|p|p.parent().map(|d|d.join("tools/rhubarb/rhubarb.exe")));
        let installed=std::env::var_os("LOCALAPPDATA").map(std::path::PathBuf::from)
            .map(|d|d.join("TiyuZhijiao/rhubarb/Rhubarb-Lip-Sync-1.14.0-Windows/rhubarb.exe"));
        let extension=super::extensions::avatar_path()?.join("rhubarb/rhubarb.exe");
        let exe=Some(extension).into_iter().chain(bundled).chain(installed).find(|p|p.is_file()).ok_or("未安装 Rhubarb 口型引擎")?;
        let mut nonce=[0;8];
        getrandom::fill(&mut nonce).map_err(|e|e.to_string())?;
        let dir=std::env::temp_dir().join(format!("ty-lips-{:016x}",u64::from_le_bytes(nonce)));
        fs::create_dir(&dir).map_err(|e|e.to_string())?;
        let result=(||->Result<serde_json::Value,String>{
            fs::write(dir.join("voice.wav"),wav).map_err(|e|e.to_string())?;
            let mut cmd=Command::new(exe);
            #[cfg(windows)]
            {
                use std::os::windows::process::CommandExt;
                cmd.creation_flags(0x08000000);
            }
            let output=cmd.current_dir(&dir).args(["-r","phonetic","-f","json","voice.wav"]).output().map_err(|e|e.to_string())?;
            if !output.status.success(){return Err("无法分析录音，检查 Rhubarb 资源或音频格式".into())}
            let mut data:serde_json::Value=serde_json::from_slice(&output.stdout).map_err(|e|e.to_string())?;
            Ok(data["mouthCues"].take())
        })();
        let _=fs::remove_file(dir.join("voice.wav"));
        let _=fs::remove_dir(dir);
        result
    }).await.map_err(|e|e.to_string())?
}

#[tauri::command]
pub async fn latent_video(video:String,audio:String,destination:String,steps:u8,scale:f32)->Result<String,String>{
    tauri::async_runtime::spawn_blocking(move || {
        use std::path::PathBuf;
        let root=PathBuf::from(std::env::var_os("LOCALAPPDATA").ok_or("未找到本地目录")?).join("TiyuZhijiao/Latent15");
        let py=root.join(".venv/Scripts/python.exe");
        let dest=PathBuf::from(destination);
        if !dest.extension().is_some_and(|v|v.eq_ignore_ascii_case("mp4")) || dest.exists(){return Err("请使用新的 MP4 文件名，避免覆盖原文件".into())}
        if !py.is_file() || !root.join("scripts/inference.py").is_file() || !root.join("checkpoints/ls15.pt").is_file(){return Err("本机尚未配置完整的 LatentSync 1.5 环境和模型".into())}
        let mut nonce=[0;8];
        getrandom::fill(&mut nonce).map_err(|e|e.to_string())?;
        let task=format!("job{:016x}",u64::from_le_bytes(nonce));
        let dir=root.join(&task);
        fs::create_dir(&dir).map_err(|e|e.to_string())?;
        let result=(||->Result<String,String>{
            let mut command=Command::new(py);
            #[cfg(windows)]
            {
                use std::os::windows::process::CommandExt;
                command.creation_flags(0x08000000);
            }
            let out=command.current_dir(&root).env("PYTHONUTF8","1").env("HF_HUB_OFFLINE","1")
                .args(["-c",include_str!("../../../scripts/latent_video.py"),&task,&video,&audio,&steps.clamp(20,50).to_string(),&scale.clamp(1.,3.).to_string()])
                .output().map_err(|e|e.to_string())?;
            let file=dir.join("out.mp4");
            if !out.status.success() || !file.is_file(){
                let log=String::from_utf8_lossy(&out.stderr);
                return Err(format!("口型生成失败：{}",log.lines().last().unwrap_or("检查视频人脸、模型及显存")));
            }
            let mut src=fs::File::open(file).map_err(|e|e.to_string())?;
            let mut target=fs::File::create_new(&dest).map_err(|e|e.to_string())?;
            std::io::copy(&mut src,&mut target).map_err(|e|e.to_string())?;
            Ok(format!("已保存到 {}",dest.display()))
        })();
        let _=fs::remove_dir_all(dir);
        result
    }).await.map_err(|e|e.to_string())?
}
