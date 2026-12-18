use crate::skin_profile::{ProfileApi, texture_key, valid_cape};
use crate::skin_texture::comparable;
use crate::skins::{Skin, decode_skin, render};
use crate::storage::{Result, Store};
use base64::{Engine, prelude::BASE64_STANDARD};
use serde::{Deserialize, Serialize};
use std::path::Path;
use uuid::Uuid;

const MAX_PNG_BYTES: usize = 1_048_576;
const MAX_ITEMS: usize = 128;
// 128 entries with the longest names, cape and texture keys take about 64 KB.
const MAX_INDEX_BYTES: usize = 262_144;

#[derive(Clone, Serialize, Deserialize)]
pub struct SavedSkin {
	pub id: String,
	pub name: String,
	pub slim: bool,
	#[serde(default)]
	pub active_for: Vec<String>,
	/// `None` keeps the profile cape, `"none"` removes it, a UUID equips that cape.
	#[serde(default)]
	pub cape_id: Option<String>,
	/// Minecraft texture identifier, known once the skin has been seen in a profile.
	#[serde(default)]
	pub texture_key: Option<String>,
	/// The arm model was edited here and not applied yet, so profile synchronization
	/// must not overwrite it.
	#[serde(default, skip_serializing_if = "std::ops::Not::not")]
	pub model_pending: bool,
	#[serde(skip_deserializing)]
	pub preview: Option<Skin>,
}

/// The skin currently active in a Minecraft profile.
pub(crate) struct ProfileLook {
	pub texture_key: Option<String>,
	pub slim: bool,
	pub cape_id: Option<String>,
	pub bytes: Vec<u8>,
}

#[derive(Clone, Serialize, sqlx::FromRow)]
pub struct SkinHistoryEntry {
	pub id: i64,
	pub account_uuid: String,
	pub skin_id: Option<String>,
	pub skin_name: String,
	pub applied_at: String,
}

pub async fn history(store: &Store, account: &str) -> Result<Vec<SkinHistoryEntry>> {
	store.account(account).await?;
	sqlx::query_as::<_, SkinHistoryEntry>("SELECT id, account_uuid, skin_id, skin_name, applied_at FROM skin_history WHERE account_uuid = ? ORDER BY id DESC LIMIT 100")
		.bind(account).fetch_all(&store.pool).await.map_err(|_| "Не удалось прочитать историю скинов".into())
}

async fn record_history(store: &Store, account: &str, skin: Option<(&str, &str)>) -> Result<()> {
	let (id, name) = skin.map_or((None, "Стандартный скин"), |(id, name)| {
		(Some(id), name)
	});
	sqlx::query("INSERT INTO skin_history(account_uuid, skin_id, skin_name) VALUES(?, ?, ?)")
		.bind(account)
		.bind(id)
		.bind(name)
		.execute(&store.pool)
		.await
		.map_err(|_| "Не удалось сохранить историю скинов".to_string())?;
	Ok(())
}

fn directory(store: &Store) -> std::path::PathBuf {
	store.directory.join("skin-library")
}
async fn index(store: &Store) -> Result<Vec<SavedSkin>> {
	match tokio::fs::read(directory(store).join("index.json")).await {
		Ok(bytes) if bytes.len() <= MAX_INDEX_BYTES => {
			serde_json::from_slice(&bytes).map_err(|_| {
				"Повреждён каталог скинов. Восстановите index.json из резервной копии.".into()
			})
		}
		Ok(_) => Err("Каталог скинов слишком большой".into()),
		Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Vec::new()),
		Err(_) => Err("Не удалось прочитать каталог скинов".into()),
	}
}
async fn persist(store: &Store, skins: &[SavedSkin]) -> Result<()> {
	let root = directory(store);
	tokio::fs::create_dir_all(&root)
		.await
		.map_err(|_| "Не удалось создать каталог скинов")?;
	let temporary = root.join(format!("{}.tmp", Uuid::new_v4()));
	let data = serde_json::to_vec(skins).map_err(|_| "Не удалось сохранить каталог скинов")?;
	tokio::fs::write(&temporary, data)
		.await
		.map_err(|_| "Не удалось сохранить каталог скинов")?;
	if tokio::fs::rename(&temporary, root.join("index.json"))
		.await
		.is_err()
	{
		let _ = tokio::fs::remove_file(&temporary).await;
		return Err("Не удалось обновить каталог скинов".into());
	}
	Ok(())
}
fn skin_path(store: &Store, id: &str) -> Result<std::path::PathBuf> {
	Uuid::parse_str(id).map_err(|_| "Некорректный идентификатор скина")?;
	Ok(directory(store).join(format!("{id}.png")))
}
fn valid_name(name: &str) -> Result<String> {
	let name = name.trim();
	if name.is_empty() || name.chars().count() > 48 || name.chars().any(char::is_control) {
		return Err("Название скина должно содержать от 1 до 48 символов".into());
	}
	Ok(name.into())
}
fn decode_png(data: &str) -> Result<Vec<u8>> {
	let raw = data.strip_prefix("data:image/png;base64,").unwrap_or(data);
	if raw.len() > MAX_PNG_BYTES * 4 / 3 + 8 {
		return Err("PNG слишком большой".into());
	}
	let bytes = BASE64_STANDARD
		.decode(raw)
		.map_err(|_| "Некорректный PNG")?;
	if bytes.len() > MAX_PNG_BYTES || !bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
		return Err("Выберите PNG размером не более 1 МБ".into());
	}
	decode_skin(&bytes)?;
	Ok(bytes)
}
async fn read_skin(store: &Store, id: &str) -> Result<Vec<u8>> {
	let path = skin_path(store, id)?;
	let metadata = tokio::fs::symlink_metadata(&path)
		.await
		.map_err(|_| "Скин не найден")?;
	if metadata.file_type().is_symlink()
		|| !metadata.is_file()
		|| metadata.len() > MAX_PNG_BYTES as u64
	{
		return Err("Файл скина повреждён".into());
	}
	let bytes = tokio::fs::read(path)
		.await
		.map_err(|_| "Не удалось прочитать скин")?;
	decode_skin(&bytes)?;
	Ok(bytes)
}
pub async fn list(store: &Store) -> Result<Vec<SavedSkin>> {
	let mut skins = index(store).await?;
	for item in &mut skins {
		item.preview = read_skin(store, &item.id)
			.await
			.ok()
			.and_then(|bytes| render(&bytes, "local", "ready").ok());
	}
	Ok(skins)
}
pub async fn save(
	store: &Store,
	name: &str,
	slim: bool,
	data: &str,
	cape_id: Option<&str>,
) -> Result<Vec<SavedSkin>> {
	let item = SavedSkin {
		id: Uuid::new_v4().to_string(),
		name: valid_name(name)?,
		slim,
		active_for: Vec::new(),
		cape_id: valid_cape(cape_id)?,
		texture_key: None,
		model_pending: false,
		preview: None,
	};
	let bytes = decode_png(data)?;
	insert(store, index(store).await?, item, &bytes).await?;
	list(store).await
}
async fn insert(
	store: &Store,
	mut skins: Vec<SavedSkin>,
	item: SavedSkin,
	bytes: &[u8],
) -> Result<()> {
	if skins.len() >= MAX_ITEMS {
		return Err("Библиотека заполнена (128 скинов)".into());
	}
	let path = skin_path(store, &item.id)?;
	tokio::fs::create_dir_all(path.parent().unwrap_or(Path::new(".")))
		.await
		.map_err(|_| "Не удалось создать каталог скинов")?;
	if tokio::fs::write(&path, bytes).await.is_err() {
		let _ = tokio::fs::remove_file(path).await;
		return Err("Не удалось сохранить скин".into());
	}
	skins.insert(0, item);
	if let Err(error) = persist(store, &skins).await {
		let _ = tokio::fs::remove_file(path).await;
		return Err(error);
	}
	Ok(())
}
/// Adds the profile skin to the library unless an equal texture is already saved.
/// Adapted from `preserve_current_profile_skin` in Modrinth App, see `skin_profile.rs`.
pub(crate) async fn add_profile_skin(store: &Store, look: &ProfileLook) -> Result<()> {
	let skins = index(store).await?;
	if find_match(store, &skins, "", look).await?.is_some() {
		return Ok(());
	}
	let item = SavedSkin {
		id: Uuid::new_v4().to_string(),
		name: "Скин профиля".into(),
		slim: look.slim,
		active_for: Vec::new(),
		cape_id: look.cape_id.clone(),
		texture_key: look.texture_key.clone(),
		model_pending: false,
		preview: None,
	};
	insert(store, skins, item, &look.bytes).await
}
/// Whether the library holds a readable skin with this Minecraft texture key.
pub(crate) async fn has_texture(store: &Store, key: &str) -> Result<bool> {
	for item in index(store).await? {
		if item.texture_key.as_deref() == Some(key) && read_skin(store, &item.id).await.is_ok() {
			return Ok(true);
		}
	}
	Ok(false)
}
/// Finds the saved skin shown by the profile: by texture key, otherwise by normalized pixels.
/// Among equal textures the same arm model wins, then the entry already active for `account`.
async fn find_match(
	store: &Store,
	skins: &[SavedSkin],
	account: &str,
	look: &ProfileLook,
) -> Result<Option<usize>> {
	let pixels = comparable(&decode_skin(&look.bytes)?);
	let mut by_key = Vec::new();
	let mut by_pixels = Vec::new();
	for (position, item) in skins.iter().enumerate() {
		// An unreadable file does not represent the skin, even if its key matches.
		let Ok(bytes) = read_skin(store, &item.id).await else {
			continue;
		};
		if item.texture_key.is_some() && item.texture_key == look.texture_key {
			by_key.push(position);
		} else if decode_skin(&bytes).is_ok_and(|saved| comparable(&saved) == pixels) {
			by_pixels.push(position);
		}
	}
	let candidates = if by_key.is_empty() { by_pixels } else { by_key };
	Ok(candidates.into_iter().min_by_key(|&position| {
		let item = &skins[position];
		(
			item.slim != look.slim,
			!item.active_for.iter().any(|id| id == account),
		)
	}))
}
/// Makes `active_for` reflect the profile and returns the saved skin with the active texture.
/// Adapted from `sync_saved_skin_with_current_profile` in Modrinth App, see `skin_profile.rs`.
pub(crate) async fn sync_active(
	store: &Store,
	account: &str,
	look: Option<&ProfileLook>,
) -> Result<Option<String>> {
	let mut skins = index(store).await?;
	let matched = match look {
		Some(look) => find_match(store, &skins, account, look).await?,
		None => None,
	};
	let mut changed = false;
	for (position, item) in skins.iter_mut().enumerate() {
		let mut active = false;
		if let Some(look) = look
			&& matched == Some(position)
		{
			active = !item.model_pending || item.slim == look.slim;
			if active && (item.slim != look.slim || item.model_pending) {
				item.slim = look.slim;
				item.model_pending = false;
				changed = true;
			}
			if look.texture_key.is_some() && item.texture_key != look.texture_key {
				item.texture_key = look.texture_key.clone();
				changed = true;
			}
		}
		if item.active_for.iter().any(|id| id == account) != active {
			item.active_for.retain(|id| id != account);
			if active {
				item.active_for.push(account.into());
			}
			changed = true;
		}
	}
	if changed {
		persist(store, &skins).await?;
	}
	Ok(matched.map(|position| skins[position].id.clone()))
}
pub async fn rename(
	store: &Store,
	id: &str,
	name: &str,
	slim: Option<bool>,
) -> Result<Vec<SavedSkin>> {
	let name = valid_name(name)?;
	let mut skins = index(store).await?;
	let item = skins
		.iter_mut()
		.find(|item| item.id == id)
		.ok_or("Скин не найден")?;
	item.name = name;
	if let Some(slim) = slim {
		if item.slim != slim {
			item.active_for.clear();
			item.model_pending = true;
		}
		item.slim = slim;
	}
	persist(store, &skins).await?;
	list(store).await
}
pub async fn update(
	store: &Store,
	id: &str,
	name: &str,
	slim: bool,
	data: Option<&str>,
	cape_id: Option<&str>,
) -> Result<Vec<SavedSkin>> {
	let name = valid_name(name)?;
	let cape_id = valid_cape(cape_id)?;
	let replacement = data.map(decode_png).transpose()?;
	let mut skins = index(store).await?;
	let item = skins
		.iter_mut()
		.find(|item| item.id == id)
		.ok_or("Скин не найден")?;
	let changed_appearance = item.slim != slim || replacement.is_some();
	item.name = name;
	item.cape_id = cape_id;
	item.model_pending |= item.slim != slim;
	item.slim = slim;
	if replacement.is_some() {
		item.texture_key = None;
	}
	if changed_appearance {
		item.active_for.clear();
	}
	if let Some(bytes) = replacement {
		let path = skin_path(store, id)?;
		let original = read_skin(store, id).await?;
		let staging = directory(store).join(format!("{}.tmp", Uuid::new_v4()));
		tokio::fs::write(&staging, bytes)
			.await
			.map_err(|_| "Не удалось подготовить новую текстуру")?;
		if tokio::fs::rename(&staging, &path).await.is_err() {
			let _ = tokio::fs::remove_file(staging).await;
			return Err("Не удалось заменить текстуру скина".into());
		}
		if let Err(error) = persist(store, &skins).await {
			let rollback = directory(store).join(format!("{}.tmp", Uuid::new_v4()));
			if tokio::fs::write(&rollback, original).await.is_err()
				|| tokio::fs::rename(&rollback, &path).await.is_err()
			{
				return Err(
					"Не удалось восстановить прежнюю текстуру после ошибки записи каталога".into(),
				);
			}
			return Err(error);
		}
	} else {
		persist(store, &skins).await?;
	}
	list(store).await
}
pub async fn remove(store: &Store, id: &str) -> Result<Vec<SavedSkin>> {
	let mut skins = index(store).await?;
	let path = skin_path(store, id)?;
	let count = skins.len();
	skins.retain(|item| item.id != id);
	if count == skins.len() {
		return Err("Скин не найден".into());
	}
	persist(store, &skins).await?;
	let _ = tokio::fs::remove_file(path).await;
	list(store).await
}
pub async fn local_skin(store: &Store, account: &str) -> Result<Option<Skin>> {
	let skins = index(store).await?;
	let Some(item) = skins
		.iter()
		.find(|item| item.active_for.iter().any(|id| id == account))
	else {
		return Ok(None);
	};
	let bytes = read_skin(store, &item.id).await?;
	Ok(Some(render(&bytes, "local", "ready")?))
}
#[cfg(test)]
pub async fn apply_local(store: &Store, account: &str, id: &str) -> Result<Vec<SavedSkin>> {
	store.account(account).await?;
	read_skin(store, id).await?;
	let mut skins = index(store).await?;
	if !skins.iter().any(|item| item.id == id) {
		return Err("Скин не найден".into());
	}
	for item in &mut skins {
		item.active_for.retain(|value| value != account);
		if item.id == id {
			item.active_for.push(account.into());
		}
	}
	persist(store, &skins).await?;
	let name = &skins
		.iter()
		.find(|item| item.id == id)
		.ok_or("Скин не найден")?
		.name;
	record_history(store, account, Some((id, name))).await?;
	list(store).await
}
pub async fn reset_local(store: &Store, account: &str) -> Result<Vec<SavedSkin>> {
	store.account(account).await?;
	let mut skins = index(store).await?;
	for item in &mut skins {
		item.active_for.retain(|value| value != account);
	}
	persist(store, &skins).await?;
	record_history(store, account, None).await?;
	list(store).await
}
async fn bytes(store: &Store, id: &str) -> Result<(Vec<u8>, bool)> {
	let skins = index(store).await?;
	let item = skins
		.iter()
		.find(|item| item.id == id)
		.ok_or("Скин не найден")?;
	Ok((read_skin(store, id).await?, item.slim))
}
pub(crate) async fn cape(store: &Store, id: &str) -> Result<Option<String>> {
	let skins = index(store).await?;
	let item = skins
		.into_iter()
		.find(|item| item.id == id)
		.ok_or("Скин не найден")?;
	Ok(item.cape_id)
}
/// Uploads a saved skin and records it only after the profile confirms the change.
pub(crate) async fn upload_microsoft(
	store: &Store,
	api: &ProfileApi<'_>,
	id: &str,
) -> Result<Vec<SavedSkin>> {
	let account = api.account;
	let (bytes, slim) = bytes(store, id).await?;
	api.upload_skin(&bytes, slim).await?;
	let profile = api.fetch().await?;
	let active = profile
		.active_skin()
		.ok_or("Скин ещё не появился в профиле Minecraft. Проверьте позже.")?;
	if !active
		.variant
		.eq_ignore_ascii_case(if slim { "slim" } else { "classic" })
	{
		return Err("Minecraft вернул другую модель скина".into());
	}
	let parsed = url::Url::parse(&active.url).map_err(|_| "Некорректный URL скина Minecraft")?;
	if !["http", "https"].contains(&parsed.scheme())
		|| parsed.host_str() != Some("textures.minecraft.net")
		|| !parsed.path().starts_with("/texture/")
	{
		return Err("Minecraft вернул недопустимый URL скина".into());
	}
	sqlx::query("UPDATE accounts SET skin_url = ?, skin_provider = 'mojang' WHERE uuid = ?")
		.bind(&active.url)
		.bind(account)
		.execute(&store.pool)
		.await
		.map_err(|_| "Не удалось сохранить подтверждённый скин")?;
	let mut skins = index(store).await?;
	for item in &mut skins {
		item.active_for.retain(|value| value != account);
		if item.id == id {
			item.active_for.push(account.into());
			item.texture_key = texture_key(&active.url);
			item.model_pending = false;
		}
	}
	persist(store, &skins).await?;
	let name = &skins
		.iter()
		.find(|item| item.id == id)
		.ok_or("Скин не найден")?
		.name;
	record_history(store, account, Some((id, name))).await?;
	list(store).await
}

#[cfg(test)]
mod tests {
	use super::*;

	async fn upload_microsoft_with_client(
		store: &Store,
		account: &str,
		id: &str,
		token: &str,
		client: &reqwest::Client,
		endpoint: &str,
	) -> Result<Vec<SavedSkin>> {
		let api = ProfileApi::with_client(client.clone(), endpoint, account, token);
		upload_microsoft(store, &api, id).await
	}
	#[tokio::test]
	async fn reads_the_previous_index_format_and_keeps_the_profile_cape() {
		let directory = std::env::temp_dir().join(format!("urod-skin-index-{}", Uuid::new_v4()));
		let store = Store::open(directory.clone()).await.unwrap();
		let id = Uuid::new_v4().to_string();
		let library = directory.join("skin-library");
		tokio::fs::create_dir_all(&library).await.unwrap();
		tokio::fs::write(
			library.join(format!("{id}.png")),
			include_bytes!("../assets/steve.png"),
		)
		.await
		.unwrap();
		tokio::fs::write(
			library.join("index.json"),
			serde_json::json!([{"id": id, "name": "Старый", "slim": true, "active_for": ["a"], "preview": null}])
				.to_string(),
		)
		.await
		.unwrap();
		let skins = list(&store).await.expect("old index");
		assert_eq!(skins[0].name, "Старый");
		assert_eq!(skins[0].active_for, ["a"]);
		assert!(skins[0].preview.is_some());
		assert!(skins[0].cape_id.is_none() && skins[0].texture_key.is_none());
		let json = serde_json::to_value(&skins[0]).unwrap();
		assert!(json["cape_id"].is_null() && json["texture_key"].is_null());
		store.pool.close().await;
		tokio::fs::remove_dir_all(directory).await.unwrap();
	}
	#[tokio::test]
	async fn cape_preference_is_validated_and_does_not_reset_the_active_skin() {
		let directory = std::env::temp_dir().join(format!("urod-skin-cape-{}", Uuid::new_v4()));
		let store = Store::open(directory.clone()).await.unwrap();
		store.add_offline("cape_test").await.unwrap();
		let account = crate::storage::offline_uuid("cape_test").to_string();
		let png = BASE64_STANDARD.encode(include_bytes!("../assets/steve.png"));
		assert!(
			save(&store, "Скин", false, &png, Some("../cape"))
				.await
				.is_err()
		);
		assert!(list(&store).await.unwrap().is_empty());
		let saved = save(&store, "Скин", false, &png, Some("none"))
			.await
			.unwrap();
		assert_eq!(saved[0].cape_id.as_deref(), Some("none"));
		let id = saved[0].id.clone();
		apply_local(&store, &account, &id).await.unwrap();
		assert!(
			update(&store, &id, "Скин", false, None, Some("bad"))
				.await
				.is_err()
		);
		let cape = Uuid::new_v4();
		let updated = update(
			&store,
			&id,
			"Скин",
			false,
			None,
			Some(&cape.simple().to_string()),
		)
		.await
		.unwrap();
		assert_eq!(updated[0].cape_id, Some(cape.hyphenated().to_string()));
		assert_eq!(updated[0].active_for, [account.as_str()]);
		let cleared = update(&store, &id, "Скин", false, None, None)
			.await
			.unwrap();
		assert!(cleared[0].cape_id.is_none());
		store.pool.close().await;
		tokio::fs::remove_dir_all(directory).await.unwrap();
	}
	#[tokio::test]
	async fn the_largest_possible_library_stays_readable() {
		let directory = std::env::temp_dir().join(format!("urod-skin-limit-{}", Uuid::new_v4()));
		let store = Store::open(directory.clone()).await.unwrap();
		let item = SavedSkin {
			id: Uuid::new_v4().to_string(),
			name: "\u{1F600}".repeat(48),
			slim: false,
			active_for: vec![Uuid::new_v4().to_string(); 8],
			cape_id: Some(Uuid::new_v4().to_string()),
			texture_key: Some("a".repeat(64)),
			model_pending: true,
			preview: None,
		};
		persist(&store, &vec![item; MAX_ITEMS]).await.unwrap();
		assert_eq!(index(&store).await.unwrap().len(), MAX_ITEMS);
		store.pool.close().await;
		tokio::fs::remove_dir_all(directory).await.unwrap();
	}
	#[test]
	fn rejects_invalid_skin_data_and_unsafe_names() {
		assert!(decode_png("data:image/png;base64,YWJj").is_err());
		assert!(valid_name("\n").is_err());
		assert!(valid_name(&"a".repeat(49)).is_err());
	}
	#[tokio::test]
	async fn stores_multiple_skins_and_restores_active_offline_skin() {
		let directory = std::env::temp_dir().join(format!("urod-skins-{}", Uuid::new_v4()));
		let store = Store::open(directory.clone()).await.unwrap();
		store.add_offline("offline_test").await.unwrap();
		let account = crate::storage::offline_uuid("offline_test").to_string();
		let png = BASE64_STANDARD.encode(include_bytes!("../assets/steve.png"));
		let first = save(&store, "Первый", false, &png, None).await.unwrap();
		let first_id = first[0].id.clone();
		let second = save(&store, "Второй", true, &png, None).await.unwrap();
		let second_id = second[0].id.clone();
		assert_eq!(second.len(), 2);
		let edited = rename(&store, &second_id, "Переименован", Some(false))
			.await
			.unwrap();
		assert_eq!(edited[0].name, "Переименован");
		assert!(!edited[0].slim);
		apply_local(&store, &account, &first_id).await.unwrap();
		assert!(local_skin(&store, &account).await.unwrap().is_some());
		apply_local(&store, &account, &second_id).await.unwrap();
		let reloaded = list(&store).await.unwrap();
		assert_eq!(
			reloaded
				.iter()
				.filter(|item| item.active_for.len() == 1)
				.count(),
			1
		);
		assert_eq!(reloaded[0].id, second_id);
		assert_eq!(reloaded[0].active_for, [account.as_str()]);
		assert_eq!(history(&store, &account).await.unwrap().len(), 2);
		let original = bytes(&store, &second_id).await.unwrap().0;
		assert!(
			update(&store, &second_id, "Изменён", true, Some("not a PNG"), None)
				.await
				.is_err()
		);
		assert_eq!(bytes(&store, &second_id).await.unwrap().0, original);
		assert_eq!(list(&store).await.unwrap()[0].name, "Переименован");
		let mut image = image::load_from_memory(&original).unwrap().to_rgba8();
		image.put_pixel(8, 8, image::Rgba([244, 32, 31, 255]));
		let mut encoded = std::io::Cursor::new(Vec::new());
		image::DynamicImage::ImageRgba8(image)
			.write_to(&mut encoded, image::ImageFormat::Png)
			.unwrap();
		let replacement = BASE64_STANDARD.encode(encoded.into_inner());
		let updated = update(
			&store,
			&second_id,
			"Изменён",
			true,
			Some(&replacement),
			None,
		)
		.await
		.unwrap();
		assert_eq!(updated[0].name, "Изменён");
		assert!(updated[0].slim);
		assert!(updated[0].active_for.is_empty());
		assert_ne!(bytes(&store, &second_id).await.unwrap().0, original);
		assert!(local_skin(&store, &account).await.unwrap().is_none());
		reset_local(&store, &account).await.unwrap();
		assert!(local_skin(&store, &account).await.unwrap().is_none());
		assert_eq!(history(&store, &account).await.unwrap().len(), 3);
		remove(&store, &first_id).await.unwrap();
		assert_eq!(list(&store).await.unwrap().len(), 1);
		drop(store);
		let _ = tokio::fs::remove_dir_all(directory).await;
	}
	#[tokio::test]
	async fn fifteen_pngs_keep_per_account_selections_and_history_after_reopens() {
		let directory = std::env::temp_dir().join(format!("urod-skin-stress-{}", Uuid::new_v4()));
		let store = Store::open(directory.clone())
			.await
			.expect("isolated store");
		let accounts = ["SkinUserA", "SkinUserB", "SkinUserC"];
		for name in accounts {
			store.add_offline(name).await.expect("account");
		}
		let base = image::load_from_memory(include_bytes!("../assets/steve.png"))
			.unwrap()
			.to_rgba8();
		let mut ids = Vec::new();
		for n in 0..15 {
			let mut image = base.clone();
			image.put_pixel(8, 8, image::Rgba([n, 40, 80, 255]));
			let mut output = std::io::Cursor::new(Vec::new());
			image::DynamicImage::ImageRgba8(image)
				.write_to(&mut output, image::ImageFormat::Png)
				.unwrap();
			let saved = save(
				&store,
				&format!("Skin {n}"),
				n % 2 == 1,
				&BASE64_STANDARD.encode(output.into_inner()),
				None,
			)
			.await
			.expect("PNG import");
			ids.push(saved[0].id.clone());
		}
		assert_eq!(list(&store).await.unwrap().len(), 15);
		assert_eq!(
			ids.iter().collect::<std::collections::HashSet<_>>().len(),
			15
		);
		for (position, name) in accounts.iter().enumerate() {
			let account = crate::storage::offline_uuid(name).to_string();
			for id in ids.iter().skip(position).take(3) {
				apply_local(&store, &account, id)
					.await
					.expect("select skin");
			}
			assert_eq!(history(&store, &account).await.unwrap().len(), 3);
			assert_eq!(
				history(&store, &account).await.unwrap()[0]
					.skin_id
					.as_deref(),
				Some(ids[position + 2].as_str())
			);
		}
		let malformed = BASE64_STANDARD.encode(b"\x89PNG\r\n\x1a\ninvalid");
		assert!(
			save(&store, "broken", false, &malformed, None)
				.await
				.is_err()
		);
		let invalid_size = image::DynamicImage::new_rgba8(32, 32);
		let mut output = std::io::Cursor::new(Vec::new());
		invalid_size
			.write_to(&mut output, image::ImageFormat::Png)
			.unwrap();
		assert!(
			save(
				&store,
				"wrong size",
				false,
				&BASE64_STANDARD.encode(output.into_inner()),
				None
			)
			.await
			.is_err()
		);
		store.pool.close().await;
		for _ in 0..20 {
			let reopened = Store::open(directory.clone()).await.expect("reopen store");
			assert_eq!(list(&reopened).await.unwrap().len(), 15);
			for (position, name) in accounts.iter().enumerate() {
				let account = crate::storage::offline_uuid(name).to_string();
				let selected = list(&reopened)
					.await
					.unwrap()
					.into_iter()
					.find(|item| item.active_for.contains(&account))
					.expect("selected skin");
				assert_eq!(selected.id, ids[position + 2]);
				let history = history(&reopened, &account).await.expect("history");
				assert_eq!(history.len(), 3);
				assert!(
					history
						.iter()
						.all(|entry| entry.account_uuid == account && !entry.applied_at.is_empty())
				);
			}
			reopened.pool.close().await;
		}
		let reopened = Store::open(directory.clone()).await.unwrap();
		let account = crate::storage::offline_uuid(accounts[0]).to_string();
		apply_local(&reopened, &account, &ids[0])
			.await
			.expect("restore previous skin");
		assert_eq!(history(&reopened, &account).await.unwrap().len(), 4);
		rename(&reopened, &ids[0], "Restored", None)
			.await
			.expect("rename skin");
		remove(&reopened, &ids[1]).await.expect("delete skin");
		assert_eq!(list(&reopened).await.unwrap().len(), 14);
		reopened.pool.close().await;
		tokio::fs::remove_dir_all(directory).await.expect("cleanup");
	}
	#[tokio::test]
	async fn microsoft_skin_mock_records_only_a_verified_profile_change() {
		use std::sync::{
			Arc,
			atomic::{AtomicBool, AtomicU8, Ordering},
		};
		let directory = std::env::temp_dir().join(format!("urod-ms-skin-{}", Uuid::new_v4()));
		let store = Store::open(directory.clone())
			.await
			.expect("isolated store");
		let account_id = Uuid::new_v4();
		store
			.microsoft(
				urod_app_lib::MicrosoftProfile {
					uuid: account_id,
					nickname: "SyntheticMicrosoft".into(),
					skin_url: None,
				},
				true,
			)
			.await
			.expect("synthetic profile");
		let account = account_id.to_string();
		let png = BASE64_STANDARD.encode(include_bytes!("../assets/steve.png"));
		let id = save(&store, "Mock Skin", false, &png, None).await.unwrap()[0]
			.id
			.clone();
		let server = tiny_http::Server::http("127.0.0.1:0").expect("mock bind");
		let endpoint = format!("http://{}/minecraft/profile", server.server_addr());
		let mode = Arc::new(AtomicU8::new(1));
		let stop = Arc::new(AtomicBool::new(false));
		let worker_mode = mode.clone();
		let worker_stop = stop.clone();
		let expected_id = account.replace('-', "");
		let worker = std::thread::spawn(move || {
			while !worker_stop.load(Ordering::SeqCst) {
				let Some(request) = server
					.recv_timeout(std::time::Duration::from_millis(20))
					.expect("mock request")
				else {
					continue;
				};
				assert!(
					request
						.headers()
						.iter()
						.any(|header| header.field.equiv("Authorization")
							&& header.value.as_str() == "Bearer synthetic-skin-token")
				);
				let phase = worker_mode.load(Ordering::SeqCst);
				let response = if request.url().ends_with("/skins") {
					if phase == 1 {
						tiny_http::Response::from_string("expired").with_status_code(401)
					} else if phase == 3 {
						tiny_http::Response::from_string("offline").with_status_code(503)
					} else {
						tiny_http::Response::from_string("{}").with_status_code(200)
					}
				} else if phase == 4 {
					tiny_http::Response::from_string("offline").with_status_code(503)
				} else {
					let id = if phase == 2 {
						"wrong-profile"
					} else {
						&expected_id
					};
					let body = serde_json::json!({"id":id,"skins":[{"state":"ACTIVE","variant":"CLASSIC","url":"https://textures.minecraft.net/texture/synthetic"}]}).to_string();
					tiny_http::Response::from_string(body).with_status_code(200)
				};
				request.respond(response).expect("mock response");
			}
		});
		let client = reqwest::Client::builder()
			.redirect(reqwest::redirect::Policy::none())
			.timeout(std::time::Duration::from_secs(2))
			.build()
			.unwrap();
		let token = "synthetic-skin-token";
		let expired =
			upload_microsoft_with_client(&store, &account, &id, token, &client, &endpoint)
				.await
				.err()
				.expect("rejected upload");
		assert!(expired.contains("истекла"));
		assert!(!expired.contains(token));
		assert!(history(&store, &account).await.unwrap().is_empty());
		mode.store(3, Ordering::SeqCst);
		let unavailable =
			upload_microsoft_with_client(&store, &account, &id, token, &client, &endpoint)
				.await
				.err()
				.expect("service unavailable");
		assert!(unavailable.contains("HTTP 503"));
		assert!(history(&store, &account).await.unwrap().is_empty());
		mode.store(2, Ordering::SeqCst);
		let mismatch =
			upload_microsoft_with_client(&store, &account, &id, token, &client, &endpoint)
				.await
				.err()
				.expect("rejected upload");
		assert!(mismatch.contains("другой профиль"));
		assert!(history(&store, &account).await.unwrap().is_empty());
		mode.store(4, Ordering::SeqCst);
		let unverified =
			upload_microsoft_with_client(&store, &account, &id, token, &client, &endpoint)
				.await
				.err()
				.expect("profile unavailable");
		assert!(unverified.contains("Не удалось проверить профиль"));
		assert!(history(&store, &account).await.unwrap().is_empty());
		mode.store(0, Ordering::SeqCst);
		let saved = upload_microsoft_with_client(&store, &account, &id, token, &client, &endpoint)
			.await
			.expect("verified upload");
		assert_eq!(saved[0].active_for, [account.as_str()]);
		assert_eq!(
			history(&store, &account).await.unwrap()[0]
				.skin_id
				.as_deref(),
			Some(id.as_str())
		);
		stop.store(true, Ordering::SeqCst);
		worker.join().expect("mock server join");
		store.pool.close().await;
		tokio::fs::remove_dir_all(directory).await.expect("cleanup");
	}
	#[cfg(unix)]
	#[tokio::test]
	async fn rejects_a_symlink_replacing_a_saved_skin() {
		let directory = std::env::temp_dir().join(format!("urod-skin-link-{}", Uuid::new_v4()));
		let store = Store::open(directory.clone()).await.unwrap();
		let png = BASE64_STANDARD.encode(include_bytes!("../assets/steve.png"));
		let saved = save(&store, "Link test", false, &png, None).await.unwrap();
		let id = &saved[0].id;
		let path = skin_path(&store, id).unwrap();
		tokio::fs::remove_file(&path).await.unwrap();
		std::os::unix::fs::symlink(
			Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/steve.png"),
			&path,
		)
		.unwrap();
		assert!(read_skin(&store, id).await.is_err());
		assert!(list(&store).await.unwrap()[0].preview.is_none());
		drop(store);
		let _ = tokio::fs::remove_dir_all(directory).await;
	}
}
