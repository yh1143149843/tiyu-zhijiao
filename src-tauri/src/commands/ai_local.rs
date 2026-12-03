use std::net::TcpListener;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::Mutex;
use std::time::{Duration, Instant};

pub const MODEL: &str = "qwen2.5-1.5b";

struct Server {
    child: Child,
    port: u16,
    key: String,
}

pub struct Endpoint {
    pub url: String,
    pub key: String,
}

static SERVER: Mutex<Option<Server>> = Mutex::new(None);

fn start_server() -> Result<(u16, String), String> {
    let mut server = SERVER.lock().map_err(|e| e.to_string())?;
    if let Some(running) = server.as_mut() {
        if running.child.try_wait().map_err(|e| e.to_string())?.is_none() {
            return Ok((running.port, running.key.clone()));
        }
    }
    let bundled = std::env::current_exe().ok().and_then(|exe| exe.parent().map(|dir| dir.join("ai")));
    let root = bundled.filter(|dir| dir.join("runtime/llama-server.exe").is_file()
        && dir.join(format!("{MODEL}.gguf")).is_file())
        .or_else(|| std::env::var_os("LOCALAPPDATA")
        .map(|path| PathBuf::from(path).join("TiyuZhijiao").join("ai")))
        .ok_or("找不到 Windows 本机应用数据目录。")?;
    let runtime = root.join("runtime");
    let exe = runtime.join("llama-server.exe");
    let model = root.join(format!("{MODEL}.gguf"));
    if !exe.is_file() || !model.is_file() {
        return Err("本机模型文件缺失。请安装 GitHub 发布页的 Windows 含 AI 安装包。".into());
    }
    let listener = TcpListener::bind(("127.0.0.1", 0)).map_err(|e| e.to_string())?;
    let port = listener.local_addr().map_err(|e| e.to_string())?.port();
    let mut random = [0u8; 24];
    getrandom::fill(&mut random).map_err(|e| e.to_string())?;
    let key = random.iter().map(|byte| format!("{byte:02x}")).collect::<String>();
    let mut command = Command::new(exe);
    command.current_dir(runtime)
        .arg("--model").arg(model)
        .args(["--alias", MODEL, "--host", "127.0.0.1", "--port"]).arg(port.to_string())
        .arg("--api-key").arg(&key)
        .args(["--ctx-size", "8192", "--parallel", "1", "--n-gpu-layers", "0", "--no-webui"])
        .stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x08000000);
    }
    drop(listener);
    let child = command.spawn().map_err(|e| format!("无法启动本机模型：{e}"))?;
    *server = Some(Server { child, port, key: key.clone() });
    Ok((port, key))
}

pub async fn endpoint() -> Result<Endpoint, String> {
    let (port, key) = start_server()?;
    let base = format!("http://127.0.0.1:{port}");
    let client = reqwest::Client::builder().no_proxy().timeout(Duration::from_secs(2))
        .redirect(reqwest::redirect::Policy::none()).build().map_err(|e| e.to_string())?;
    let health = format!("{base}/health");
    let started = Instant::now();
    while started.elapsed() < Duration::from_secs(55) {
        if let Ok(response) = client.get(&health).bearer_auth(&key).send().await {
            if response.status().is_success() {
                let list: serde_json::Value = client.get(format!("{base}/v1/models")).bearer_auth(&key).send().await
                    .map_err(|e| e.to_string())?.json().await.map_err(|e| e.to_string())?;
                if list["data"][0]["id"].as_str() != Some(MODEL) {
                    return Err("本机模型端口返回了另一个模型。".into());
                }
                return Ok(Endpoint { url: format!("{base}/v1/chat/completions"), key });
            }
        }
        let running = {
            let mut server = SERVER.lock().map_err(|e| e.to_string())?;
            match server.as_mut() {
                Some(current) if current.port == port => current.child.try_wait().ok() == Some(None),
                _ => false,
            }
        };
        if !running {
            return Err("本机模型进程提前退出，请检查模型文件与运行环境。".into());
        }
        tauri::async_runtime::spawn_blocking(|| std::thread::sleep(Duration::from_millis(350)))
            .await.map_err(|e| e.to_string())?;
    }
    Err("本机模型仍在加载，请稍后重试。".into())
}

pub fn shutdown() {
    if let Ok(mut server) = SERVER.lock() {
        if let Some(mut running) = server.take() {
            let _ = running.child.kill();
            let _ = running.child.wait();
        }
    }
}
