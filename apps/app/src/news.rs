//! Channel news from the community server, with the public Telegram page as a fallback
//! because Telegram is unreachable for some players. Remote content is reduced to plain text.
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
/// Telegram marks line breaks with `<br>`; inline markup never separates words.
fn plain_text(node: scraper::ElementRef) -> String {
	let mut text = String::new();
	for item in node.descendants() {
		match item.value() {
			scraper::Node::Text(value) => text.push_str(value),
			scraper::Node::Element(element) if element.name() == "br" => text.push('\n'),
			_ => {}
		}
	}
	text.trim().to_owned()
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
				.select(&sel(".js-message_text"))
				.map(plain_text)
				.collect::<Vec<_>>()
				.join("\n");
			let date = node
				.select(&sel("time[datetime]"))
				.next()?
				.value()
				.attr("datetime")?
				.to_owned();
			let images = node
				.select(&sel(
					".tgme_widget_message_photo_wrap, .tgme_widget_message_video_thumb",
				))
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
const FEED_API: &str = "https://gorodurodov.ru/api/launcher/v1/posts?limit=20&channel=yrodnews";
/// Read-only news token. The owner accepts that it is public: anyone can extract it
/// from the launcher, and it can be revoked on the server.
const FEED_TOKEN: &str = "gu_tg_l6QYGrZcBMv6U-zlx-9AoLiHFsaGigkPKWBgB8uxiAE";
const TELEGRAM_PAGE: &str = "https://t.me/s/YrodNews";

#[derive(Deserialize)]
struct ApiFeed {
	posts: Vec<ApiPost>,
}
#[derive(Deserialize)]
struct ApiPost {
	channel: String,
	message_id: u64,
	text: Option<String>,
	published_at: String,
	#[serde(default)]
	media: Vec<ApiMedia>,
}
#[derive(Deserialize)]
struct ApiMedia {
	image_url: Option<String>,
}
/// The server pads some lines with spaces; blank lines between paragraphs stay.
fn trim_lines(text: &str) -> String {
	let lines: Vec<_> = text.lines().map(str::trim).collect();
	lines.join("\n").trim().to_owned()
}
fn parse_api(body: &[u8]) -> Result<Vec<Post>> {
	let feed: ApiFeed = serde_json::from_slice(body).map_err(|e| e.to_string())?;
	let mut posts = feed
		.posts
		.into_iter()
		.filter(|post| post.channel.eq_ignore_ascii_case("YrodNews"))
		.map(|post| Post {
			id: post.message_id,
			text: trim_lines(&post.text.unwrap_or_default()),
			date: post.published_at,
			images: post
				.media
				.into_iter()
				.filter_map(|media| media.image_url)
				.filter(|url| {
					url::Url::parse(url).is_ok_and(|url| {
						url.scheme() == "https" && url.host_str() == Some("gorodurodov.ru")
					})
				})
				.take(10)
				.collect(),
		})
		.collect();
	normalize(&mut posts);
	Ok(posts)
}
async fn download(request: reqwest::RequestBuilder) -> Result<Vec<u8>> {
	let response = request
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
	Ok(body)
}
async fn fetch_posts(client: &reqwest::Client, api: &str, telegram: &str) -> Result<Vec<Post>> {
	let from_api = download(client.get(api).bearer_auth(FEED_TOKEN))
		.await
		.and_then(|body| parse_api(&body));
	match from_api {
		Ok(posts) if !posts.is_empty() => return Ok(posts),
		Ok(_) => tracing::warn!("News server returned no posts; trying Telegram"),
		Err(error) => tracing::warn!(%error, "News server failed; trying Telegram"),
	}
	let posts = parse(&String::from_utf8_lossy(
		&download(client.get(telegram)).await?,
	));
	if posts.is_empty() {
		return Err("Нет доступных публикаций".into());
	}
	Ok(posts)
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
	let fetch: Result<Feed> = async {
		let client = reqwest::Client::builder()
			.timeout(Duration::from_secs(20))
			.build()
			.map_err(|e| e.to_string())?;
		let posts = fetch_posts(&client, FEED_API, TELEGRAM_PAGE).await?;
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
				"Новости сейчас недоступны. Показаны сохранённые публикации, если они есть.".into(),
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
		let html = r#"<div class="tgme_widget_message" data-post="YrodNews/12"><div class="tgme_widget_message_text js-message_text"><b>Hello</b> world</div><time datetime="2026-11-29T12:00:00Z"></time></div>"#;
		let p = parse(html);
		assert_eq!(p.len(), 1);
		assert_eq!(p[0].id, 12);
		assert_eq!(p[0].text, "Hello world");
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
	#[test]
	fn keeps_line_breaks_video_preview_and_ignores_quoted_reply() {
		let html = r#"<div class="tgme_widget_message" data-post="YrodNews/7"><div class="tgme_widget_message_text js-message_reply_text">Quoted</div><i class="tgme_widget_message_video_thumb" style="background-image:url('https://cdn4.telesco.pe/file/a')"></i><div class="tgme_widget_message_text js-message_text"><b>One</b>, two!<br/><br/>Three</div><time datetime="2026-12-26T16:25:48+00:00"></time></div>"#;
		let posts = parse(html);
		assert_eq!(posts[0].text, "One, two!\n\nThree");
		assert_eq!(posts[0].images, ["https://cdn4.telesco.pe/file/a"]);
	}
	const API: &str = r#"{"posts":[
		{"channel":"other","message_id":99,"text":"Foreign","published_at":"2026-12-27T00:00:00Z","media":[]},
		{"channel":"yrodnews","message_id":4,"text":null,"published_at":"2026-12-17T16:28:59.000000Z","media":[{"type":"video","image_url":"https://attacker.example/a"}]},
		{"channel":"yrodnews","message_id":5,"text":" One \n\n Two","published_at":"2026-12-26T16:25:48.000000Z","media":[{"type":"photo","image_url":"https://gorodurodov.ru/feed/images/a"}]}
	],"next_before":null}"#;
	#[test]
	fn api_feed_keeps_only_the_channel_and_server_images() {
		let posts = parse_api(API.as_bytes()).unwrap();
		assert_eq!(posts.iter().map(|p| p.id).collect::<Vec<_>>(), [5, 4]);
		assert_eq!(posts[0].text, "One\n\nTwo");
		assert_eq!(posts[0].images, ["https://gorodurodov.ru/feed/images/a"]);
		assert!(posts[1].images.is_empty());
	}
	fn serve(status: u16, body: &'static str, needs_token: bool) -> String {
		let server = tiny_http::Server::http("127.0.0.1:0").unwrap();
		let url = format!("http://{}", server.server_addr().to_ip().unwrap());
		std::thread::spawn(move || {
			for request in server.incoming_requests() {
				let token = request
					.headers()
					.iter()
					.find(|header| header.field.equiv("Authorization"))
					.map(|header| header.value.to_string());
				assert_eq!(
					token,
					needs_token.then(|| format!("Bearer {FEED_TOKEN}")),
					"only the news server may receive the token"
				);
				let _ = request
					.respond(tiny_http::Response::from_string(body).with_status_code(status));
			}
		});
		url
	}
	#[tokio::test]
	async fn server_feed_works_without_telegram_and_telegram_backs_up_the_server() {
		let client = reqwest::Client::builder().no_proxy().build().unwrap();
		let dead = "http://127.0.0.1:1";
		let page = r#"<div class="tgme_widget_message" data-post="YrodNews/3"><time datetime="2026-12-26T12:00:00Z"></time></div>"#;
		let posts = fetch_posts(&client, &serve(200, API, true), dead)
			.await
			.unwrap();
		assert_eq!(posts[0].id, 5);
		let denied = serve(401, r#"{"code":"UNAUTHORIZED"}"#, true);
		let posts = fetch_posts(&client, &denied, &serve(200, page, false))
			.await
			.unwrap();
		assert_eq!(posts[0].id, 3);
		assert!(fetch_posts(&client, &denied, dead).await.is_err());
	}
}
