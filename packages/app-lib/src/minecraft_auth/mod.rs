//! Adapted from Modrinth App main, packages/app-lib/src/state/minecraft_auth.rs.
//! Copyright remains with upstream contributors; GPL-3.0-only. Changes: isolated vault
//! persistence, no global launcher state, token-safe tracing and metadata-only public API.
use crate::Error;
use base64::Engine;
use base64::prelude::BASE64_URL_SAFE_NO_PAD;
use jiff::{SignedDuration, Timestamp};
use rand::Rng;
use reqwest::Response;
#[cfg(test)]
use reqwest::StatusCode;
use serde::{Deserialize, Serialize};
use serde_json::json;
use sha2::Digest;
use std::collections::HashMap;
use std::future::Future;
use std::time::Instant;
use url::Url;
use uuid::Uuid;
use zeroize::{Zeroize, ZeroizeOnDrop};

mod error;
pub use error::*;
pub struct MinecraftLoginFlow {
	verifier: String,
	session_id: String,
	pub auth_request_uri: String,
	pair: DeviceTokenPair,
	state: String,
	created: Instant,
}

#[tracing::instrument(skip_all)]
pub(crate) async fn login_begin() -> crate::Result<MinecraftLoginFlow> {
	let (pair, current_date) =
		DeviceTokenPair::refresh_and_get_device_token(Timestamp::now()).await?;

	let verifier = generate_oauth_challenge();
	let result = sha2::Sha256::digest(&verifier);
	let challenge = BASE64_URL_SAFE_NO_PAD.encode(result);

	match sisu_authenticate(&pair.token.token, &challenge, &pair.key, current_date).await {
		Ok((session_id, redirect_uri, state)) => {
			return Ok(MinecraftLoginFlow {
				verifier,
				session_id,
				auth_request_uri: redirect_uri.value.msa_oauth_redirect,
				pair,
				state,
				created: Instant::now(),
			});
		}
		Err(err) => return Err(Error::from(err)),
	}
}

#[tracing::instrument(skip_all)]
pub(crate) async fn login_finish(
	code: &str,
	flow: MinecraftLoginFlow,
) -> crate::Result<Credentials> {
	login_finish_at(code, flow, Instant::now()).await
}

async fn login_finish_at(
	code: &str,
	flow: MinecraftLoginFlow,
	now: Instant,
) -> crate::Result<Credentials> {
	if now.duration_since(flow.created) > std::time::Duration::from_secs(600) {
		return Err(Error::OtherError("Microsoft login flow expired".into()));
	}
	let pair = flow.pair;

	let oauth_token = oauth_token(code, &flow.verifier).await?;
	let sisu_authorize = sisu_authorize(
		Some(&flow.session_id),
		&oauth_token.value.access_token,
		&pair.token.token,
		&pair.key,
		oauth_token.date,
	)
	.await?;

	let xbox_token = xsts_authorize(
		sisu_authorize.value,
		&pair.token.token,
		&pair.key,
		sisu_authorize.date,
	)
	.await?;
	let minecraft_token = minecraft_token(xbox_token.value).await?;

	minecraft_entitlements(&minecraft_token.access_token).await?;

	let mut credentials = Credentials {
		client_id: MICROSOFT_CLIENT_ID.into(),
		offline_profile: MinecraftProfile::default(),
		access_token: minecraft_token.access_token,
		refresh_token: oauth_token.value.refresh_token,
		expires: minecraft_token.expires,
		active: true,
	};

	// During login, we need to fetch the online profile at least once to get the
	// player UUID and name to use for the offline profile, in order for that offline
	// profile to make sense. It's also important to modify the returned credentials
	// object, as otherwise continued usage of it will skip the profile cache due to
	// the dummy UUID
	let online_profile = minecraft_profile(&credentials.access_token).await?;
	credentials.offline_profile = online_profile;

	Ok(credentials)
}

#[derive(Serialize, Deserialize, Zeroize, ZeroizeOnDrop)]
pub(crate) struct Credentials {
	#[serde(default = "legacy_client_id")]
	pub client_id: String,
	/// The offline profile of the user these credentials are for.
	///
	/// Such a profile can only be relied upon to have a proper player UUID, which is
	/// never changed. A potentially stale username may be available, but no other data
	/// such as skins or capes is available.
	#[serde(rename = "profile")]
	#[zeroize(skip)]
	pub offline_profile: MinecraftProfile,
	pub access_token: String,
	pub refresh_token: String,
	#[zeroize(skip)]
	pub expires: Timestamp,
	#[zeroize(skip)]
	pub active: bool,
}

impl Credentials {
	pub(crate) async fn refresh(&mut self) -> crate::Result<bool> {
		if self.client_id != MICROSOFT_CLIENT_ID {
			return Err(Error::OtherError(
				"Microsoft client ID changed; sign in again".into(),
			));
		}
		if self.expires > Timestamp::now() + SignedDuration::from_mins(5) {
			return Ok(false);
		}
		let oauth = oauth_refresh(&self.refresh_token).await?;
		let (pair, date) = DeviceTokenPair::refresh_and_get_device_token(oauth.date).await?;
		let sisu = sisu_authorize(
			None,
			&oauth.value.access_token,
			&pair.token.token,
			&pair.key,
			date,
		)
		.await?;
		let xbox = xsts_authorize(sisu.value, &pair.token.token, &pair.key, sisu.date).await?;
		let minecraft = minecraft_token(xbox.value).await?;
		minecraft_entitlements(&minecraft.access_token).await?;
		let profile = minecraft_profile(&minecraft.access_token).await?;
		if profile.id != self.offline_profile.id {
			return Err(Error::OtherError("Minecraft profile UUID mismatch".into()));
		}
		let expires = minecraft.expires;
		self.offline_profile = profile;
		self.access_token = minecraft.access_token;
		self.refresh_token = oauth.value.refresh_token;
		self.expires = expires;
		Ok(true)
	}
	pub(crate) async fn profile(&self) -> crate::Result<MinecraftProfile> {
		Ok(minecraft_profile(&self.access_token).await?)
	}
}

pub(crate) struct DeviceTokenPair {
	pub token: DeviceToken,
	pub key: DeviceTokenKey,
}
impl DeviceTokenPair {
	async fn refresh_and_get_device_token(date: Timestamp) -> crate::Result<(Self, Timestamp)> {
		let key = generate_key()?;
		let response = device_token(&key, date).await?;
		Ok((
			Self {
				key,
				token: response.value,
			},
			response.date,
		))
	}
}
impl MinecraftLoginFlow {
	/// Validates the exact upstream OAuth callback and one-time state before accepting a code.
	pub fn code_from_redirect(&self, url: &Url) -> crate::Result<Option<String>> {
		self.code_from_redirect_at(url, Instant::now())
	}

	fn code_from_redirect_at(&self, url: &Url, now: Instant) -> crate::Result<Option<String>> {
		if url.scheme() != "https"
			|| url.host_str() != Some("login.live.com")
			|| url.path() != "/oauth20_desktop.srf"
			|| url.port_or_known_default() != Some(443)
			|| !url.username().is_empty()
			|| url.password().is_some()
		{
			return Ok(None);
		}
		if now.duration_since(self.created) > std::time::Duration::from_secs(600) {
			return Err(Error::OtherError("Microsoft OAuth flow expired".into()));
		}
		if url.fragment().is_some() {
			return Err(Error::OtherError(
				"Microsoft OAuth callback is invalid".into(),
			));
		}
		let states: Vec<_> = url
			.query_pairs()
			.filter(|(name, _)| name == "state")
			.collect();
		if states.len() != 1 || states[0].1 != self.state {
			return Err(Error::OtherError(
				"Microsoft OAuth callback state is invalid".into(),
			));
		}
		if url.query_pairs().any(|(name, _)| name == "error") {
			return Err(Error::OtherError(
				"Microsoft sign-in was cancelled or rejected".into(),
			));
		}
		let codes: Vec<_> = url
			.query_pairs()
			.filter(|(name, _)| name == "code")
			.collect();
		if codes.len() != 1 || codes[0].1.is_empty() {
			return Err(Error::OtherError(
				"Microsoft OAuth callback code is invalid".into(),
			));
		}
		Ok(Some(codes[0].1.to_string()))
	}
}
fn expiration(date: Timestamp, seconds: u64) -> crate::Result<Timestamp> {
	if !(1..=604800).contains(&seconds) {
		return Err(MinecraftAuthenticationError::InvalidExpiry.into());
	}
	date.checked_add(SignedDuration::from_secs(seconds as i64))
		.map_err(|_| MinecraftAuthenticationError::InvalidExpiry.into())
}
fn safe_error_response(body: &str) -> String {
	match serde_json::from_str::<OAuthErrorResponse>(body) {
		Ok(response) if response.error == "invalid_grant" => {
			r#"{"error":"invalid_grant"}"#.to_owned()
		}
		_ => "[redacted authentication response]".to_owned(),
	}
}
const LEGACY_MICROSOFT_CLIENT_ID: &str = "00000000402b5328";
const MICROSOFT_CLIENT_ID: &str = match option_env!("UROD_MICROSOFT_CLIENT_ID") {
	Some(id) => id,
	None => LEGACY_MICROSOFT_CLIENT_ID,
};
fn legacy_client_id() -> String {
	LEGACY_MICROSOFT_CLIENT_ID.into()
}
const AUTH_REPLY_URL: &str = "https://login.live.com/oauth20_desktop.srf";
const REQUESTED_SCOPE: &str = "service::user.auth.xboxlive.com::MBI_SSL";
pub const MINECRAFT_SERVICES_USER_AGENT: &str =
	"Urod Launcher (https://github.com/Yozekkk/urod-launcher)";

pub struct RequestWithDate<T> {
	pub date: Timestamp,
	pub value: T,
}

// flow steps
#[derive(Serialize, Deserialize, Clone)]
#[serde(rename_all = "PascalCase")]
pub struct DeviceToken {
	pub issue_instant: Timestamp,
	pub not_after: Timestamp,
	pub token: String,
	pub display_claims: HashMap<String, serde_json::Value>,
}

#[tracing::instrument(skip_all)]
pub async fn device_token(
	key: &DeviceTokenKey,
	current_date: Timestamp,
) -> Result<RequestWithDate<DeviceToken>, MinecraftAuthenticationError> {
	let res = send_signed_request(
		None,
		"https://device.auth.xboxlive.com/device/authenticate",
		"/device/authenticate",
		json!({
			"Properties": {
				"AuthMethod": "ProofOfPossession",
				"Id": format!("{{{}}}", key.id.to_string().to_uppercase()),
				"DeviceType": "Win32",
				"Version": "10.16.0",
				"ProofKey": {
					"kty": "EC",
					"x": key.x,
					"y": key.y,
					"crv": "P-256",
					"alg": "ES256",
					"use": "sig"
				}
			},
			"RelyingParty": "http://auth.xboxlive.com",
			"TokenType": "JWT"

		}),
		key,
		MinecraftAuthStep::GetDeviceToken,
		current_date,
	)
	.await?;

	Ok(RequestWithDate {
		date: res.current_date,
		value: res.body,
	})
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct RedirectUri {
	pub msa_oauth_redirect: String,
}

#[tracing::instrument(skip_all)]
async fn sisu_authenticate(
	token: &str,
	challenge: &str,
	key: &DeviceTokenKey,
	current_date: Timestamp,
) -> Result<(String, RequestWithDate<RedirectUri>, String), MinecraftAuthenticationError> {
	let state = generate_oauth_challenge();
	let res = send_signed_request::<RedirectUri>(
		None,
		"https://sisu.xboxlive.com/authenticate",
		"/authenticate",
		json!({
		  "AppId": MICROSOFT_CLIENT_ID,
		  "DeviceToken": token,
		  "Offers": [
			REQUESTED_SCOPE
		  ],
		  "Query": {
			"code_challenge": challenge,
			"code_challenge_method": "S256",
			"state": state,
			"prompt": "select_account"
		  },
		  "RedirectUri": AUTH_REPLY_URL,
		  "Sandbox": "RETAIL",
		  "TokenType": "code",
		  "TitleId": "1794566092",
		}),
		key,
		MinecraftAuthStep::SisuAuthenticate,
		current_date,
	)
	.await?;

	let session_id = res
		.headers
		.get("X-SessionId")
		.and_then(|x| x.to_str().ok())
		.ok_or_else(|| MinecraftAuthenticationError::NoSessionId)?
		.to_string();

	Ok((
		session_id,
		RequestWithDate {
			date: res.current_date,
			value: res.body,
		},
		state,
	))
}

#[derive(Deserialize)]
struct OAuthToken {
	// pub token_type: String,
	pub expires_in: u64,
	// pub scope: String,
	pub access_token: String,
	pub refresh_token: String,
	// pub user_id: String,
	// pub foci: String,
}

#[tracing::instrument(skip_all)]
async fn oauth_token(
	code: &str,
	verifier: &str,
) -> Result<RequestWithDate<OAuthToken>, MinecraftAuthenticationError> {
	let mut query = HashMap::new();
	query.insert("client_id", MICROSOFT_CLIENT_ID);
	query.insert("code", code);
	query.insert("code_verifier", verifier);
	query.insert("grant_type", "authorization_code");
	query.insert("redirect_uri", AUTH_REPLY_URL);
	query.insert("scope", REQUESTED_SCOPE);

	let res = auth_retry(|| {
		crate::transport::post("https://login.live.com/oauth20_token.srf")
			.header("Accept", "application/json")
			.form(&query)
			.send()
	})
	.await
	.map_err(|source| MinecraftAuthenticationError::Request {
		source,
		step: MinecraftAuthStep::GetOAuthToken,
	})?;

	let status = res.status();
	if !status.is_success() {
		return Err(MinecraftAuthenticationError::HttpStatus {
			step: MinecraftAuthStep::GetOAuthToken,
			status_code: status,
		});
	}
	let current_date = get_date_header(res.headers());
	let text = res
		.text()
		.await
		.map_err(|source| MinecraftAuthenticationError::Request {
			source,
			step: MinecraftAuthStep::GetOAuthToken,
		})?;

	let body: OAuthToken = serde_json::from_str(&text).map_err(|source| {
		MinecraftAuthenticationError::DeserializeResponse {
			source: source.into(),
			raw: safe_error_response(&text),
			step: MinecraftAuthStep::GetOAuthToken,
			status_code: status,
		}
	})?;

	expiration(current_date, body.expires_in)
		.map_err(|_| MinecraftAuthenticationError::InvalidExpiry)?;
	if body.access_token.is_empty() || body.refresh_token.is_empty() {
		return Err(MinecraftAuthenticationError::InvalidProfile);
	}
	Ok(RequestWithDate {
		date: current_date,
		value: body,
	})
}

#[tracing::instrument(skip_all)]
async fn oauth_refresh(
	refresh_token: &str,
) -> Result<RequestWithDate<OAuthToken>, MinecraftAuthenticationError> {
	let mut query = HashMap::new();
	query.insert("client_id", MICROSOFT_CLIENT_ID);
	query.insert("refresh_token", refresh_token);
	query.insert("grant_type", "refresh_token");
	query.insert("redirect_uri", AUTH_REPLY_URL);
	query.insert("scope", REQUESTED_SCOPE);

	let res = auth_retry(|| {
		crate::transport::post("https://login.live.com/oauth20_token.srf")
			.header("Accept", "application/json")
			.form(&query)
			.send()
	})
	.await
	.map_err(|source| MinecraftAuthenticationError::Request {
		source,
		step: MinecraftAuthStep::RefreshOAuthToken,
	})?;

	let status = res.status();
	if !status.is_success() {
		return Err(MinecraftAuthenticationError::HttpStatus {
			step: MinecraftAuthStep::RefreshOAuthToken,
			status_code: status,
		});
	}
	let current_date = get_date_header(res.headers());
	let text = res
		.text()
		.await
		.map_err(|source| MinecraftAuthenticationError::Request {
			source,
			step: MinecraftAuthStep::RefreshOAuthToken,
		})?;

	let body: OAuthToken = serde_json::from_str(&text).map_err(|source| {
		MinecraftAuthenticationError::DeserializeResponse {
			source: source.into(),
			raw: safe_error_response(&text),
			step: MinecraftAuthStep::RefreshOAuthToken,
			status_code: status,
		}
	})?;

	expiration(current_date, body.expires_in)
		.map_err(|_| MinecraftAuthenticationError::InvalidExpiry)?;
	if body.access_token.is_empty() || body.refresh_token.is_empty() {
		return Err(MinecraftAuthenticationError::InvalidProfile);
	}
	Ok(RequestWithDate {
		date: current_date,
		value: body,
	})
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct SisuAuthorize {
	// pub authorization_token: DeviceToken,
	// pub device_token: String,
	// pub sandbox: String,
	pub title_token: DeviceToken,
	pub user_token: DeviceToken,
	// pub web_page: String,
}

#[tracing::instrument(skip_all)]
async fn sisu_authorize(
	session_id: Option<&str>,
	access_token: &str,
	device_token: &str,
	key: &DeviceTokenKey,
	current_date: Timestamp,
) -> Result<RequestWithDate<SisuAuthorize>, MinecraftAuthenticationError> {
	let res = send_signed_request(
		None,
		"https://sisu.xboxlive.com/authorize",
		"/authorize",
		json!({
			"AccessToken": format!("t={access_token}"),
			"AppId": MICROSOFT_CLIENT_ID,
			"DeviceToken": device_token,
			"ProofKey": {
				"kty": "EC",
				"x": key.x,
				"y": key.y,
				"crv": "P-256",
				"alg": "ES256",
				"use": "sig"
			},
			"Sandbox": "RETAIL",
			"SessionId": session_id,
			"SiteName": "user.auth.xboxlive.com",
			"RelyingParty": "http://xboxlive.com",
			"UseModernGamertag": true
		}),
		key,
		MinecraftAuthStep::SisuAuthorize,
		current_date,
	)
	.await?;

	Ok(RequestWithDate {
		date: res.current_date,
		value: res.body,
	})
}

#[tracing::instrument(skip_all)]
async fn xsts_authorize(
	authorize: SisuAuthorize,
	device_token: &str,
	key: &DeviceTokenKey,
	current_date: Timestamp,
) -> Result<RequestWithDate<DeviceToken>, MinecraftAuthenticationError> {
	let res = send_signed_request(
		None,
		"https://xsts.auth.xboxlive.com/xsts/authorize",
		"/xsts/authorize",
		json!({
			"RelyingParty": "rp://api.minecraftservices.com/",
			"TokenType": "JWT",
			"Properties": {
				"SandboxId": "RETAIL",
				"UserTokens": [authorize.user_token.token],
				"DeviceToken": device_token,
				"TitleToken": authorize.title_token.token,
			},
		}),
		key,
		MinecraftAuthStep::XstsAuthorize,
		current_date,
	)
	.await?;

	Ok(RequestWithDate {
		date: res.current_date,
		value: res.body,
	})
}

#[derive(Deserialize)]
struct MinecraftToken {
	// pub username: String,
	pub access_token: String,
	// pub token_type: String,
	pub expires_in: u64,
	#[serde(skip, default = "Timestamp::now")]
	pub expires: Timestamp,
}

#[tracing::instrument(skip_all)]
async fn minecraft_token(
	token: DeviceToken,
) -> Result<MinecraftToken, MinecraftAuthenticationError> {
	let uhs = token
		.display_claims
		.get("xui")
		.and_then(|x| x.get(0))
		.and_then(|x| x.get("uhs"))
		.and_then(|x| x.as_str().map(String::from))
		.ok_or_else(|| MinecraftAuthenticationError::NoUserHash)?;

	let token = token.token;

	let res = auth_retry(|| {
		crate::transport::post("https://api.minecraftservices.com/launcher/login")
			.header("Accept", "application/json")
			.header("User-Agent", MINECRAFT_SERVICES_USER_AGENT)
			.json(&json!({
				"platform": "PC_LAUNCHER",
				"xtoken": format!("XBL3.0 x={uhs};{token}"),
			}))
			.send()
	})
	.await
	.map_err(|source| MinecraftAuthenticationError::Request {
		source,
		step: MinecraftAuthStep::MinecraftToken,
	})?;

	let status = res.status();
	if !status.is_success() {
		return Err(MinecraftAuthenticationError::HttpStatus {
			step: MinecraftAuthStep::MinecraftToken,
			status_code: status,
		});
	}
	let text = res
		.text()
		.await
		.map_err(|source| MinecraftAuthenticationError::Request {
			source,
			step: MinecraftAuthStep::MinecraftToken,
		})?;

	let mut token: MinecraftToken = serde_json::from_str(&text).map_err(|source| {
		MinecraftAuthenticationError::DeserializeResponse {
			source: source.into(),
			raw: safe_error_response(&text),
			step: MinecraftAuthStep::MinecraftToken,
			status_code: status,
		}
	})?;
	if token.access_token.is_empty() {
		return Err(MinecraftAuthenticationError::InvalidProfile);
	}
	token.expires = expiration(Timestamp::now(), token.expires_in)
		.map_err(|_| MinecraftAuthenticationError::InvalidExpiry)?;
	Ok(token)
}

mod profile;
pub use profile::*;
#[tracing::instrument(skip_all)]
async fn minecraft_profile(token: &str) -> Result<MinecraftProfile, MinecraftAuthenticationError> {
	let res = auth_retry(|| {
		crate::transport::get("https://api.minecraftservices.com/minecraft/profile")
			.header("Accept", "application/json")
			.header("User-Agent", MINECRAFT_SERVICES_USER_AGENT)
			.bearer_auth(token)
			// Profiles may be refreshed periodically in response to user actions,
			// so we want each refresh to be fast
			.timeout(std::time::Duration::from_secs(10))
			.send()
	})
	.await
	.map_err(|source| MinecraftAuthenticationError::Request {
		source,
		step: MinecraftAuthStep::MinecraftProfile,
	})?;

	let status = res.status();
	if !status.is_success() {
		return Err(MinecraftAuthenticationError::HttpStatus {
			step: MinecraftAuthStep::MinecraftProfile,
			status_code: status,
		});
	}
	let text = res
		.text()
		.await
		.map_err(|source| MinecraftAuthenticationError::Request {
			source,
			step: MinecraftAuthStep::MinecraftProfile,
		})?;

	let mut profile = serde_json::from_str::<MinecraftProfile>(&text).map_err(|source| {
		MinecraftAuthenticationError::DeserializeResponse {
			source: source.into(),
			raw: safe_error_response(&text),
			step: MinecraftAuthStep::MinecraftProfile,
			status_code: status,
		}
	})?;
	if profile.id.is_nil()
		|| !(3..=16).contains(&profile.name.len())
		|| !profile
			.name
			.bytes()
			.all(|b| b.is_ascii_alphanumeric() || b == b'_')
	{
		return Err(MinecraftAuthenticationError::InvalidProfile);
	}
	profile.fetch_time = Some(Instant::now());

	Ok(profile)
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct MinecraftEntitlements {
	items: Vec<MinecraftEntitlement>,
}
#[derive(Deserialize)]
struct MinecraftEntitlement {
	name: String,
}

#[tracing::instrument(skip_all)]
pub(crate) async fn verify_license(token: &str) -> Result<(), MinecraftAuthenticationError> {
	minecraft_entitlements(token).await.map(|_| ())
}

async fn minecraft_entitlements(
	token: &str,
) -> Result<MinecraftEntitlements, MinecraftAuthenticationError> {
	let res = auth_retry(|| {
		crate::transport::get(format!(
			"https://api.minecraftservices.com/entitlements/license?requestId={}",
			Uuid::new_v4()
		))
		.header("Accept", "application/json")
		.header("User-Agent", MINECRAFT_SERVICES_USER_AGENT)
		.bearer_auth(token)
		.send()
	})
	.await
	.map_err(|source| MinecraftAuthenticationError::Request {
		source,
		step: MinecraftAuthStep::MinecraftEntitlements,
	})?;

	let status = res.status();
	if !status.is_success() {
		return Err(MinecraftAuthenticationError::HttpStatus {
			step: MinecraftAuthStep::MinecraftEntitlements,
			status_code: status,
		});
	}
	let text = res
		.text()
		.await
		.map_err(|source| MinecraftAuthenticationError::Request {
			source,
			step: MinecraftAuthStep::MinecraftEntitlements,
		})?;

	let entitlements: MinecraftEntitlements = serde_json::from_str(&text).map_err(|source| {
		MinecraftAuthenticationError::DeserializeResponse {
			source: source.into(),
			raw: safe_error_response(&text),
			step: MinecraftAuthStep::MinecraftEntitlements,
			status_code: status,
		}
	})?;
	if !entitlements
		.items
		.iter()
		.any(|item| item.name == "game_minecraft")
	{
		return Err(MinecraftAuthenticationError::MissingEntitlement);
	}
	Ok(entitlements)
}

// auth utils
#[tracing::instrument(skip_all)]
async fn auth_retry<F>(reqwest_request: impl Fn() -> F) -> Result<reqwest::Response, reqwest::Error>
where
	F: Future<Output = Result<Response, reqwest::Error>>,
{
	const RETRY_COUNT: usize = 5; // Does command 9 times
	const RETRY_WAIT: std::time::Duration = std::time::Duration::from_millis(250);

	let mut resp = reqwest_request().await;
	for i in 0..RETRY_COUNT {
		match &resp {
			Ok(_) => {
				break;
			}
			Err(err) => {
				if err.is_connect() || err.is_timeout() {
					if i < RETRY_COUNT - 1 {
						tracing::debug!("Request failed with connect error, retrying...",);
						tokio::time::sleep(RETRY_WAIT).await;
						resp = reqwest_request().await;
					} else {
						break;
					}
				}
			}
		}
	}

	resp
}

#[tracing::instrument(skip_all)]
fn generate_oauth_challenge() -> String {
	let mut rng = rand::thread_rng();

	let bytes: Vec<u8> = (0..64).map(|_| rng.r#gen::<u8>()).collect();
	bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

#[cfg(test)]
mod tests {
	use super::*;
	fn flow() -> MinecraftLoginFlow {
		MinecraftLoginFlow {
			verifier: "private-verifier".into(),
			session_id: "private-session".into(),
			auth_request_uri: "https://login.live.com/authorize?state=expected".into(),
			state: "expected".into(),
			created: Instant::now(),
			pair: DeviceTokenPair {
				key: generate_key().expect("test key"),
				token: DeviceToken {
					issue_instant: Timestamp::now(),
					not_after: Timestamp::now(),
					token: "private-device-token".into(),
					display_claims: HashMap::new(),
				},
			},
		}
	}
	#[test]
	fn callback_requires_exact_https_origin_and_state() {
		let flow = flow();
		for input in [
			"http://login.live.com/oauth20_desktop.srf?state=expected&code=secret",
			"https://login.live.com.attacker.example/oauth20_desktop.srf?state=expected&code=secret",
			"https://login.live.com/other?state=expected&code=secret",
		] {
			assert!(
				flow.code_from_redirect(&Url::parse(input).unwrap())
					.unwrap()
					.is_none()
			);
		}
		for input in [
			"https://login.live.com/oauth20_desktop.srf?code=secret",
			"https://login.live.com/oauth20_desktop.srf?state=wrong&code=secret",
		] {
			assert!(
				flow.code_from_redirect(&Url::parse(input).unwrap())
					.is_err()
			);
		}
		assert_eq!(
			flow.code_from_redirect(
				&Url::parse(
					"https://login.live.com/oauth20_desktop.srf?state=expected&code=test-code"
				)
				.unwrap()
			)
			.unwrap()
			.as_deref(),
			Some("test-code")
		);
	}
	#[test]
	fn callback_rejects_expired_flow_duplicate_parameters_and_error() {
		let current = flow();
		for input in [
			"https://login.live.com:444/oauth20_desktop.srf?state=expected&code=a",
			"https://user@login.live.com/oauth20_desktop.srf?state=expected&code=a",
		] {
			assert!(
				current
					.code_from_redirect(&Url::parse(input).unwrap())
					.unwrap()
					.is_none()
			);
		}
		for input in [
			"https://login.live.com/oauth20_desktop.srf?state=expected&state=expected&code=a",
			"https://login.live.com/oauth20_desktop.srf?state=expected&code=a&code=b",
			"https://login.live.com/oauth20_desktop.srf?state=expected&code=",
			"https://login.live.com/oauth20_desktop.srf?state=expected&error=access_denied",
			"https://login.live.com/oauth20_desktop.srf?state=expected&code=a#secret",
		] {
			assert!(
				current
					.code_from_redirect(&Url::parse(input).unwrap())
					.is_err()
			);
		}
		let expired = flow();
		let now = expired.created + std::time::Duration::from_secs(601);
		assert!(
			expired
				.code_from_redirect_at(
					&Url::parse("https://login.live.com/oauth20_desktop.srf?state=expected&code=a")
						.unwrap(),
					now,
				)
				.is_err()
		);
	}
	#[tokio::test]
	async fn expired_flow_cannot_exchange_code_even_without_callback_parser() {
		let expired = flow();
		let now = expired.created + std::time::Duration::from_secs(601);
		let error = login_finish_at("synthetic-code", expired, now)
			.await
			.err()
			.expect("expired flow must be rejected before exchanging the code");
		assert!(error.to_string().contains("Microsoft login flow expired"));
	}

	#[test]
	fn callback_accepts_code_at_expiration_boundary() {
		let current = flow();
		let now = current.created + std::time::Duration::from_secs(600);
		let url =
			Url::parse("https://login.live.com/oauth20_desktop.srf?state=expected&code=a").unwrap();
		assert_eq!(
			current.code_from_redirect_at(&url, now).unwrap(),
			Some("a".into())
		);
	}

	#[test]
	fn json_error_variant_values_and_invalid_expirations_are_redacted() {
		let raw = r#""access-token-should-not-appear""#;
		#[derive(Debug, Deserialize)]
		enum ClosedVariant {
			Known,
		}
		let error = serde_json::from_str::<ClosedVariant>(raw).unwrap_err();
		let redacted: RedactedJsonError = error.into();
		assert!(!format!("{redacted:?} {redacted}").contains("access-token-should-not-appear"));
		assert!(expiration(Timestamp::now(), 0).is_err());
		assert!(expiration(Timestamp::now(), u64::MAX).is_err());
		assert!(expiration(Timestamp::now(), 3600).is_ok());
	}
	#[test]
	fn malformed_auth_response_cannot_expose_tokens() {
		let raw = r#"{"access_token":"access-secret","refresh_token":"refresh-secret"}"#;
		let safe = safe_error_response(raw);
		assert!(!safe.contains("access-secret"));
		assert!(!safe.contains("refresh-secret"));
		let error = MinecraftAuthenticationError::DeserializeResponse {
			step: MinecraftAuthStep::GetOAuthToken,
			raw: safe,
			source: serde_json::from_str::<String>("invalid")
				.unwrap_err()
				.into(),
			status_code: StatusCode::BAD_REQUEST,
		};
		assert!(!format!("{error:?}").contains("access-secret"));
		assert!(!format!("{error}").contains("refresh-secret"));
	}
}

mod signing;
use signing::{DeviceTokenKey, generate_key, get_date_header, send_signed_request};
