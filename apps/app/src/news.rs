//! Public Telegram preview only. Remote HTML is parsed to plain text, never executed.
use crate::{AppState, local, storage::Result};
use futures_util::StreamExt;
use scraper::{Html, Selector};
use serde::{Deserialize, Serialize};
use std::{
	sync::LazyLock,
	time::{Duration, SystemTime, UNIX_EPOCH},
};
use tauri_plugin_opener::OpenerExt;
static GATE: LazyLock<tokio::sync::Mutex<()>> = LazyLock::new(|| tokio::sync::Mutex::new(()));
#[derive(Clone, Serialize, Deserialize)]
pub(crate) struct Post {
	id: u64,
	text: String,
	date: String,
	images: Vec<String>,
}
#[derive(Clone, Serialize, Deserialize)]
pub(crate) struct Feed {
	posts: Vec<Post>,
	fetched: u64,
	error: Option<String>,
}
fn parse(html: &str) -> Vec<Post> {
	let document = Html::parse_document(html);
	let sel = |s| Selector::parse(s).expect("constant selector");
	let mut posts: Vec<Post> = document
		.select(&sel(".tgme_widget_message[data-post]"))
		.filter_map(|node| {
			let id = node
				.value()
				.attr("data-post")?
				.strip_prefix("YrodNews/")?
				.parse()
				.ok()?;
			let text = node
				.select(&sel(".tgme_widget_message_text"))
				.flat_map(|n| n.text())
				.collect::<Vec<_>>()
				.join(" ");
			let date = node
				.select(&sel("time[datetime]"))
				.next()?
				.value()
				.attr("datetime")?
				.to_owned();
			let images = node
				.select(&sel(".tgme_widget_message_photo_wrap"))
				.filter_map(|n| {
					let style = n.value().attr("style")?;
					let url = style
						.split("background-image:url('")
						.nth(1)?
						.split("')")
						.next()?;
					let parsed = url::Url::parse(url).ok()?;
					(parsed.scheme() == "https"
						&& parsed.host_str().is_some_and(|h| {
							h.ends_with(".telesco.pe") || h.ends_with(".telegram-cdn.org")
						}))
					.then(|| url.to_owned())
				})
				.take(10)
				.collect();
			Some(Post {
				id,
				text,
				date,
				images,
			})
		})
		.collect();
	normalize(&mut posts);
	posts
}
fn normalize(posts: &mut Vec<Post>) {
	posts.sort_by_key(|p| std::cmp::Reverse(p.id));
	posts.dedup_by_key(|p| p.id);
}
#[tauri::command]
pub(crate) async fn news_feed(
	window: tauri::WebviewWindow,
	state: tauri::State<'_, AppState>,
	force: Option<bool>,
) -> Result<Feed> {
	local(&window)?;
	let _guard = GATE.lock().await;
	let path = state.store().await?.directory.join("telegram-news.json");
	let now = SystemTime::now()
		.duration_since(UNIX_EPOCH)
		.unwrap_or_default()
		.as_secs();
	let mut cached: Option<Feed> = tokio::fs::read(&path)
		.await
		.ok()
		.and_then(|b| serde_json::from_slice(&b).ok());
	if let Some(feed) = &mut cached {
		normalize(&mut feed.posts);
	}
	if let Some(ref feed) = cached
		&& !force.unwrap_or(false)
		&& now.saturating_sub(feed.fetched) < 300
	{
		return Ok(feed.clone());
	}
	let fetch = async {
		let client = reqwest::Client::builder()
			.timeout(Duration::from_secs(20))
			.build()
			.map_err(|e| e.to_string())?;
		let response = client
			.get("https://t.me/s/YrodNews")
			.header(reqwest::header::CACHE_CONTROL, "no-cache")
			.send()
			.await
			.map_err(|e| e.to_string())?
			.error_for_status()
			.map_err(|e| e.to_string())?;
		let mut body = Vec::new();
		let mut stream = response.bytes_stream();
		while let Some(chunk) = stream.next().await {
			let chunk = chunk.map_err(|e| e.to_string())?;
			if body.len() + chunk.len() > 2 * 1024 * 1024 {
				return Err("Лента превышает лимит".to_string());
			}
			body.extend(chunk);
		}
		let posts = parse(&String::from_utf8_lossy(&body));
		if posts.is_empty() {
			return Err("Telegram не вернул доступных публикаций".into());
		}
		Ok(Feed {
			posts,
			fetched: now,
			error: None,
		})
	}
	.await;
	match fetch {
		Ok(feed) => {
			let bytes = serde_json::to_vec(&feed).map_err(|e| e.to_string())?;
			let temp = path.with_extension("tmp");
			tokio::fs::write(&temp, bytes)
				.await
				.map_err(|e| e.to_string())?;
			tokio::fs::rename(temp, path)
				.await
				.map_err(|e| e.to_string())?;
			Ok(feed)
		}
		Err(_) => Ok(Feed {
			error: Some(
				"Telegram недоступен. Показаны сохранённые публикации, если они есть.".into(),
			),
			..cached.unwrap_or(Feed {
				posts: vec![],
				fetched: 0,
				error: None,
			})
		}),
	}
}
#[tauri::command]
pub(crate) fn news_open(
	window: tauri::WebviewWindow,
	app: tauri::AppHandle,
	id: u64,
) -> Result<()> {
	local(&window)?;
	app.opener()
		.open_url(format!("https://t.me/YrodNews/{id}"), None::<&str>)
		.map_err(|e| e.to_string())
}
#[cfg(test)]
mod tests {
	use super::*;
	#[test]
	fn extracts_only_channel_and_plain_text() {
		let html = r#"<div class="tgme_widget_message" data-post="YrodNews/12"><div class="tgme_widget_message_text"><b>Hello</b> world</div><time datetime="2026-11-29T12:00:00Z"></time></div>"#;
		let p = parse(html);
		assert_eq!(p.len(), 1);
		assert_eq!(p[0].id, 12);
		assert!(p[0].text.contains("Hello"));
		assert!(parse(&html.replace("YrodNews/", "Other/")).is_empty());
	}
	#[test]
	fn newest_posts_first_without_duplicates() {
		let item = |id| {
			format!(
				r#"<div class="tgme_widget_message" data-post="YrodNews/{id}"><time datetime="2026-11-30T12:00:00Z"></time></div>"#
			)
		};
		let posts = parse(&(item(8) + &item(10) + &item(8) + &item(9)));
		assert_eq!(
			posts.iter().map(|p| p.id).collect::<Vec<_>>(),
			vec![10, 9, 8]
		);
	}
}
