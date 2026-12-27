use std::{path::PathBuf,fs,process::Command,time::Duration};
use sha2::{Digest,Sha256};

#[tauri::command]
pub fn window_action(window: tauri::Window, action: String) -> Result<bool,String> {
    let result = match action.as_str() {
        "drag" => window.start_dragging(),
        "minimize" => window.minimize(),
        "toggle" => if window.is_maximized().map_err(|e|e.to_string())? {window.unmaximize()} else {window.maximize()},
        "close" => window.close(),
        "state" => return window.is_maximized().map_err(|e|e.to_string()),
        _ => return Err("不支持的窗口操作".into())
    };
    result.map_err(|e|e.to_string())?;
    Ok(window.is_maximized().unwrap_or(false))
}
pub fn avatar_path()->Result<PathBuf,String>{
    Ok(PathBuf::from(std::env::var_os("LOCALAPPDATA").ok_or("无法读取应用目录")?).join("TiyuZhijiao/avatar"))
}
#[tauri::command]
pub fn avatar_model()->Result<tauri::ipc::Response,String>{
    fs::read(avatar_path()?.join("mpfb.glb")).map(tauri::ipc::Response::new).map_err(|e|e.to_string())
}
#[tauri::command]
pub fn extension_ready(kind:String)->bool{
    match kind.as_str(){
        "avatar"=>avatar_path().is_ok_and(|p|p.join("mpfb.glb").is_file() && p.join("rhubarb/rhubarb.exe").is_file()),
        "image"=>super::image_gen::sd_available(),
        _=>false
    }
}
#[tauri::command]
pub async fn install_extension(kind:String)->Result<(),String>{
    let hash=match kind.as_str(){
        "avatar"=>"2716df670411b1e324ec204f22eedd52f326032432f59db6bb4144528e6fe1ee",
        "image"=>"39b3cc5abd4abea832734f6f6ab5cff7a97a6b3c35bbb1bca902095e2d6d7b35",
        _=>return Err("未知扩展".into())
    };
    let url=format!("https://github.com/yh1143149843/tiyu-zhijiao/releases/download/v0.6.4/TiyuZhijiao-{kind}-1.exe");
    let mut response=reqwest::Client::builder().https_only(true).timeout(Duration::from_secs(600)).build()
        .map_err(|e|e.to_string())?.get(url).send().await.and_then(reqwest::Response::error_for_status).map_err(|e|e.to_string())?;
    let mut data=Vec::new();
    while let Some(chunk)=response.chunk().await.map_err(|e|e.to_string())?{
        if data.len()+chunk.len()>200*1024*1024{return Err("扩展过大".into())}
        data.extend_from_slice(&chunk);
    }
    if format!("{:x}",Sha256::digest(&data))!=hash{return Err("扩展校验失败".into())}
    tauri::async_runtime::spawn_blocking(move||{
        let mut nonce=[0;8];
        getrandom::fill(&mut nonce).map_err(|e|e.to_string())?;
        let dir=std::env::temp_dir().join(format!("ty-extension-{:016x}",u64::from_le_bytes(nonce)));
        fs::create_dir(&dir).map_err(|e|e.to_string())?;
        let path=dir.join("install.exe");
        fs::write(&path,data).map_err(|e|e.to_string())?;
        let result=Command::new(&path).status();
        let _=fs::remove_file(path);
        let _=fs::remove_dir(dir);
        if result.map_err(|e|e.to_string())?.success() && extension_ready(kind){Ok(())}else{Err("安装未完成，请重试".to_string())}
    }).await.map_err(|e|e.to_string())?
}
