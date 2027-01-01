//! Publishing of a cleaned game log on mclo.gs, only when the player asks for it.
use crate::{Engine, Error, Result};

const ENDPOINT: &str = "https://api.mclo.gs/1/log";
/// The service cuts longer logs itself; the end of the log explains a crash best.
const MAX_LINES: usize = 25_000;

#[derive(serde::Deserialize)]
struct Response {
	success: bool,
	url: Option<String>,
}

/// The nickname appears in many lines of the log, not only where the game sets it.
fn hide_players(text: &str, names: &[String]) -> String {
	names
		.iter()
		.filter(|name| name.len() >= 3)
		.fold(text.to_owned(), |text, name| text.replace(name, "[PLAYER]"))
}

impl Engine {
	/// Returns the public address of the log.
	pub async fn share_game_log(&self, instance_id: &str, names: &[String]) -> Result<String> {
		let log = self.clean_game_log(instance_id).await?;
		if log.trim().is_empty() {
			return Err(Error::Invalid("журнал этой сборки пуст".into()));
		}
		let lines: Vec<_> = log.lines().collect();
		let content = hide_players(
			&lines[lines.len().saturating_sub(MAX_LINES)..].join("\n"),
			names,
		);
		let response: Response = reqwest::Client::builder()
			.redirect(reqwest::redirect::Policy::none())
			.timeout(std::time::Duration::from_secs(30))
			.build()?
			.post(ENDPOINT)
			.json(&serde_json::json!({ "content": content }))
			.send()
			.await?
			.error_for_status()?
			.json()
			.await?;
		response
			.url
			.filter(|url| {
				response.success
					&& url.strip_prefix("https://mclo.gs/").is_some_and(|id| {
						!id.is_empty() && id.bytes().all(|byte| byte.is_ascii_alphanumeric())
					})
			})
			.ok_or_else(|| Error::Invalid("сервис mclo.gs не принял журнал".into()))
	}
}

#[cfg(test)]
mod tests {
	#[test]
	fn nicknames_are_hidden_everywhere() {
		assert_eq!(
			super::hide_players("Steve joined, <Steve> hi", &["Steve".into(), String::new()]),
			"[PLAYER] joined, <[PLAYER]> hi"
		);
	}
}
