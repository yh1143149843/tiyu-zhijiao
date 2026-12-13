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
        "RectangleRegion" => "-RectangleRegion",
        "ScrollingCapture" => "-ScrollingCapture",
        "PrintScreen" => "-PrintScreen",
        "ActiveWindow" => "-ActiveWindow",
        "ActiveMonitor" => "-ActiveMonitor",
        "CustomWindow" => "-CustomWindow",
        "RectangleTransparent" => "-RectangleTransparent",
        "CustomRegion" => "-CustomRegion",
        "LastRegion" => "-LastRegion",
        "AutoCapture" => "-AutoCapture",
        "StopAutoCapture" => "-StopAutoCapture",
        "ScreenRecorder" => "-ScreenRecorder",
        "ScreenRecorderGIF" => "-ScreenRecorderGIF",
        "ScreenRecorderActiveWindow" => "-ScreenRecorderActiveWindow",
        "ScreenRecorderGIFActiveWindow" => "-ScreenRecorderGIFActiveWindow",
        "ScreenRecorderCustomRegion" => "-ScreenRecorderCustomRegion",
        "ScreenRecorderGIFCustomRegion" => "-ScreenRecorderGIFCustomRegion",
        "PauseScreenRecording" => "-PauseScreenRecording",
        "StopScreenRecording" => "-StopScreenRecording",
        "ImageEditor" => "-ImageEditor",
        "PhotoEditor" => "-PhotoEditor",
        "PixelEditor" => "-PixelEditor",
        "ImageBeautifier" => "-ImageBeautifier",
        "ImageEffects" => "-ImageEffects",
        "ImageViewer" => "-ImageViewer",
        "BackgroundRemover" => "-BackgroundRemover",
        "ImageComparer" => "-ImageComparer",
        "IconConverter" => "-IconConverter",
        "ImageCombiner" => "-ImageCombiner",
        "ImageSplitter" => "-ImageSplitter",
        "ImageResizer" => "-ImageResizer",
        "ImageConverter" => "-ImageConverter",
        "ImageWatermark" => "-ImageWatermark",
        "ImageThumbnailer" => "-ImageThumbnailer",
        "VideoConverter" => "-VideoConverter",
        "VideoTrimmer" => "-VideoTrimmer",
        "VideoThumbnailer" => "-VideoThumbnailer",
        "AnimatedGifTrimmer" => "-AnimatedGifTrimmer",
        "OCR" => "-OCR",
        "QRCode" => "-QRCode",
        "QRCodeDecodeFromScreen" => "-QRCodeDecodeFromScreen",
        "QRCodeScanRegion" => "-QRCodeScanRegion",
        "ColorPicker" => "-ColorPicker",
        "ScreenColorPicker" => "-ScreenColorPicker",
        "Ruler" => "-Ruler",
        "ClassicRuler" => "-ClassicRuler",
        "MouseHighlighter" => "-MouseHighlighter",
        "PinToScreenFromScreen" => "-PinToScreenFromScreen",
        "PinToScreenFromClipboard" => "-PinToScreenFromClipboard",
        "PinToScreenFromFile" => "-PinToScreenFromFile",
        "PinToScreenCloseAll" => "-PinToScreenCloseAll",
        "ClipboardViewer" => "-ClipboardViewer",
        "HashCheck" => "-HashCheck",
        "Metadata" => "-Metadata",
        "IndexFolder" => "-IndexFolder",
        "MonitorTest" => "-MonitorTest",
        "InspectWindow" => "-InspectWindow",
        "NetworkMonitor" => "-NetworkMonitor",
        "BorderlessWindow" => "-BorderlessWindow",
        "ActiveWindowTopMost" => "-ActiveWindowTopMost",
        "FileUpload" => "-FileUpload",
        "FolderUpload" => "-FolderUpload",
        "ClipboardUploadWithContentViewer" => "-ClipboardUploadWithContentViewer",
        "UploadText" => "-UploadText",
        "UploadURL" => "-UploadURL",
        "DragDropUpload" => "-DragDropUpload",
        "ShortenURL" => "-ShortenURL",
        "StopUploads" => "-StopUploads",
        "OpenScreenshotsFolder" => "-OpenScreenshotsFolder",
        "OpenHistory" => "-OpenHistory",
        "OpenImageHistory" => "-OpenImageHistory",
        "ToggleActionsToolbar" => "-ToggleActionsToolbar",
        "ToggleTrayMenu" => "-ToggleTrayMenu",
        "OpenMainWindow" => "-OpenMainWindow",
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
