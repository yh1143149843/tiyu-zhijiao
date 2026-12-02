use quick_xml::{events::Event, Reader};
use reqwest::{Client, Url};
use serde::Serialize;
use std::time::Duration;

#[derive(Default, Serialize)]
pub struct WebSource {
    pub title: String,
    pub url: String,
    pub snippet: String,
}

fn plain_text(input: &str) -> String {
    let input = input.replace("&nbsp;", " ");
    let decoded = quick_xml::escape::unescape(&input).unwrap_or_else(|_| input.as_str().into());
    let mut out = String::new();
    let mut tag = false;
    for c in decoded.chars() {
        match c {
            '<' => tag = true,
            '>' if tag => { tag = false; out.push(' '); }
            _ if !tag => out.push(c),
            _ => {}
        }
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn rss(body: &str) -> Result<Vec<WebSource>, String> {
    let mut reader = Reader::from_str(body);
    reader.trim_text(true);
    let mut channel = Vec::<WebSource>::new();
    let mut item = None::<WebSource>;
    let mut field = Vec::<u8>::new();
    let mut date = String::new();
    loop {
        match reader.read_event() {
            Ok(Event::Start(e)) => {
                let name = e.local_name();
                if name.as_ref() == b"item" {
                    item = Some(WebSource::default());
                    date.clear();
                }
                if item.is_some() { field = name.as_ref().to_vec(); }
            }
            Ok(Event::End(e)) => {
                if e.local_name().as_ref() == b"item" {
                    if let Some(mut source) = item.take() {
                        source.url = source.url.trim().to_string();
                        let valid = Url::parse(&source.url).is_ok_and(|u| {
                            matches!(u.scheme(), "http" | "https") && u.host_str().is_some()
                                && u.username().is_empty() && u.password().is_none()
                        });
                        if valid && !source.title.is_empty() && !channel.iter().any(|x| x.url == source.url) {
                            if !date.is_empty() {
                                source.snippet = format!("{}（来源时间：{}）", source.snippet, date);
                            }
                            channel.push(source);
                            if channel.len() == 12 { break; }
                        }
                    }
                }
                field.clear();
            }
            Ok(Event::Text(e)) => {
                if let Some(source) = &mut item {
                    if let Ok(value) = e.unescape() {
                        append(source, &mut date, &field, &value);
                    }
                }
            }
            Ok(Event::CData(e)) => {
                if let Some(source) = &mut item {
                    append(source, &mut date, &field, &String::from_utf8_lossy(&e));
                }
            }
            Ok(Event::Eof) => break,
            Err(e) => return Err(format!("搜索结果解析失败：{e}")),
            _ => {}
        }
    }
    Ok(channel)
}

fn append(source: &mut WebSource, date: &mut String, field: &[u8], value: &str) {
    match field {
        b"title" => source.title.push_str(&plain_text(value).chars().take(180).collect::<String>()),
        b"link" => source.url.push_str(value),
        b"description" => source.snippet.push_str(&plain_text(value).chars().take(320).collect::<String>()),
        b"pubDate" => date.push_str(&plain_text(value).chars().take(50).collect::<String>()),
        _ => {}
    }
}

async fn fetch(client: &Client, url: Url) -> Result<Vec<WebSource>, String> {
    let response = client.get(url).send().await.map_err(|e| e.to_string())?
        .error_for_status().map_err(|e| e.to_string())?;
    let body = response.text().await.map_err(|e| e.to_string())?;
    rss(&body)
}

pub async fn search_web(question: &str) -> Result<Vec<WebSource>, String> {
    let query: String = question.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(180).collect();
    let client = Client::builder().user_agent("TiyuZhijiao/0.1")
        .connect_timeout(Duration::from_secs(6)).timeout(Duration::from_secs(12))
        .redirect(reqwest::redirect::Policy::limited(3)).build().map_err(|e| e.to_string())?;
    let recent = ["新闻", "最新", "最近", "今日", "今天", "昨天", "赛果", "比分", "时事"]
        .iter().any(|term| question.contains(term));
    let keywords = query.trim_matches(['？', '?', '。', '！', '!'])
        .trim_start_matches("请帮我").trim_start_matches("帮我").trim_start_matches("查一下")
        .trim_start_matches("最近有哪些").trim_start_matches("最新有哪些").trim();
    let keywords = if keywords.is_empty() { query.as_str() } else { keywords };
    let bing = Url::parse_with_params("https://cn.bing.com/search", [("q", keywords), ("format", "rss"), ("setlang", "zh-CN")])
        .map_err(|e| e.to_string())?;
    let school_sports = matches!(keywords, "学校体育新闻" | "校园体育新闻" | "学校体育" | "校园体育");
    let news_query = if recent {
        let topic = if school_sports { "\"学校体育\" OR \"校园体育\"" } else { keywords };
        format!("{topic} when:14d")
    } else {
        keywords.to_string()
    };
    let news = Url::parse_with_params("https://news.google.com/rss/search", [("q", news_query.as_str()), ("hl", "zh-CN"), ("gl", "CN"), ("ceid", "CN:zh-Hans")])
        .map_err(|e| e.to_string())?;
    let (first, second) = if recent { (news, bing) } else { (bing, news) };
    for url in [first, second] {
        if let Ok(mut results) = fetch(&client, url).await {
            if school_sports {
                results.retain(|source| ["学校体育", "校园体育", "体育课", "体教融合", "学生体育", "体质健康", "体育教研", "学生运动会"]
                    .iter().any(|term| source.title.contains(term) || source.snippet.contains(term)));
            }
            if !results.is_empty() { results.truncate(5); return Ok(results); }
        }
    }
    Err("本次未取到相关网页。请检查网络或换用具体的关键词重试。".into())
}
