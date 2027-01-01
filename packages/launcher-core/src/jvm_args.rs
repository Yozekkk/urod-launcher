//! Extra Java arguments that a player types for one instance.
use crate::{Error, Result};

const MAX_LENGTH: usize = 4096;
/// The launcher sets these itself, or they would run foreign code or commands before the game.
const RESERVED: [&str; 17] = [
	"-xmx",
	"-cp",
	"-classpath",
	"--class-path",
	"-jar",
	"-djava.library.path",
	"-javaagent",
	"-agentlib",
	"-agentpath",
	"-xbootclasspath",
	"-xx:onerror",
	"-xx:onoutofmemoryerror",
	"-xx:flags",
	"-xx:vmoptionsfile",
	"-xrun",
	"-version",
	"-m",
];

/// Splits the text into arguments. Quotes keep spaces inside one argument; a backslash is an
/// ordinary character, because Windows paths contain it.
pub(crate) fn parse(input: &str) -> Result<Vec<String>> {
	if input.len() > MAX_LENGTH {
		return Err(Error::Invalid("аргументы Java слишком длинные".into()));
	}
	let mut arguments = Vec::new();
	let mut current: Option<String> = None;
	let mut quote = None;
	for character in input.chars() {
		if quote == Some(character) {
			quote = None;
		} else if quote.is_none() && matches!(character, '"' | '\'') {
			quote = Some(character);
			current.get_or_insert_default();
		} else if quote.is_none() && character.is_whitespace() {
			arguments.extend(current.take());
		} else {
			current.get_or_insert_default().push(character);
		}
	}
	if quote.is_some() {
		return Err(Error::Invalid(
			"в аргументах Java не закрыта кавычка".into(),
		));
	}
	arguments.extend(current);
	for argument in &arguments {
		let lower = argument.to_ascii_lowercase();
		let reserved = RESERVED.iter().any(|name| {
			lower.strip_prefix(name).is_some_and(|rest| match *name {
				// `-Xmx4G` and `-Xrunlib` carry the value without a separator.
				"-xmx" | "-xrun" | "-xbootclasspath" => true,
				_ => rest.is_empty() || rest.starts_with([':', '=']),
			})
		});
		if !argument.starts_with('-') || argument.contains(char::is_control) || reserved {
			return Err(Error::Invalid(format!(
				"аргумент Java «{argument}» нельзя использовать"
			)));
		}
	}
	Ok(arguments)
}

#[cfg(test)]
mod tests {
	use super::parse;

	#[test]
	fn splits_quotes_and_keeps_windows_paths() {
		assert_eq!(
			parse(r#"  -XX:+UseG1GC "-Dpath=C:\My Games\x"  -Dname='a b' "#).unwrap(),
			["-XX:+UseG1GC", r"-Dpath=C:\My Games\x", "-Dname=a b"]
		);
		assert!(parse("  ").unwrap().is_empty());
	}
	#[test]
	fn refuses_arguments_that_replace_the_launcher_or_run_commands() {
		for bad in [
			"-Xmx8G",
			"-cp x",
			"-classpath",
			"-jar",
			"-javaagent:evil.jar",
			"-agentpath:x",
			"-Djava.library.path=x",
			"-XX:OnOutOfMemoryError=calc",
			"-XX:OnError=calc",
			"-XX:Flags=x",
			"@file",
			"net.example.Main",
			"\"-Dunclosed",
		] {
			assert!(parse(bad).is_err(), "{bad}");
		}
		// Similar names of harmless options stay available.
		assert!(parse("-Xms2G -XX:MaxGCPauseMillis=50 -Dmixin.debug=true").is_ok());
	}
}
