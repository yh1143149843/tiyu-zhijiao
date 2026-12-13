use semver::Version;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::{fs, process::Command, sync::Mutex, time::Duration};

const RELEASES: &str = "https://api.github.com/repos/yh1143149843/tiyu-zhijiao/releases";
static UPDATING: Mutex<bool> = Mutex::new(false);

#[derive(Deserialize)]
struct Release {
    tag_name: String,
    assets: Vec<Asset>,
    draft: bool,
    prerelease: bool,
}
#[derive(Deserialize)]
struct Asset {
    name: String,
    id: u64,
    size: u64,
    digest: Option<String>,
}

#[tauri::command]
pub async fn update_windows(app: tauri::AppHandle) -> Result<String,String> {
    {
        let mut busy=UPDATING.lock().map_err(|_|"更新状态异常")?;
        if *busy {return Err("正在更新".into())}
        *busy=true;
    }
    let result=check(app).await;
    *UPDATING.lock().map_err(|_|"更新状态异常")?=false;
    result
}

async fn check(app: tauri::AppHandle) -> Result<String,String> {
    let client=reqwest::Client::builder().user_agent("TiyuZhijiao-Updater")
        .https_only(true).connect_timeout(Duration::from_secs(12)).timeout(Duration::from_secs(300))
        .build().map_err(|e|e.to_string())?;
    let release=client.get(format!("{RELEASES}/latest")).timeout(Duration::from_secs(20)).send().await
        .and_then(reqwest::Response::error_for_status).map_err(|e|format!("检查更新失败，请检查 GitHub 连接：{e}"))?
        .json::<Release>().await.map_err(|_|"无法识别发布信息")?;
    let latest=Version::parse(release.tag_name.trim_start_matches('v')).map_err(|_|"版本号无效")?;
    let current=&app.package_info().version;
    if release.draft || release.prerelease || !latest.pre.is_empty() || &latest<=current {
        return Ok(format!("当前版本 v{current}，暂无更新"));
    }
    let expected=format!("TiyuZhijiao-{latest}-windows-x64-setup.exe");
    let asset=release.assets.iter().find(|item|item.name==expected).ok_or("新版尚未提供 Windows x64 安装包")?;
    let hash=asset.digest.as_deref().and_then(|s|s.strip_prefix("sha256:")).ok_or("安装包缺少 GitHub 校验值")?;
    if asset.size==0 || asset.size>512*1024*1024{return Err("安装包大小异常".into())}
    let mut response=client.get(format!("{RELEASES}/assets/{}",asset.id)).header("Accept","application/octet-stream")
        .send().await.and_then(reqwest::Response::error_for_status).map_err(|_|"安装包下载失败，请稍后重试")?;
    let mut data=Vec::new();
    while let Some(chunk)=response.chunk().await.map_err(|_|"下载中断，请重试")? {
        if data.len()+chunk.len()>asset.size as usize{return Err("安装包超出预期大小".into())}
        data.extend_from_slice(&chunk);
    }
    if data.len()!=asset.size as usize || !data.starts_with(b"MZ") || format!("{:x}",Sha256::digest(&data))!=hash {
        return Err("安装包校验失败，已停止更新".into());
    }
    let exe=std::env::current_exe().map_err(|e|e.to_string())?;
    let folder=exe.parent().ok_or("找不到安装目录")?;
    if exe.file_name().and_then(|v|v.to_str())!=Some("tiyu-zhijiao.exe"){return Err("请使用正式版程序更新".into())}
    let mut nonce=[0;8];
    getrandom::fill(&mut nonce).map_err(|e|e.to_string())?;
    let dir=std::env::temp_dir().join(format!("ty-update-{:016x}",u64::from_le_bytes(nonce)));
    fs::create_dir(&dir).map_err(|e|e.to_string())?;
    let installer=dir.join("setup.exe");
    fs::write(&installer,data).map_err(|e|e.to_string())?;
    let mut job=Command::new(installer);
    job.arg("/S").arg(format!("/UPDATEPID={}",std::process::id()));
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        // NSIS requires /D as the last, unquoted argument even for paths with spaces.
        job.raw_arg(format!("/D={}",folder.display()));
    }
    job.spawn().map_err(|e|format!("无法启动更新程序：{e}"))?;
    app.exit(0);
    Ok("安装中".into())
}
