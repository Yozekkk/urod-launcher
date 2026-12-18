//! Minecraft Services profile: active skin, capes and their synchronization with the library.
//!
//! Adapted from Modrinth App, commit 85152a911e0b7850f758339d1ccd7560364c82a4:
//! - packages/app-lib/src/state/minecraft_skins/mojang_api.rs (cape equip/unequip);
//! - packages/app-lib/src/api/minecraft_skins.rs (get_available_capes, get_available_skins,
//!   preserve_current_profile_skin, unequip_skin_now, equip_skin_now, sync_cape);
//! - packages/app-lib/src/api/minecraft_skins/assets/default/default_skins.rs (texture keys only).
//!
//! Copyright Rinth, Inc. and contributors. Licensed under GPL-3.0-only.
use crate::{
	skin_library::{self, ProfileLook, SavedSkin},
	skins::{SkinService, allowed_skin_url, data_url, decode_bounded, decode_skin, render},
	storage::{Result, Store},
};
use futures_util::{StreamExt, future::join_all};
use reqwest::StatusCode;
use serde::{Deserialize, Serialize};
use std::{
	collections::HashMap,
	path::Path,
	sync::Mutex,
	time::{Duration, Instant},
};
use uuid::Uuid;

/// `SavedSkin::cape_id` value that removes the cape when the skin is applied.
pub(crate) const NO_CAPE: &str = "none";
const PROFILE_ENDPOINT: &str = "https://api.minecraftservices.com/minecraft/profile";
const PROFILE_TTL: Duration = Duration::from_secs(60);
const MAX_PROFILE_BYTES: usize = 65_536;
const MAX_TEXTURE_BYTES: u64 = 1_048_576;
const MAX_CAPE_WIDTH: u32 = 512;

/// Textures Minecraft Services assigns to profiles without a custom skin. They are always
/// available, so replacing them loses nothing and they are not copied into the library.
const DEFAULT_TEXTURE_KEYS: [&str; 18] = [
	"46acd06e8483b176e8ea39fc12fe105eb3a2a4970f5100057e9d84d4b60bdfa7",
	"1abc803022d8300ab7578b189294cce39622d9a404cdc00d3feacfdf45be6981",
	"6ac6ca262d67bcfb3dbc924ba8215a18195497c780058a5749de674217721892",
	"4c05ab9e07b3505dc3ec11370c3bdce5570ad2fb2b562e9b9dd9cf271f81aa44",
	"fece7017b1bb13926d1158864b283b8b930271f80a90482f174cca6a17e88236",
	"daf3d88ccb38f11f74814e92053d92f7728ddb1a7955652a60e30cb27ae6659f",
	"226c617fde5b1ba569aa08bd2cb6fd84c93337532a872b3eb7bf66bdd5b395f8",
	"e5cdc3243b2153ab28a159861be643a4fc1e3c17d291cdd3e57a7f370ad676f3",
	"7cb3ba52ddd5cc82c0b050c3f920f87da36add80165846f479079663805433db",
	"dc0fcfaf2aa040a83dc0de4e56058d1bbb2ea40157501f3e7d15dc245e493095",
	"6c160fbd16adbc4bff2409e70180d911002aebcfa811eb6ec3d1040761aea6dd",
	"90e75cd429ba6331cd210b9bd19399527ee3bab467b5a9f61cb8a27b177f6789",
	"d5c4ee5ce20aed9e33e866c66caa37178606234b3721084bf01d13320fb2eb3f",
	"31f477eb1a7beee631c2ca64d06f8f68fa93a3386d04452ab27f43acdf1b60cb",
	"b66bc80f002b10371e2fa23de6f230dd5e2f3affc2e15786f65bc9be4c6eb71a",
	"a3bd16079f764cd541e072e888fe43885e711f98658323db0f9a6045da91ee7a",
	"eee522611005acf256dbd152e992c60c0bb7978cb0f3127807700e478ad97664",
	"f5dddb41dcafef616e959c2817808e0be741c89ffbfed39134a13e75b811863d",
];

#[derive(Serialize)]
pub(crate) struct SkinProfile {
	pub current: Option<CurrentSkin>,
	pub capes: Vec<Cape>,
}
#[derive(Serialize)]
pub(crate) struct CurrentSkin {
	pub texture: String,
	pub head: Option<String>,
	pub slim: bool,
	pub saved_id: Option<String>,
}
#[derive(Serialize)]
pub(crate) struct Cape {
	pub id: String,
	pub name: String,
	pub texture: String,
	pub equipped: bool,
}

#[derive(Clone, Deserialize)]
pub(crate) struct Profile {
	#[serde(default)]
	id: String,
	#[serde(default)]
	skins: Vec<ProfileSkin>,
	#[serde(default)]
	capes: Vec<ProfileCape>,
}
#[derive(Clone, Deserialize)]
pub(crate) struct ProfileSkin {
	#[serde(default)]
	state: String,
	#[serde(default)]
	pub url: String,
	#[serde(default)]
	pub variant: String,
}
#[derive(Clone, Deserialize)]
pub(crate) struct ProfileCape {
	#[serde(default)]
	id: String,
	#[serde(default)]
	state: String,
	#[serde(default)]
	url: String,
	#[serde(default)]
	alias: String,
}
impl Profile {
	pub(crate) fn active_skin(&self) -> Option<&ProfileSkin> {
		self.skins.iter().find(|skin| skin.state == "ACTIVE")
	}
	fn active_cape(&self) -> Option<Uuid> {
		self.capes
			.iter()
			.find(|cape| cape.state == "ACTIVE")
			.and_then(|cape| Uuid::parse_str(&cape.id).ok())
	}
}
impl ProfileSkin {
	fn slim(&self) -> bool {
		self.variant.eq_ignore_ascii_case("slim")
	}
	fn is_default(&self) -> bool {
		texture_key(&self.url).is_some_and(|key| DEFAULT_TEXTURE_KEYS.contains(&key.as_str()))
	}
}

/// Short-lived profile responses. Callers hold `skin_gate` while filling or invalidating it.
#[derive(Default)]
pub(crate) struct ProfileCache(Mutex<HashMap<String, (Instant, Profile)>>);
impl ProfileCache {
	fn entries(&self) -> std::sync::MutexGuard<'_, HashMap<String, (Instant, Profile)>> {
		self.0.lock().unwrap_or_else(|error| error.into_inner())
	}
	fn get(&self, account: &str) -> Option<Profile> {
		self.entries()
			.get(account)
			.filter(|(fetched, _)| fetched.elapsed() < PROFILE_TTL)
			.map(|(_, profile)| profile.clone())
	}
	fn put(&self, account: &str, profile: &Profile) {
		self.entries()
			.insert(account.into(), (Instant::now(), profile.clone()));
	}
	fn invalidate(&self, account: &str) {
		self.entries().remove(account);
	}
}

/// Minecraft Services requests for one account. The token never leaves this process and is not
/// part of any error text.
pub(crate) struct ProfileApi<'a> {
	client: reqwest::Client,
	endpoint: String,
	pub(crate) account: &'a str,
	token: &'a str,
}
impl<'a> ProfileApi<'a> {
	pub(crate) fn new(account: &'a str, token: &'a str) -> Result<Self> {
		let client = reqwest::Client::builder()
			.https_only(true)
			.redirect(reqwest::redirect::Policy::none())
			.timeout(Duration::from_secs(20))
			.build()
			.map_err(|_| "Не удалось подготовить соединение Minecraft")?;
		Ok(Self::with_client(client, PROFILE_ENDPOINT, account, token))
	}
	pub(crate) fn with_client(
		client: reqwest::Client,
		endpoint: &str,
		account: &'a str,
		token: &'a str,
	) -> Self {
		Self {
			client,
			endpoint: endpoint.into(),
			account,
			token,
		}
	}
	pub(crate) async fn fetch(&self) -> Result<Profile> {
		let response = self
			.client
			.get(&self.endpoint)
			.bearer_auth(self.token)
			.send()
			.await
			.map_err(|_| "Не удалось проверить профиль Minecraft: сервис недоступен")?;
		rejection(response.status(), "Не удалось проверить профиль Minecraft")?;
		let profile = read_profile(response).await?;
		self.check_owner(&profile)?;
		Ok(profile)
	}
	fn check_owner(&self, profile: &Profile) -> Result<()> {
		if !profile
			.id
			.eq_ignore_ascii_case(&self.account.replace('-', ""))
		{
			return Err("Minecraft вернул другой профиль".into());
		}
		Ok(())
	}
	pub(crate) async fn upload_skin(&self, bytes: &[u8], slim: bool) -> Result<()> {
		let boundary = format!("urod-{}", Uuid::new_v4());
		let mut body = format!("--{boundary}\r\nContent-Disposition: form-data; name=\"variant\"\r\n\r\n{}\r\n--{boundary}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"skin.png\"\r\nContent-Type: image/png\r\n\r\n", if slim { "slim" } else { "classic" }).into_bytes();
		body.extend_from_slice(bytes);
		body.extend_from_slice(format!("\r\n--{boundary}--\r\n").as_bytes());
		let response = self
			.client
			.post(format!("{}/skins", self.endpoint))
			.bearer_auth(self.token)
			.header(
				reqwest::header::CONTENT_TYPE,
				format!("multipart/form-data; boundary={boundary}"),
			)
			.body(body)
			.send()
			.await
			.map_err(|_| "Minecraft Services недоступен")?;
		rejection(response.status(), "Minecraft Services отклонил скин")
	}
	async fn reset_skin(&self) -> Result<()> {
		let response = self
			.client
			.delete(format!("{}/skins/active", self.endpoint))
			.bearer_auth(self.token)
			.send()
			.await
			.map_err(|_| "Minecraft Services недоступен")?;
		rejection(response.status(), "Minecraft Services отклонил сброс")
	}
	/// Equips the cape, or removes the active one when `cape` is `None`.
	async fn set_cape(&self, cape: Option<Uuid>) -> Result<()> {
		let url = format!("{}/capes/active", self.endpoint);
		let request = match cape {
			Some(id) => self
				.client
				.put(url)
				.header(reqwest::header::CONTENT_TYPE, "application/json")
				.body(serde_json::json!({ "capeId": id.hyphenated() }).to_string()),
			None => self.client.delete(url),
		};
		let response = request
			.bearer_auth(self.token)
			.header(reqwest::header::ACCEPT, "application/json")
			.send()
			.await
			.map_err(|_| "Minecraft Services недоступен")?;
		rejection(response.status(), "Minecraft Services отклонил плащ")?;
		// The response normally contains the updated profile; an unreadable body after
		// a successful status is not an error.
		if let Ok(profile) = read_profile(response).await
			&& self.check_owner(&profile).is_ok()
			&& profile.active_cape() != cape
		{
			return Err("Minecraft Services не подтвердил изменение плаща".into());
		}
		Ok(())
	}
}
fn rejection(status: StatusCode, action: &str) -> Result<()> {
	if status.is_success() {
		Ok(())
	} else if status == StatusCode::UNAUTHORIZED {
		Err("Сессия Minecraft истекла. Войдите в Microsoft снова.".into())
	} else {
		Err(format!("{action}: HTTP {}", status.as_u16()))
	}
}
async fn read_profile(response: reqwest::Response) -> Result<Profile> {
	let mut stream = response.bytes_stream();
	let mut body = Vec::new();
	while let Some(chunk) = stream.next().await {
		let chunk = chunk.map_err(|_| "Не удалось прочитать профиль Minecraft")?;
		if body.len() + chunk.len() > MAX_PROFILE_BYTES {
			return Err("Ответ профиля Minecraft слишком большой".into());
		}
		body.extend_from_slice(&chunk);
	}
	serde_json::from_slice(&body).map_err(|_| "Некорректный профиль Minecraft".into())
}

/// Normalizes the optional cape preference: absent, `none`, or a cape UUID.
pub(crate) fn valid_cape(cape: Option<&str>) -> Result<Option<String>> {
	match cape {
		None => Ok(None),
		Some(NO_CAPE) => Ok(Some(NO_CAPE.into())),
		Some(id) => Uuid::parse_str(id)
			.map(|id| Some(id.hyphenated().to_string()))
			.map_err(|_| "Некорректный идентификатор плаща".into()),
	}
}

/// The last segment of a Minecraft texture URL, if it can safely identify a cached file.
pub(crate) fn texture_key(url: &str) -> Option<String> {
	let url = url::Url::parse(url).ok()?;
	let key = url.path().strip_prefix("/texture/")?;
	(url.host_str() == Some("textures.minecraft.net")
		&& (1..=64).contains(&key.len())
		&& key.bytes().all(|byte| byte.is_ascii_hexdigit()))
	.then(|| key.to_ascii_lowercase())
}
fn allowed_profile_texture(url: &url::Url) -> bool {
	url.host_str() == Some("textures.minecraft.net") && allowed_skin_url(url)
}

/// Returns a texture from the content-addressed disk cache or from `textures.minecraft.net`.
async fn texture(
	service: &SkinService,
	store: &Store,
	url: &str,
	valid: fn(&[u8]) -> bool,
) -> Result<Vec<u8>> {
	let key = texture_key(url).ok_or("Minecraft вернул недопустимый адрес текстуры")?;
	let cache = store.directory.join("skin-textures");
	let path = cache.join(format!("{key}.png"));
	if let Ok(metadata) = tokio::fs::symlink_metadata(&path).await
		&& metadata.is_file()
		&& metadata.len() <= MAX_TEXTURE_BYTES
		&& let Ok(bytes) = tokio::fs::read(&path).await
		&& valid(&bytes)
	{
		return Ok(bytes);
	}
	let bytes = service
		.download_from(
			&format!("https://textures.minecraft.net/texture/{key}"),
			allowed_profile_texture,
		)
		.await
		.map_err(|_| "Не удалось загрузить текстуру профиля Minecraft")?
		.ok_or("Текстура профиля Minecraft не найдена")?;
	if !valid(&bytes) {
		return Err("Minecraft вернул повреждённую текстуру".into());
	}
	// The cache is an optimization: a read-only or full disk must not hide the texture.
	let _ = write_cache(&cache, &path, &bytes).await;
	Ok(bytes)
}
async fn write_cache(cache: &Path, path: &Path, bytes: &[u8]) -> std::io::Result<()> {
	tokio::fs::create_dir_all(cache).await?;
	let staging = cache.join(format!("{}.tmp", Uuid::new_v4()));
	let written = match tokio::fs::write(&staging, bytes).await {
		Ok(()) => tokio::fs::rename(&staging, path).await,
		Err(error) => Err(error),
	};
	if written.is_err() {
		let _ = tokio::fs::remove_file(&staging).await;
	}
	written
}
fn valid_skin(bytes: &[u8]) -> bool {
	decode_skin(bytes).is_ok()
}
fn decode_cape(bytes: &[u8]) -> Result<image::RgbaImage> {
	let texture = decode_bounded(bytes, MAX_CAPE_WIDTH, MAX_CAPE_WIDTH / 2)?;
	let (width, height) = texture.dimensions();
	if width == 0 || width % 64 != 0 || height * 2 != width {
		return Err("Некорректный размер плаща".into());
	}
	Ok(texture)
}
fn valid_cape_texture(bytes: &[u8]) -> bool {
	decode_cape(bytes).is_ok()
}

async fn active_look(
	service: &SkinService,
	store: &Store,
	profile: &Profile,
) -> Result<Option<ProfileLook>> {
	let Some(skin) = profile.active_skin() else {
		return Ok(None);
	};
	let bytes = texture(service, store, &skin.url, valid_skin).await?;
	Ok(Some(ProfileLook {
		texture_key: texture_key(&skin.url),
		slim: skin.slim(),
		cape_id: profile
			.active_cape()
			.map(|cape| cape.hyphenated().to_string()),
		bytes,
	}))
}

/// Loads the active skin and synchronizes the library with it. The caller holds `skin_gate`.
/// Cape textures are loaded separately so that slow downloads do not block skin changes.
pub(crate) async fn load_current(
	service: &SkinService,
	store: &Store,
	api: &ProfileApi<'_>,
	force: bool,
) -> Result<(Option<CurrentSkin>, Vec<ProfileCape>)> {
	let cached = if force {
		None
	} else {
		service.profiles.get(api.account)
	};
	let profile = match cached {
		Some(profile) => profile,
		None => {
			service.profiles.invalidate(api.account);
			let profile = api.fetch().await?;
			service.profiles.put(api.account, &profile);
			profile
		}
	};
	let look = active_look(service, store, &profile).await?;
	let saved_id = skin_library::sync_active(store, api.account, look.as_ref()).await?;
	let current = match look {
		Some(look) => {
			let preview = render(&look.bytes, "mojang", "ready")?;
			Some(CurrentSkin {
				texture: preview.texture.ok_or("Не удалось отобразить скин")?,
				head: preview.head,
				slim: look.slim,
				saved_id,
			})
		}
		None => None,
	};
	Ok((current, profile.capes))
}

/// Capes whose texture cannot be loaded are skipped; the others stay available.
pub(crate) async fn load_capes(
	service: &SkinService,
	store: &Store,
	capes: &[ProfileCape],
) -> Vec<Cape> {
	join_all(capes.iter().map(|cape| async move {
		let id = Uuid::parse_str(&cape.id).ok()?;
		let loaded = async {
			let bytes = texture(service, store, &cape.url, valid_cape_texture).await?;
			data_url(decode_cape(&bytes)?)
		}
		.await;
		let texture = match loaded {
			Ok(texture) => texture,
			Err(error) => {
				tracing::warn!("cape texture skipped: {error}");
				return None;
			}
		};
		let name: String = cape
			.alias
			.chars()
			.filter(|char| !char.is_control())
			.take(64)
			.collect();
		Some(Cape {
			id: id.hyphenated().to_string(),
			name: if name.trim().is_empty() {
				"Плащ".into()
			} else {
				name
			},
			texture,
			equipped: cape.state == "ACTIVE",
		})
	}))
	.await
	.into_iter()
	.flatten()
	.collect()
}

/// Saves the active profile skin before it is replaced, unless the library already has it.
async fn preserve_current(service: &SkinService, store: &Store, profile: &Profile) -> Result<()> {
	let Some(skin) = profile.active_skin().filter(|skin| !skin.is_default()) else {
		return Ok(());
	};
	// A known texture needs no download, so a texture host failure cannot block the change.
	if let Some(key) = texture_key(&skin.url)
		&& skin_library::has_texture(store, &key).await?
	{
		return Ok(());
	}
	let Some(look) = active_look(service, store, profile).await? else {
		return Ok(());
	};
	skin_library::add_profile_skin(store, &look).await
}

pub(crate) async fn import_current(
	service: &SkinService,
	store: &Store,
	api: &ProfileApi<'_>,
) -> Result<Vec<SavedSkin>> {
	service.profiles.invalidate(api.account);
	let profile = api.fetch().await?;
	service.profiles.put(api.account, &profile);
	let look = active_look(service, store, &profile)
		.await?
		.ok_or("В профиле Minecraft нет активного скина")?;
	skin_library::add_profile_skin(store, &look).await?;
	skin_library::sync_active(store, api.account, Some(&look)).await?;
	skin_library::list(store).await
}

/// Applies a saved skin, then its cape preference.
pub(crate) async fn apply(
	service: &SkinService,
	store: &Store,
	api: &ProfileApi<'_>,
	id: &str,
) -> Result<Vec<SavedSkin>> {
	let cape = skin_library::cape(store, id).await?;
	service.profiles.invalidate(api.account);
	let profile = api.fetch().await?;
	preserve_current(service, store, &profile)
		.await
		.map_err(|error| format!("Скин не изменён: не удалось сохранить текущий. {error}"))?;
	let skins = skin_library::upload_microsoft(store, api, id).await?;
	sync_cape(api, &profile, cape.as_deref())
		.await
		.map_err(|error| format!("Скин применён, но плащ не изменён. {error}"))?;
	Ok(skins)
}

async fn sync_cape(api: &ProfileApi<'_>, profile: &Profile, target: Option<&str>) -> Result<()> {
	let target = match target {
		None => return Ok(()),
		Some(NO_CAPE) => None,
		Some(id) => Some(Uuid::parse_str(id).map_err(|_| "Некорректный идентификатор плаща")?),
	};
	if profile.active_cape() == target {
		return Ok(());
	}
	if let Some(target) = target
		&& !profile
			.capes
			.iter()
			.any(|cape| Uuid::parse_str(&cape.id) == Ok(target))
	{
		return Err("Этот плащ недоступен выбранному аккаунту.".into());
	}
	api.set_cape(target).await
}

/// Restores the default skin. The active cape is left as is.
pub(crate) async fn reset(
	service: &SkinService,
	store: &Store,
	api: &ProfileApi<'_>,
) -> Result<Vec<SavedSkin>> {
	service.profiles.invalidate(api.account);
	let profile = api.fetch().await?;
	preserve_current(service, store, &profile)
		.await
		.map_err(|error| format!("Скин не сброшен: не удалось сохранить текущий. {error}"))?;
	api.reset_skin().await?;
	let updated = api.fetch().await?;
	if let Some(previous) = profile.active_skin()
		&& !previous.is_default()
		&& updated
			.active_skin()
			.is_some_and(|skin| skin.url == previous.url)
	{
		return Err("Minecraft всё ещё показывает прежний скин. Проверьте профиль позже.".into());
	}
	sqlx::query("UPDATE accounts SET skin_url = NULL, skin_provider = 'fallback' WHERE uuid = ?")
		.bind(api.account)
		.execute(&store.pool)
		.await
		.map_err(|_| "Не удалось сохранить сброс скина")?;
	skin_library::reset_local(store, api.account).await
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::skins::TEST_SKIN_HTTP;
	use base64::{Engine, prelude::BASE64_STANDARD};
	use image::{DynamicImage, ImageFormat, Rgba, RgbaImage};
	use std::{
		io::Cursor,
		sync::{
			Arc,
			atomic::{AtomicBool, Ordering},
		},
	};

	const TOKEN: &str = "synthetic-profile-token";
	const CAPE_A: &str = "11111111-1111-4111-8111-111111111111";
	const CAPE_B: &str = "22222222-2222-4222-8222-222222222222";

	fn png(image: RgbaImage) -> Vec<u8> {
		let mut bytes = Cursor::new(Vec::new());
		DynamicImage::ImageRgba8(image)
			.write_to(&mut bytes, ImageFormat::Png)
			.expect("PNG fixture");
		bytes.into_inner()
	}
	fn skin_png(shade: u8) -> Vec<u8> {
		png(RgbaImage::from_pixel(64, 64, Rgba([shade, 10, 20, 255])))
	}
	fn encoded(bytes: &[u8]) -> String {
		BASE64_STANDARD.encode(bytes)
	}

	/// State of the synthetic Minecraft Services profile.
	#[derive(Default)]
	struct Remote {
		skin: Option<(String, &'static str)>,
		cape: Option<String>,
		textures: HashMap<String, Vec<u8>>,
		/// Texture key assigned to the next uploaded skin.
		upload_key: String,
		reject_cape: bool,
		requests: Vec<String>,
	}
	struct Fixture {
		remote: Arc<Mutex<Remote>>,
		base: String,
		directory: std::path::PathBuf,
		store: Store,
		service: SkinService,
		account: String,
		stop: Arc<AtomicBool>,
		worker: Option<std::thread::JoinHandle<()>>,
	}
	impl Fixture {
		async fn new() -> Self {
			let directory =
				std::env::temp_dir().join(format!("urod-skin-profile-{}", Uuid::new_v4()));
			let store = Store::open(directory.clone())
				.await
				.expect("isolated store");
			let uuid = Uuid::new_v4();
			store
				.microsoft(
					urod_app_lib::MicrosoftProfile {
						uuid,
						nickname: "SyntheticProfile".into(),
						skin_url: None,
					},
					true,
				)
				.await
				.expect("synthetic account");
			let remote = Arc::new(Mutex::new(Remote {
				textures: HashMap::from([
					("ca0e".into(), png(RgbaImage::new(64, 32))),
					("ca0f".into(), png(RgbaImage::new(128, 64))),
				]),
				upload_key: "beef".into(),
				..Default::default()
			}));
			let server = tiny_http::Server::http("127.0.0.1:0").expect("mock bind");
			let base = format!("http://{}", server.server_addr());
			let stop = Arc::new(AtomicBool::new(false));
			let worker = {
				let (remote, stop) = (remote.clone(), stop.clone());
				let id = uuid.simple().to_string();
				std::thread::spawn(move || {
					while !stop.load(Ordering::SeqCst) {
						if let Some(request) = server
							.recv_timeout(Duration::from_millis(20))
							.expect("mock receive")
						{
							respond(&mut remote.lock().expect("remote"), &id, request);
						}
					}
				})
			};
			Self {
				remote,
				base,
				directory,
				store,
				service: SkinService::new().expect("service"),
				account: uuid.to_string(),
				stop,
				worker: Some(worker),
			}
		}
		fn client() -> reqwest::Client {
			reqwest::Client::builder()
				.redirect(reqwest::redirect::Policy::none())
				.timeout(Duration::from_secs(10))
				.build()
				.expect("mock client")
		}
		fn api(&self) -> ProfileApi<'_> {
			ProfileApi::with_client(
				Self::client(),
				&format!("{}/minecraft/profile", self.base),
				&self.account,
				TOKEN,
			)
		}
		/// Routes texture downloads to the mock server.
		async fn mocked<T>(&self, future: impl Future<Output = T>) -> T {
			TEST_SKIN_HTTP
				.scope((Self::client(), self.base.clone()), future)
				.await
		}
		fn wear(&self, key: &str, variant: &'static str, texture: Vec<u8>) {
			let mut remote = self.remote.lock().expect("remote");
			remote.skin = Some((key.into(), variant));
			remote.textures.insert(key.into(), texture);
		}
		fn set(&self, change: impl FnOnce(&mut Remote)) {
			change(&mut self.remote.lock().expect("remote"));
		}
		fn requests(&self, prefix: &str) -> usize {
			self.remote
				.lock()
				.expect("remote")
				.requests
				.iter()
				.filter(|request| request.starts_with(prefix))
				.count()
		}
		async fn load(&self, force: bool) -> Result<SkinProfile> {
			self.mocked(async {
				let (current, capes) =
					load_current(&self.service, &self.store, &self.api(), force).await?;
				let capes = load_capes(&self.service, &self.store, &capes).await;
				Ok(SkinProfile { current, capes })
			})
			.await
		}
		async fn apply(&self, id: &str) -> Result<Vec<SavedSkin>> {
			self.mocked(apply(&self.service, &self.store, &self.api(), id))
				.await
		}
		async fn save(&self, name: &str, shade: u8, cape: Option<&str>) -> String {
			skin_library::save(&self.store, name, false, &encoded(&skin_png(shade)), cape)
				.await
				.expect("save skin")[0]
				.id
				.clone()
		}
		/// Copies a saved skin until the library is full; `save` renders every entry each time.
		async fn fill_library(&self, id: &str) {
			let library = self.directory.join("skin-library");
			let index = library.join("index.json");
			let mut items: Vec<serde_json::Value> =
				serde_json::from_slice(&tokio::fs::read(&index).await.expect("index"))
					.expect("index JSON");
			while items.len() < 128 {
				let mut copy = items[0].clone();
				let copy_id = Uuid::new_v4().to_string();
				tokio::fs::copy(
					library.join(format!("{id}.png")),
					library.join(format!("{copy_id}.png")),
				)
				.await
				.expect("copy skin");
				copy["id"] = copy_id.into();
				items.push(copy);
			}
			tokio::fs::write(&index, serde_json::to_vec(&items).expect("index JSON"))
				.await
				.expect("full index");
		}
		async fn list(&self) -> Vec<SavedSkin> {
			skin_library::list(&self.store).await.expect("list")
		}
		async fn close(mut self) {
			self.stop.store(true, Ordering::SeqCst);
			self.worker
				.take()
				.expect("worker")
				.join()
				.expect("mock server");
			self.store.pool.close().await;
			tokio::fs::remove_dir_all(&self.directory)
				.await
				.expect("cleanup");
		}
	}
	fn profile_json(remote: &Remote, id: &str) -> String {
		let skins: Vec<_> = remote
			.skin
			.iter()
			.map(|(key, variant)| {
				serde_json::json!({"id": "skin", "state": "ACTIVE", "variant": variant,
					"url": format!("http://textures.minecraft.net/texture/{key}")})
			})
			.collect();
		let capes: Vec<_> = [(CAPE_A, "ca0e", "Migrator"), (CAPE_B, "ca0f", "")]
			.iter()
			.map(|(id, key, alias)| {
				serde_json::json!({"id": id, "alias": alias,
					"state": if remote.cape.as_deref() == Some(id) { "ACTIVE" } else { "INACTIVE" },
					"url": format!("http://textures.minecraft.net/texture/{key}")})
			})
			.collect();
		serde_json::json!({"id": id, "name": "Synthetic", "skins": skins, "capes": capes})
			.to_string()
	}
	fn respond(remote: &mut Remote, id: &str, mut request: tiny_http::Request) {
		let route = format!("{} {}", request.method(), request.url());
		remote.requests.push(route.clone());
		let authorized = request.headers().iter().any(|header| {
			header.field.equiv("Authorization")
				&& header.value.as_str() == format!("Bearer {TOKEN}")
		});
		if let Some(key) = request.url().strip_prefix("/texture/") {
			assert!(!authorized, "the token is never sent to the texture host");
			let response = match remote.textures.get(key) {
				Some(bytes) => tiny_http::Response::from_data(bytes.clone()),
				None => tiny_http::Response::from_data(Vec::new()).with_status_code(503),
			};
			let _ = request.respond(response);
			return;
		}
		assert!(authorized);
		let mut status = 200;
		match route.as_str() {
			"GET /minecraft/profile" => {}
			"POST /minecraft/profile/skins" => {
				let mut body = Vec::new();
				request
					.as_reader()
					.read_to_end(&mut body)
					.expect("upload body");
				let slim = body.windows(8).any(|part| part == b"\r\n\r\nslim");
				remote.skin = Some((
					remote.upload_key.clone(),
					if slim { "SLIM" } else { "CLASSIC" },
				));
			}
			"DELETE /minecraft/profile/skins/active" => {
				remote.skin = Some((DEFAULT_TEXTURE_KEYS[13].into(), "CLASSIC"));
			}
			"PUT /minecraft/profile/capes/active" | "DELETE /minecraft/profile/capes/active"
				if remote.reject_cape =>
			{
				status = 503;
			}
			"PUT /minecraft/profile/capes/active" => {
				let body: serde_json::Value =
					serde_json::from_reader(request.as_reader()).expect("cape body");
				remote.cape = body["capeId"].as_str().map(Into::into);
			}
			"DELETE /minecraft/profile/capes/active" => remote.cape = None,
			other => panic!("unexpected request {other}"),
		}
		let body = profile_json(remote, id);
		let _ = request.respond(tiny_http::Response::from_string(body).with_status_code(status));
	}

	#[test]
	fn texture_keys_and_hosts_are_strict() {
		assert_eq!(
			texture_key("http://textures.minecraft.net/texture/AB12").as_deref(),
			Some("ab12")
		);
		for denied in [
			"http://textures.minecraft.net/texture/",
			"http://textures.minecraft.net/texture/synthetic",
			"http://textures.minecraft.net/texture/ab/12",
			"http://textures.minecraft.net/texture/..%2fab",
			"http://textures.minecraft.net.evil.example/texture/ab12",
			"https://ely.by/texture/ab12",
		] {
			assert!(texture_key(denied).is_none(), "{denied}");
		}
		let allowed = |url: &str| allowed_profile_texture(&url::Url::parse(url).expect("URL"));
		assert!(allowed("https://textures.minecraft.net/texture/ab12"));
		assert!(!allowed("http://textures.minecraft.net/texture/ab12"));
		assert!(!allowed("https://ely.by/storage/skins/skin.png"));
	}
	#[test]
	fn cape_preference_accepts_only_none_or_uuid() {
		assert_eq!(valid_cape(None).expect("keep"), None);
		assert_eq!(valid_cape(Some("none")).expect("none"), Some("none".into()));
		assert_eq!(
			valid_cape(Some(&CAPE_A.to_uppercase())).expect("uuid"),
			Some(CAPE_A.into())
		);
		for invalid in ["", "NONE", "cape", "../../index"] {
			assert!(valid_cape(Some(invalid)).is_err(), "{invalid}");
		}
	}
	#[test]
	fn cape_textures_have_bounded_proportional_dimensions() {
		for (width, height, valid) in [
			(64, 32, true),
			(128, 64, true),
			(512, 256, true),
			(64, 64, false),
			(96, 48, false),
			(1024, 512, false),
		] {
			assert_eq!(
				valid_cape_texture(&png(RgbaImage::new(width, height))),
				valid,
				"{width}x{height}"
			);
		}
		assert!(!valid_cape_texture(b"not a png"));
	}

	#[tokio::test]
	async fn profile_is_parsed_cached_and_survives_a_broken_cape() {
		let fixture = Fixture::new().await;
		let empty = fixture.load(false).await.expect("profile without a skin");
		assert!(empty.current.is_none());

		fixture.wear("aa01", "SLIM", skin_png(1));
		fixture.set(|remote| remote.cape = Some(CAPE_A.into()));
		assert!(
			fixture.load(false).await.expect("cached").current.is_none(),
			"the response is cached"
		);
		let profile = fixture.load(true).await.expect("forced");
		let current = profile.current.expect("active skin");
		assert!(current.slim && current.saved_id.is_none() && current.head.is_some());
		assert!(current.texture.starts_with("data:image/png;base64,"));
		assert_eq!(profile.capes.len(), 2);
		assert_eq!(
			(profile.capes[0].id.as_str(), profile.capes[0].name.as_str()),
			(CAPE_A, "Migrator")
		);
		assert!(profile.capes[0].equipped && !profile.capes[1].equipped);
		assert_eq!(profile.capes[1].name, "Плащ");
		assert_eq!(
			fixture.requests("GET /texture/"),
			3,
			"textures come from the disk cache after the first download"
		);
		let json = serde_json::to_string(&fixture.load(false).await.expect("profile")).unwrap();
		assert!(!json.contains(TOKEN));

		// A damaged cached file is downloaded again; an unavailable cape is only skipped.
		let cache = fixture.directory.join("skin-textures");
		tokio::fs::write(cache.join("ca0e.png"), b"broken")
			.await
			.unwrap();
		tokio::fs::write(cache.join("ca0f.png"), b"broken")
			.await
			.unwrap();
		fixture.set(|remote| {
			remote.textures.remove("ca0f");
		});
		let profile = fixture.load(false).await.expect("one cape is missing");
		assert_eq!(profile.capes.len(), 1);
		assert_eq!(profile.capes[0].id, CAPE_A);
		fixture.close().await;
	}

	#[tokio::test]
	async fn library_activity_follows_the_profile() {
		let fixture = Fixture::new().await;
		let first = fixture.save("Первый", 1, None).await;
		let second = fixture.save("Второй", 2, None).await;
		let find = |skins: Vec<SavedSkin>, id: &str| {
			skins.into_iter().find(|skin| skin.id == id).expect("skin")
		};
		// Matched by pixels: the PNG differs, the key is not known yet.
		let mut pixels = RgbaImage::from_pixel(64, 64, Rgba([1, 10, 20, 255]));
		pixels.put_pixel(8, 8, Rgba([1, 10, 20, 7]));
		fixture.wear("aa01", "SLIM", png(pixels));
		let current = fixture.load(true).await.expect("sync").current.unwrap();
		assert_eq!(current.saved_id.as_ref(), Some(&first));
		let saved = find(fixture.list().await, &first);
		assert_eq!(saved.active_for, [fixture.account.as_str()]);
		assert_eq!(saved.texture_key.as_deref(), Some("aa01"));
		assert!(saved.slim);

		// The skin was changed outside of the launcher.
		fixture.wear("aa02", "CLASSIC", skin_png(2));
		fixture.load(true).await.expect("sync");
		assert!(
			find(fixture.list().await, &first).active_for.is_empty()
				&& find(fixture.list().await, &second).active_for == [fixture.account.as_str()]
		);

		// An arm model edited locally is not reverted until it is applied.
		skin_library::update(&fixture.store, &second, "Второй", true, None, None)
			.await
			.expect("edit model");
		let current = fixture.load(false).await.expect("sync").current.unwrap();
		assert_eq!(current.saved_id.as_ref(), Some(&second));
		let edited = find(fixture.list().await, &second);
		assert!(edited.slim && edited.active_for.is_empty());
		let applied = find(fixture.apply(&second).await.expect("apply"), &second);
		assert!(applied.slim && !applied.model_pending);
		assert_eq!(applied.active_for, [fixture.account.as_str()]);

		// An unknown skin deactivates every saved one.
		fixture.wear("aa03", "CLASSIC", skin_png(3));
		let current = fixture.load(true).await.expect("sync").current.unwrap();
		assert!(current.saved_id.is_none());
		assert!(
			fixture
				.list()
				.await
				.iter()
				.all(|skin| skin.active_for.is_empty())
		);
		fixture.close().await;
	}

	#[tokio::test]
	async fn applying_preserves_an_unknown_skin_and_synchronizes_the_cape() {
		let fixture = Fixture::new().await;
		fixture.wear("aa01", "SLIM", skin_png(1));
		fixture.set(|remote| remote.cape = Some(CAPE_A.into()));
		let keep = fixture.save("Без изменения плаща", 2, None).await;
		let skins = fixture.apply(&keep).await.expect("apply");
		assert_eq!(skins.len(), 2);
		let preserved = skins
			.iter()
			.find(|skin| skin.name == "Скин профиля")
			.expect("preserved skin");
		assert!(preserved.slim && preserved.active_for.is_empty());
		assert_eq!(preserved.texture_key.as_deref(), Some("aa01"));
		assert_eq!(preserved.cape_id.as_deref(), Some(CAPE_A));
		let applied = skins.iter().find(|skin| skin.id == keep).unwrap();
		assert_eq!(applied.texture_key.as_deref(), Some("beef"));
		assert_eq!(applied.active_for, [fixture.account.as_str()]);
		assert_eq!(fixture.requests("PUT") + fixture.requests("DELETE"), 0);

		// The current skin is known by its key, so nothing is preserved again.
		fixture.set(|remote| remote.upload_key = "beef02".into());
		let other = fixture.save("Другой плащ", 3, Some(CAPE_B)).await;
		assert_eq!(fixture.apply(&other).await.expect("apply").len(), 3);
		assert_eq!(fixture.requests("PUT"), 1);
		assert_eq!(fixture.remote.lock().unwrap().cape.as_deref(), Some(CAPE_B));
		fixture.apply(&other).await.expect("same cape");
		assert_eq!(fixture.requests("PUT"), 1, "an equipped cape is not resent");

		fixture.set(|remote| remote.upload_key = "beef03".into());
		let bare = fixture.save("Без плаща", 4, Some(NO_CAPE)).await;
		fixture.apply(&bare).await.expect("remove cape");
		assert_eq!(fixture.requests("DELETE /minecraft/profile/capes"), 1);
		assert!(fixture.remote.lock().unwrap().cape.is_none());
		fixture.close().await;
	}

	#[tokio::test]
	async fn a_cape_failure_keeps_the_applied_skin_in_the_library() {
		let fixture = Fixture::new().await;
		let id = fixture.save("Скин", 2, Some(CAPE_A)).await;
		fixture.set(|remote| remote.reject_cape = true);
		let error = fixture.apply(&id).await.err().expect("cape rejected");
		assert!(error.starts_with("Скин применён, но плащ не изменён"));
		assert!(error.contains("HTTP 503") && !error.contains(TOKEN));
		assert_eq!(
			fixture.list().await[0].active_for,
			[fixture.account.as_str()]
		);

		let foreign = Uuid::new_v4().to_string();
		fixture.set(|remote| remote.upload_key = "beef02".into());
		let id = fixture.save("Чужой плащ", 3, Some(&foreign)).await;
		let error = fixture.apply(&id).await.err().expect("cape not owned");
		assert!(error.contains("недоступен выбранному аккаунту"));
		assert_eq!(
			fixture.requests("PUT"),
			1,
			"a foreign cape is not requested"
		);
		assert_eq!(fixture.list().await[0].id, id);
		assert_eq!(
			fixture.list().await[0].active_for,
			[fixture.account.as_str()]
		);
		fixture.close().await;
	}

	#[tokio::test]
	async fn the_skin_is_not_replaced_when_the_current_one_cannot_be_saved() {
		let fixture = Fixture::new().await;
		let id = fixture.save("Скин", 2, None).await;
		fixture.wear("aa01", "CLASSIC", skin_png(1));
		let texture = fixture
			.remote
			.lock()
			.unwrap()
			.textures
			.remove("aa01")
			.unwrap();
		let reset_error = fixture
			.mocked(reset(&fixture.service, &fixture.store, &fixture.api()))
			.await
			.err()
			.expect("reset refused");
		assert!(reset_error.starts_with("Скин не сброшен"));
		let error = fixture.apply(&id).await.err().expect("texture unavailable");
		assert!(error.starts_with("Скин не изменён"));

		fixture.wear("aa01", "CLASSIC", texture);
		fixture.fill_library(&id).await;
		assert_eq!(fixture.list().await.len(), 128);
		let error = fixture.apply(&id).await.err().expect("library is full");
		assert!(error.contains("Библиотека заполнена"));

		assert_eq!(fixture.requests("POST") + fixture.requests("DELETE"), 0);
		let skins = fixture.list().await;
		assert_eq!(skins.len(), 128);
		assert!(skins.iter().all(|skin| skin.active_for.is_empty()));
		fixture.close().await;
	}

	#[tokio::test]
	async fn reset_preserves_the_skin_and_default_skins_are_not_collected() {
		let fixture = Fixture::new().await;
		fixture.wear("aa01", "CLASSIC", skin_png(1));
		let api = fixture.api();
		let reset = || fixture.mocked(reset(&fixture.service, &fixture.store, &api));
		let skins = reset().await.expect("reset");
		assert_eq!(skins.len(), 1);
		assert_eq!(skins[0].name, "Скин профиля");
		assert!(skins[0].active_for.is_empty());
		assert!(skins[0].cape_id.is_none());
		assert_eq!(reset().await.expect("already default").len(), 1);
		fixture.close().await;
	}

	#[tokio::test]
	async fn importing_the_current_skin_is_idempotent() {
		let fixture = Fixture::new().await;
		let api = fixture.api();
		let import = || fixture.mocked(import_current(&fixture.service, &fixture.store, &api));
		let error = import().await.err().expect("no active skin");
		assert!(error.contains("нет активного скина"));
		fixture.wear("aa01", "SLIM", skin_png(1));
		for _ in 0..2 {
			let skins = import().await.expect("import");
			assert_eq!(skins.len(), 1);
			assert!(skins[0].slim);
			assert_eq!(skins[0].active_for, [fixture.account.as_str()]);
		}
		let current = fixture.load(false).await.expect("profile").current.unwrap();
		assert_eq!(current.saved_id.as_ref(), Some(&fixture.list().await[0].id));
		fixture.close().await;
	}
}
