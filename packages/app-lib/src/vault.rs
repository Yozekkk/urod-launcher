//! Native OS vault only: no fallback to plaintext files or WebView storage.
use crate::Result;
use serde::{Serialize, de::DeserializeOwned};
use zeroize::Zeroizing;
const SERVICE: &str = "com.urod.launcher";
/// Windows Credential Manager accepts at most 2560 bytes per item and stores
/// passwords as UTF-16. Microsoft credentials are longer than the resulting 1280
/// characters, so they are split across several items there.
#[cfg(windows)]
const ITEM_LIMIT: usize = 1280;
#[cfg(not(windows))]
const ITEM_LIMIT: usize = usize::MAX;
/// Prefix of the main item when its value is split. JSON never starts with it.
const PARTS: &str = "urod-parts:";

/// One flat namespace of native vault items.
trait Items {
	fn get(&self, name: &str) -> Result<Option<Zeroizing<String>>>;
	fn set(&self, name: &str, value: &str) -> Result<()>;
	fn delete(&self, name: &str) -> Result<()>;
}
struct Native;
impl Items for Native {
	fn get(&self, name: &str) -> Result<Option<Zeroizing<String>>> {
		match keyring::Entry::new(SERVICE, name)?.get_password() {
			Ok(value) => Ok(Some(Zeroizing::new(value))),
			Err(keyring::Error::NoEntry) => Ok(None),
			Err(error) => Err(error.into()),
		}
	}
	fn set(&self, name: &str, value: &str) -> Result<()> {
		Ok(keyring::Entry::new(SERVICE, name)?.set_password(value)?)
	}
	fn delete(&self, name: &str) -> Result<()> {
		match keyring::Entry::new(SERVICE, name)?.delete_credential() {
			Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
			Err(error) => Err(error.into()),
		}
	}
}

fn part_name(name: &str, slot: char, index: usize) -> String {
	format!("{name}#{slot}{index}")
}
/// Reads `urod-parts:<slot>:<count>`; `None` means the value is stored whole.
fn parse_parts(value: &str) -> Result<Option<(char, usize)>> {
	let Some(rest) = value.strip_prefix(PARTS) else {
		return Ok(None);
	};
	rest.split_once(':')
		.and_then(|(slot, count)| {
			let slot = match slot {
				"a" => 'a',
				"b" => 'b',
				_ => return None,
			};
			Some((slot, count.parse().ok()?))
		})
		.map(Some)
		.ok_or_else(broken_parts)
}
fn broken_parts() -> crate::Error {
	crate::Error::OtherError("Stored credentials are incomplete; sign in again".into())
}
fn split(value: &str, limit: usize) -> Vec<&str> {
	let mut parts = Vec::new();
	let (mut start, mut units) = (0, 0);
	for (index, char) in value.char_indices() {
		if units + char.len_utf16() > limit {
			parts.push(&value[start..index]);
			(start, units) = (index, 0);
		}
		units += char.len_utf16();
	}
	parts.push(&value[start..]);
	parts
}
fn read(items: &impl Items, name: &str) -> Result<Option<Zeroizing<String>>> {
	let Some(value) = items.get(name)? else {
		return Ok(None);
	};
	let Some((slot, count)) = parse_parts(&value)? else {
		return Ok(Some(value));
	};
	let mut parts = Vec::new();
	for index in 0..count {
		parts.push(
			items
				.get(&part_name(name, slot, index))?
				.ok_or_else(broken_parts)?,
		);
	}
	let mut whole = Zeroizing::new(String::with_capacity(parts.iter().map(|p| p.len()).sum()));
	for part in &parts {
		whole.push_str(part);
	}
	Ok(Some(whole))
}
/// New parts go to the unused slot and the main item switches to them last, so an
/// interrupted save leaves the previous credentials readable.
fn write(items: &impl Items, name: &str, value: &str, limit: usize) -> Result<()> {
	let previous = items
		.get(name)?
		.and_then(|value| parse_parts(&value).ok().flatten())
		.map(|(slot, _)| slot);
	let parts = split(value, limit);
	if parts.len() == 1 {
		items.set(name, value)?;
		if previous.is_some() {
			discard(items, name, 'a');
			discard(items, name, 'b');
		}
		return Ok(());
	}
	let slot = if previous == Some('a') { 'b' } else { 'a' };
	let saved = parts
		.iter()
		.enumerate()
		.try_for_each(|(index, part)| items.set(&part_name(name, slot, index), part))
		.and_then(|()| items.set(name, &format!("{PARTS}{slot}:{}", parts.len())));
	if let Err(error) = saved {
		discard(items, name, slot);
		return Err(error);
	}
	if let Some(previous) = previous {
		discard(items, name, previous);
	}
	Ok(())
}
fn clear(items: &impl Items, name: &str, slot: char) -> Result<()> {
	let mut index = 0;
	while items.get(&part_name(name, slot, index))?.is_some() {
		index += 1;
	}
	// Last part first: an interrupted cleanup keeps the rest discoverable.
	for index in (0..index).rev() {
		items.delete(&part_name(name, slot, index))?;
	}
	Ok(())
}
/// Cleanup after the outcome is already decided must not change that outcome.
fn discard(items: &impl Items, name: &str, slot: char) {
	if clear(items, name, slot).is_err() {
		tracing::warn!("Unused credential parts could not be removed");
	}
}
fn erase(items: &impl Items, name: &str) -> Result<()> {
	clear(items, name, 'a')?;
	clear(items, name, 'b')?;
	items.delete(name)
}

pub(crate) async fn load<T: DeserializeOwned + Send + 'static>(name: &str) -> Result<Option<T>> {
	#[cfg(test)]
	if let Ok(store) = TEST_VAULT.try_with(Clone::clone) {
		return store
			.lock()
			.expect("test vault lock")
			.get(name)
			.map(|v| serde_json::from_str(v))
			.transpose()
			.map_err(Into::into);
	}
	let name = name.to_owned();
	tokio::task::spawn_blocking(move || {
		read(&Native, &name)?
			.map(|value| serde_json::from_str(&value))
			.transpose()
			.map_err(Into::into)
	})
	.await?
}
pub(crate) async fn save<T: Serialize>(name: &str, value: &T) -> Result<()> {
	#[cfg(test)]
	if TEST_VAULT_DENY_WRITE
		.try_with(|deny| *deny)
		.unwrap_or(false)
	{
		return Err(
			keyring::Error::NoStorageAccess(Box::new(std::io::Error::new(
				std::io::ErrorKind::PermissionDenied,
				"synthetic vault unavailable",
			)))
			.into(),
		);
	}
	let name = name.to_owned();
	let value = Zeroizing::new(serde_json::to_string(value)?);
	#[cfg(test)]
	if let Ok(store) = TEST_VAULT.try_with(Clone::clone) {
		store
			.lock()
			.expect("test vault lock")
			.insert(name, value.to_string());
		return Ok(());
	}
	tokio::task::spawn_blocking(move || write(&Native, &name, &value, ITEM_LIMIT)).await?
}
pub(crate) async fn remove(name: &str) -> Result<()> {
	#[cfg(test)]
	if let Ok(store) = TEST_VAULT.try_with(Clone::clone) {
		store.lock().expect("test vault lock").remove(name);
		return Ok(());
	}
	let name = name.to_owned();
	tokio::task::spawn_blocking(move || erase(&Native, &name)).await?
}

#[cfg(test)]
tokio::task_local! { pub(crate) static TEST_VAULT: std::sync::Arc<std::sync::Mutex<std::collections::HashMap<String,String>>>; }

#[cfg(test)]
tokio::task_local! { pub(crate) static TEST_VAULT_DENY_WRITE: bool; }

#[cfg(test)]
mod tests {
	use super::*;
	use std::{cell::RefCell, collections::BTreeMap};

	const LIMIT: usize = 1280;
	/// Rejects long items the way Windows Credential Manager does.
	#[derive(Default)]
	struct Limited {
		items: RefCell<BTreeMap<String, String>>,
		fail_on: Option<String>,
	}
	impl Items for Limited {
		fn get(&self, name: &str) -> Result<Option<Zeroizing<String>>> {
			Ok(self.items.borrow().get(name).cloned().map(Zeroizing::new))
		}
		fn set(&self, name: &str, value: &str) -> Result<()> {
			if value.encode_utf16().count() > LIMIT || self.fail_on.as_deref() == Some(name) {
				return Err(keyring::Error::TooLong("password".into(), 2560).into());
			}
			self.items.borrow_mut().insert(name.into(), value.into());
			Ok(())
		}
		fn delete(&self, name: &str) -> Result<()> {
			self.items.borrow_mut().remove(name);
			Ok(())
		}
	}
	fn stored(items: &Limited) -> String {
		read(items, "id").unwrap().unwrap().to_string()
	}

	#[test]
	fn long_credentials_survive_the_windows_item_limit() {
		let items = Limited::default();
		let value = "x".repeat(LIMIT * 3 + 7);
		assert!(items.set("id", &value).is_err());
		write(&items, "id", &value, LIMIT).unwrap();
		assert_eq!(stored(&items), value);
		let newer = "я😀".repeat(1500);
		write(&items, "id", &newer, LIMIT).unwrap();
		assert_eq!(stored(&items), newer);
		write(&items, "id", "{}", LIMIT).unwrap();
		assert_eq!(stored(&items), "{}");
		assert_eq!(items.items.borrow().len(), 1);
		write(&items, "id", &value, LIMIT).unwrap();
		erase(&items, "id").unwrap();
		assert!(items.items.borrow().is_empty());
	}
	#[test]
	fn failed_save_keeps_previous_credentials() {
		let old = "o".repeat(LIMIT * 2);
		let new = "n".repeat(LIMIT * 3);
		for fail_on in ["id#b0", "id#b2", "id"] {
			let mut items = Limited::default();
			write(&items, "id", &old, LIMIT).unwrap();
			items.fail_on = Some(fail_on.into());
			assert!(write(&items, "id", &new, LIMIT).is_err());
			assert_eq!(stored(&items), old);
			assert_eq!(items.items.borrow().len(), 3);
		}
	}
	#[test]
	fn missing_part_is_reported_instead_of_truncated() {
		let items = Limited::default();
		write(&items, "id", &"x".repeat(LIMIT * 2), LIMIT).unwrap();
		items.delete("id#a1").unwrap();
		assert!(read(&items, "id").is_err());
	}
	#[test]
	fn whole_items_from_earlier_versions_stay_readable() {
		let items = Limited::default();
		items.set("id", r#"{"access_token":"old"}"#).unwrap();
		assert_eq!(stored(&items), r#"{"access_token":"old"}"#);
	}
}
