use regex::Regex;
use std::sync::OnceLock;

pub fn redact(input: &str) -> String {
	static SECRET: OnceLock<Regex> = OnceLock::new();
	static EMAIL: OnceLock<Regex> = OnceLock::new();
	static QUERY: OnceLock<Regex> = OnceLock::new();
	static COOKIE: OnceLock<Regex> = OnceLock::new();
	static USERNAME: OnceLock<Regex> = OnceLock::new();
	let secret = SECRET.get_or_init(|| {
		Regex::new(r#"(?i)\b(access[_-]?token|refresh[_-]?token|id[_-]?token|authorization|password|passwd|secret|api[_-]?key|session[_-]?id|client[_-]?secret)\b\s*["']?\s*[:=]\s*["']?(?:Bearer\s+)?[^\s"',;}&]+"#).expect("diagnostic secret pattern")
	});
	let email = EMAIL.get_or_init(|| {
		Regex::new(r"(?i)\b[A-Z0-9._%+-]+@[A-Z0-9.-]+\.[A-Z]{2,}\b")
			.expect("diagnostic email pattern")
	});
	let query = QUERY.get_or_init(|| {
		Regex::new(
			r"(?i)([?&](?:code|token|key|auth|session|password|sig|signature|state)=)[^&\s]+",
		)
		.expect("diagnostic query pattern")
	});
	let cookie = COOKIE.get_or_init(|| {
		Regex::new(r"(?i)\b(?:cookie|set-cookie)\s*:\s*[^\r\n]+")
			.expect("diagnostic cookie pattern")
	});
	let username = USERNAME.get_or_init(|| {
		Regex::new(r"(?i)\b(?:setting user|user[_-]?name)\s*[:=]\s*[^\s,;}&]+")
			.expect("diagnostic username pattern")
	});
	let mut text = input.chars().take(8192).collect::<String>();
	text = secret.replace_all(&text, "$1=[REDACTED]").into_owned();
	text = query.replace_all(&text, "$1[REDACTED]").into_owned();
	text = cookie.replace_all(&text, "cookie: [REDACTED]").into_owned();
	text = username
		.replace_all(&text, "username=[REDACTED]")
		.into_owned();
	text = email.replace_all(&text, "[EMAIL]").into_owned();
	for variable in ["USERPROFILE", "HOME"] {
		if let Some(home) = std::env::var_os(variable).filter(|value| !value.is_empty()) {
			let path = home.to_string_lossy();
			text = text.replace(path.as_ref(), "[HOME]");
			text = text.replace(&path.replace('\\', "/"), "[HOME]");
		}
	}
	text
}

#[cfg(test)]
mod tests {
	#[test]
	fn diagnostic_text_removes_secrets_email_and_home() {
		let text = super::redact(
			"Authorization: Bearer abc.xyz\ncookie: session=123\nemail foo@example.com https://x/?code=abcdef&ok=1 access_token=wow Setting user: privateNick",
		);
		for secret in [
			"abc.xyz",
			"123",
			"foo@example.com",
			"abcdef",
			"wow",
			"privateNick",
		] {
			assert!(!text.contains(secret), "unredacted {secret}");
		}
		assert!(text.contains("[EMAIL]"));
	}
}
