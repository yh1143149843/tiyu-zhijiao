use base64::{engine::general_purpose::STANDARD, Engine};
use serde::Deserialize;
use serde_json::{json, Value};
use std::{path::Path, process::{Child, Command, Stdio}, sync::Mutex, time::Duration};
use tauri_plugin_dialog::DialogExt;

const SERVER: &str = "http://127.0.0.1:8188";
static PORTABLE: Mutex<Option<Child>> = Mutex::new(None);

fn client() -> Result<reqwest::Client, String> {
    reqwest::Client::builder()
        .no_proxy()
        .redirect(reqwest::redirect::Policy::none())
        .timeout(Duration::from_secs(15))
        .build()
        .map_err(|error| error.to_string())
}

async fn request_json(request: reqwest::RequestBuilder) -> Result<Value, String> {
    let response = request.send().await
        .map_err(|_| "没有连接到本机 ComfyUI。请先启动 ComfyUI（端口 8188）。".to_string())?;
    let status = response.status();
    let body: Value = response.json().await.map_err(|_| "本机服务返回了无效响应。".to_string())?;
    if !status.is_success() {
        let detail = body.pointer("/error/message").and_then(Value::as_str).unwrap_or("请检查 ComfyUI 中的模型和任务设置。");
        return Err(format!("ComfyUI 请求失败（{status}）：{detail}"));
    }
    Ok(body)
}

#[tauri::command]
pub async fn comfy_pick_folder(app: tauri::AppHandle) -> Result<Option<String>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        app.dialog().file().set_title("选择 ComfyUI 解压目录").blocking_pick_folder()
            .map(|folder| folder.into_path().map(|path| path.to_string_lossy().into_owned()).map_err(|error| error.to_string()))
            .transpose()
    }).await.map_err(|error| error.to_string())?
}

#[tauri::command]
pub async fn comfy_start(folder: String) -> Result<(), String> {
    if comfy_models().await.is_ok() {
        return Ok(());
    }
    let root = Path::new(&folder).canonicalize().map_err(|_| "找不到 ComfyUI 解压目录。")?;
    let python = root.join("python_embeded").join("python.exe");
    if !python.is_file() || !root.join("ComfyUI").join("main.py").is_file() {
        return Err("请选择包含 ComfyUI 和 python_embeded 两个文件夹的官方便携版目录。".into());
    }
    let mut current = PORTABLE.lock().map_err(|error| error.to_string())?;
    if let Some(child) = current.as_mut() {
        if child.try_wait().map_err(|error| error.to_string())?.is_none() {
            return Ok(());
        }
    }
    let log = std::fs::File::create(root.join("tiyu-comfyui.log")).map_err(|error| error.to_string())?;
    let mut command = Command::new(python);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x08000000);
    }
    let process = command.current_dir(root)
        .args(["-s", "ComfyUI/main.py", "--windows-standalone-build", "--listen", "127.0.0.1", "--port", "8188", "--disable-all-custom-nodes"])
        .stdin(Stdio::null()).stdout(Stdio::from(log.try_clone().map_err(|error| error.to_string())?))
        .stderr(Stdio::from(log)).spawn().map_err(|error| format!("无法启动 ComfyUI：{error}"))?;
    *current = Some(process);
    Ok(())
}

#[tauri::command]
pub async fn comfy_models() -> Result<Vec<String>, String> {
    let body = request_json(client()?.get(format!("{SERVER}/models/checkpoints"))).await?;
    let models = body.as_array().ok_or("ComfyUI 返回了无效的模型清单。")?;
    Ok(models.iter().filter_map(Value::as_str)
        .filter(|name| name.to_ascii_lowercase().ends_with(".safetensors"))
        .map(str::to_owned).collect())
}

#[derive(Deserialize)]
pub struct ImageRequest {
    model: String,
    prompt: String,
    negative: String,
    width: u32,
    height: u32,
    seed: u32,
}

#[tauri::command]
pub async fn comfy_submit(input: ImageRequest) -> Result<String, String> {
    if input.prompt.trim().is_empty() || input.prompt.len() > 12_000 || input.negative.len() > 6_000
        || ![(512, 512), (768, 512), (512, 768), (1024, 1024)].contains(&(input.width, input.height))
    {
        return Err("请填写图像描述并选择支持的画面尺寸。".into());
    }
    if !comfy_models().await?.contains(&input.model) {
        return Err("请选择本机已有的 SafeTensors 模型。".into());
    }
    let graph = json!({
        "1":{"class_type":"CheckpointLoaderSimple","inputs":{"ckpt_name":input.model}},
        "2":{"class_type":"CLIPTextEncode","inputs":{"text":input.prompt,"clip":["1",1]}},
        "3":{"class_type":"CLIPTextEncode","inputs":{"text":input.negative,"clip":["1",1]}},
        "4":{"class_type":"EmptyLatentImage","inputs":{"width":input.width,"height":input.height,"batch_size":1}},
        "5":{"class_type":"KSampler","inputs":{"model":["1",0],"positive":["2",0],"negative":["3",0],"latent_image":["4",0],
            "seed":input.seed,"steps":24,"cfg":7,"sampler_name":"euler","scheduler":"normal","denoise":1}},
        "6":{"class_type":"VAEDecode","inputs":{"samples":["5",0],"vae":["1",2]}},
        "7":{"class_type":"SaveImage","inputs":{"images":["6",0],"filename_prefix":"TiyuZhijiao"}}
    });
    let body = request_json(client()?.post(format!("{SERVER}/prompt")).json(&json!({"prompt":graph}))).await?;
    body.get("prompt_id").and_then(Value::as_str).map(str::to_owned)
        .ok_or_else(|| "ComfyUI 没有接受生图任务，请核对模型类型。".into())
}

#[tauri::command]
pub async fn comfy_image(job: String) -> Result<Option<String>, String> {
    if job.len() != 36 || !job.bytes().all(|b| b.is_ascii_hexdigit() || b == b'-') {
        return Err("无效的生图任务编号。".into());
    }
    let http = client()?;
    let body = request_json(http.get(format!("{SERVER}/history/{job}"))).await?;
    let Some(record) = body.get(&job) else { return Ok(None) };
    if record.pointer("/status/status_str").and_then(Value::as_str) == Some("error") {
        let detail = record.pointer("/status/messages").and_then(Value::as_array)
            .and_then(|messages| messages.iter().find_map(|item| item.pointer("/1/exception_message").and_then(Value::as_str)))
            .unwrap_or("请检查模型类型和显存，或查看 ComfyUI 的运行日志。");
        return Err(format!("生图失败：{detail}"));
    }
    let Some(image) = record.pointer("/outputs/7/images/0") else {
        return Err("ComfyUI 没有返回图像。".into());
    };
    let filename = image.get("filename").and_then(Value::as_str).ok_or("缺少图像文件名。")?;
    let folder = image.get("subfolder").and_then(Value::as_str).unwrap_or("");
    let mut response = http.get(format!("{SERVER}/view"))
        .query(&[("filename", filename), ("subfolder", folder), ("type", "output")])
        .send().await.and_then(reqwest::Response::error_for_status)
        .map_err(|error| format!("无法读取生成的图像：{error}"))?;
    let mut data = Vec::new();
    const MAX_BYTES: usize = 16 * 1024 * 1024;
    while let Some(chunk) = response.chunk().await.map_err(|error| error.to_string())? {
        if data.len() + chunk.len() > MAX_BYTES { return Err("生成的图像过大。".into()); }
        data.extend_from_slice(&chunk);
    }
    if !data.starts_with(b"\x89PNG\r\n\x1a\n") {
        return Err("ComfyUI 返回的图像不是有效的 PNG。".into());
    }
    Ok(Some(STANDARD.encode(data)))
}
#[tauri::command]
pub fn comfy_installed_folder() -> Option<String> {
    let path = std::path::PathBuf::from(std::env::var_os("LOCALAPPDATA")?)
        .join("TiyuZhijiao/image-setup/ComfyUI_windows_portable");
    (path.join("python_embeded/python.exe").is_file() && path.join("ComfyUI/main.py").is_file())
        .then(|| path.to_string_lossy().into_owned())
}
