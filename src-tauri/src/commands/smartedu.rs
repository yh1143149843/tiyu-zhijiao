use tauri::{Manager, WebviewUrl, WebviewWindowBuilder};

pub const WINDOW: &str = "smartedu-sport";
const SPORT: &str = "https://basic.smartedu.cn/sport?channelId=e49f0fe8-43e2-4830-8751-3363bb090fad&breadcrumb=%E4%BD%93%E8%82%B2%E4%B8%8E%E5%81%A5%E5%BA%B7%E8%AF%BE%E7%A8%8B&libraryId=3cdefab6-f36b-4bf7-ae44-033577ba93af&resourceChannel=library";

#[tauri::command]
pub async fn open_smartedu_sport(app: tauri::AppHandle, external: bool) -> Result<(), String> {
    if external {
        return super::ai::open_ai_source(SPORT.into());
    }
    if let Some(window) = app.get_webview_window(WINDOW) {
        window.unminimize().map_err(|error| error.to_string())?;
        return window.set_focus().map_err(|error| error.to_string());
    }
    let url = SPORT.parse().map_err(|_| "体育专区地址无效。")?;
    WebviewWindowBuilder::new(&app, WINDOW, WebviewUrl::External(url))
        .title("国家中小学智慧教育平台 · 体育")
        .inner_size(1280.0, 850.0)
        .min_inner_size(780.0, 550.0)
        .center()
        .on_navigation(|url| {
            url.scheme() == "https" && url.host_str().is_some_and(|host| {
                host == "smartedu.cn" || host.ends_with(".smartedu.cn")
            })
        })
        .build()
        .map_err(|error| format!("无法打开体育专区，请尝试在系统浏览器打开。{error}"))?;
    Ok(())
}
