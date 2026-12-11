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
