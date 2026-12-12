use std::{path::PathBuf, process::Command, time::Duration};

#[tauri::command]
pub fn sharex_capture(mode: &str, workflow: Option<String>) -> Result<(), String> {
    let action = match mode {
        "region" => "-RectangleRegion",
        "scroll" => "-ScrollingCapture",
        "screen" => "-PrintScreen",
        "window" => "-ActiveWindow",
        "last" => "-LastRegion",
        "folder" => "-OpenScreenshotsFolder",
        "history" => "-OpenHistory",
        "images" => "-OpenImageHistory",
        "editor" => "-ImageEditor",
        "picker" => "-ScreenColorPicker",
        "ruler" => "-Ruler",
        "upload" => "-FileUpload",
        "workflow" => "-workflow",
        "settings" => "-OpenMainWindow",
        _ => return Err("不支持的截图方式。".into()),
    };
    let paths = ["ProgramFiles", "ProgramFiles(x86)", "LOCALAPPDATA"]
        .into_iter().filter_map(std::env::var_os).flat_map(|root| {
            let root = PathBuf::from(root);
            [root.join("ShareX/ShareX.exe"), root.join("Programs/ShareX/ShareX.exe")]
        });
    let binary = paths.into_iter().find(|path| path.is_file()).unwrap_or_else(|| "ShareX.exe".into());
    let mut command = Command::new(binary);
    command.arg(action);
    if mode == "workflow" {
        let name = workflow.as_deref().map(str::trim)
            .filter(|name| !name.is_empty() && !name.starts_with('-') && name.len() <= 300)
            .ok_or("请输入 ShareX 工作流的完整名称。")?;
        command.arg(name);
    }
    command.spawn()
        .map(|_| ()).map_err(|error| format!("无法启动 ShareX，请确认已安装。{error}"))
}

#[tauri::command]
pub async fn search_gutenberg(query: String) -> Result<serde_json::Value, String> {
    use quick_xml::{events::Event, Reader};
    use serde_json::json;
    const SITE: &str = "https://www.gutenberg.org";
    let response = reqwest::Client::builder().user_agent("TiyuZhijiao/0.6 (Gutenberg catalog)").timeout(Duration::from_secs(15)).build()
        .map_err(|error| error.to_string())?.get(format!("{SITE}/ebooks/search.opds/"))
        .query(&[("query", query.trim())]).send().await
        .and_then(reqwest::Response::error_for_status)
        .map_err(|error| format!("无法查询图书目录：{error}"))?;
    let body = response.text().await.map_err(|error| error.to_string())?;
    let mut reader = Reader::from_str(&body);
    let mut results = Vec::new();
    let mut catalog = false;
    loop {
        match reader.read_event().map_err(|error| error.to_string())? {
            Event::Start(feed) if feed.name().as_ref() == b"feed" => catalog = true,
            Event::Start(entry) if entry.name().as_ref() == b"entry" => {
                let (mut id, mut title, mut author) = (None, String::new(), String::new());
                loop {
                    match reader.read_event().map_err(|error| error.to_string())? {
                        Event::Start(field) => match field.name().as_ref() {
                            b"id" => {
                                let value = reader.read_text(field.name()).map_err(|error| error.to_string())?;
                                id = value.rsplit('/').next().and_then(|value| value.strip_suffix(".opds"))
                                    .and_then(|value| value.parse::<u32>().ok());
                            }
                            b"title" => title = reader.read_text(field.name()).map_err(|error| error.to_string())?.into_owned(),
                            b"content" => author = reader.read_text(field.name()).map_err(|error| error.to_string())?.into_owned(),
                            _ => {}
                        },
                        Event::End(node) if node.name().as_ref() == b"entry" => break,
                        Event::Eof => return Err("图书目录返回了不完整的内容。".into()),
                        _ => {}
                    }
                }
                if let Some(id) = id {
                    results.push(json!({"id":id, "title":title, "authors":[{"name":author}], "formats":{
                        "text/html":format!("{SITE}/ebooks/{id}.html.images"),
                        "application/epub+zip":format!("{SITE}/ebooks/{id}.epub3.images")
                    }}));
                }
            }
            Event::Eof if catalog => return Ok(json!({"results":results})),
            Event::Eof => return Err("图书网站没有返回有效目录。".into()),
            _ => {}
        }
    }
}

#[tauri::command]
pub async fn search_library(query: String) -> Result<Vec<serde_json::Value>, String> {
    let query = if query.trim().chars().count()<3 {
        format!("title:{} OR author:{}",query.trim(),query.trim())
    } else {query};
    let response = reqwest::Client::builder().timeout(Duration::from_secs(12))
        .user_agent("TiyuZhijiao/0.6.2 (github.com/yh1143149843/tiyu-zhijiao)")
        .build().map_err(|e|e.to_string())?
        .get("https://openlibrary.org/search.json")
        .query(&[("q",query.trim()),("fields","key,title,author_name,first_publish_year"),("limit","24")])
        .send().await.and_then(reqwest::Response::error_for_status).map_err(|e|e.to_string())?
        .json::<serde_json::Value>().await.map_err(|e|e.to_string())?;
    response["docs"].as_array().cloned().ok_or("开放图书馆未返回书目".into())
}

#[tauri::command]
pub async fn install_teacher_tool(tool: String) -> Result<(),String> {
    let id = match tool.as_str() {
        "media" => "Gyan.FFmpeg",
        "capture" => "ShareX.ShareX",
        _ => return Err("未知工具".into()),
    };
    tauri::async_runtime::spawn_blocking(move || {
        let status = Command::new("winget.exe").args(["install","--id",id,"--exact","--source","winget","--interactive"])
            .status().map_err(|_| "请在 Microsoft Store 更新应用安装程序后重试")?;
        if status.success() { Ok(()) } else { Err("安装未完成，请检查网络或已安装的版本".to_string()) }
    }).await.map_err(|e|e.to_string())?
}

#[cfg(windows)]
pub(crate) mod dock {
    use std::sync::Mutex;
    #[repr(C)]
    #[derive(Default,Clone,Copy)]
    struct Rect { left:i32, top:i32, right:i32, bottom:i32 }
    static ORIGINAL: Mutex<Option<(isize,i32,Rect)>> = Mutex::new(None);
    #[link(name="user32")]
    extern "system" {
        fn EnumWindows(cb:unsafe extern "system" fn(isize,isize)->i32,data:isize)->i32;
        fn GetWindowTextW(hwnd:isize,text:*mut u16,len:i32)->i32;
        fn GetWindowThreadProcessId(hwnd:isize,pid:*mut u32)->u32;
        fn IsWindowVisible(hwnd:isize)->i32;
        fn GetWindowLongW(hwnd:isize,index:i32)->i32;
        fn SetWindowLongW(hwnd:isize,index:i32,value:i32)->i32;
        fn SetParent(hwnd:isize,parent:isize)->isize;
        fn GetParent(hwnd:isize)->isize;
        fn GetWindowRect(hwnd:isize,rect:*mut Rect)->i32;
        fn MoveWindow(hwnd:isize,x:i32,y:i32,w:i32,h:i32,repaint:i32)->i32;
    }
    unsafe extern "system" fn find(hwnd:isize,data:isize)->i32 {
        let mut title=[0u16;128];
        let n=GetWindowTextW(hwnd,title.as_mut_ptr(),128);
        let mut pid=0;
        GetWindowThreadProcessId(hwnd,&mut pid);
        if pid==*(data as *const u32) && IsWindowVisible(hwnd)!=0 && String::from_utf16_lossy(&title[..n as usize]).starts_with("ShareX ") {
            *((data as *mut u32).add(2) as *mut isize)=hwnd;
            return 0;
        }
        1
    }
    pub fn position(parent:isize,bounds:Option<[i32;4]>)->Result<(),String>{
        let mut saved=ORIGINAL.lock().map_err(|_|"窗口状态不可用")?;
        unsafe {
            let Some([x,y,w,h])=bounds else {
                if let Some((hwnd,style,r))=saved.take(){
                    if GetParent(hwnd)==parent {
                        SetParent(hwnd,0);
                        SetWindowLongW(hwnd,-16,style);
                        MoveWindow(hwnd,r.left,r.top,r.right-r.left,r.bottom-r.top,1);
                    }
                }
                return Ok(());
            };
            if saved.is_none(){
                use std::os::windows::process::CommandExt;
                let output=std::process::Command::new("powershell.exe").creation_flags(0x08000000)
                    .args(["-NoProfile","-Command","(Get-Process ShareX | Where-Object MainWindowHandle | Select-Object -First 1).Id"])
                    .output().map_err(|e|e.to_string())?;
                let pid=String::from_utf8_lossy(&output.stdout).trim().parse::<u32>().map_err(|_|"请先打开 ShareX 控制台")?;
                let mut data=[pid as u64,0];
                EnumWindows(find,data.as_mut_ptr() as isize);
                let hwnd=data[1] as isize;
                if hwnd==0 {return Err("未找到 ShareX 主窗口".into());}
                let mut rect=Rect::default();
                GetWindowRect(hwnd,&mut rect);
                let style=GetWindowLongW(hwnd,-16);
                SetWindowLongW(hwnd,-16,(style & !(0x80cf0000u32 as i32)) | 0x40000000);
                SetParent(hwnd,parent);
                if GetParent(hwnd)!=parent {SetWindowLongW(hwnd,-16,style);return Err("无法嵌入，请检查两款应用的权限级别".into());}
                *saved=Some((hwnd,style,rect));
            }
            let hwnd=saved.as_ref().unwrap().0;
            if GetParent(hwnd)!=parent || MoveWindow(hwnd,x,y,w,h,1)==0 {*saved=None;return Err("控制台已关闭".into());}
            Ok(())
        }
    }
}
#[tauri::command]
pub async fn dock_sharex(window:tauri::WebviewWindow,bounds:Option<[i32;4]>)->Result<(),String>{
    #[cfg(windows)]
    {dock::position(window.hwnd().map_err(|e|e.to_string())?.0 as isize,bounds)}
    #[cfg(not(windows))]
    {Err("仅支持 Windows".into())}
}
