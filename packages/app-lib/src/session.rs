//! Microsoft account lifecycle and vault commit boundary.
use crate::{
	AccountProvider, Error, GameIdentity, GameSession, LoginFlow, Result, minecraft_auth, vault,
};
use serde::Serialize;
use uuid::Uuid;

/// Profile metadata safe to send through IPC; credentials never cross this boundary.
#[derive(Debug, Clone, Serialize)]
pub struct MicrosoftProfile {
	pub uuid: Uuid,
	pub nickname: String,
	pub skin_url: Option<String>,
}
impl From<minecraft_auth::MinecraftProfile> for MicrosoftProfile {
	fn from(profile: minecraft_auth::MinecraftProfile) -> Self {
		Self {
			uuid: profile.id,
			nickname: profile.name,
			skin_url: profile
				.skins
				.iter()
				.find(|skin| {
					skin.state == minecraft_auth::MinecraftCharacterExpressionState::Active
				})
				.map(|skin| skin.url.to_string()),
		}
	}
}

// A refresh token can rotate. Serialize read/refresh/write and deletion for one
// account, including calls made through different AuthEngine handles.
fn account_gate(uuid: Uuid) -> std::sync::Arc<tokio::sync::Mutex<()>> {
	use std::sync::{Arc, LazyLock, Mutex, Weak};
	static GATES: LazyLock<Mutex<std::collections::HashMap<Uuid, Weak<tokio::sync::Mutex<()>>>>> =
		LazyLock::new(|| Mutex::new(std::collections::HashMap::new()));
	let mut gates = GATES.lock().unwrap_or_else(|error| error.into_inner());
	gates.retain(|_, gate| gate.strong_count() > 0);
	if let Some(gate) = gates.get(&uuid).and_then(Weak::upgrade) {
		return gate;
	}
	let gate = Arc::new(tokio::sync::Mutex::new(()));
	gates.insert(uuid, Arc::downgrade(&gate));
	gate
}

#[derive(Default)]
pub struct AuthEngine;
impl AuthEngine {
	pub fn new() -> Self {
		Self
	}
	pub async fn begin(&self) -> Result<LoginFlow> {
		minecraft_auth::login_begin().await
	}
	pub async fn finish(&self, code: &str, flow: LoginFlow) -> Result<MicrosoftProfile> {
		let credentials = minecraft_auth::login_finish(code, flow).await?;
		let profile = credentials.offline_profile.clone();
		let gate = account_gate(profile.id);
		let _guard = gate.lock().await;
		vault::save(&profile.id.to_string(), &credentials).await?;
		Ok(profile.into())
	}
	pub async fn refresh(&self, uuid: Uuid) -> Result<MicrosoftProfile> {
		let gate = account_gate(uuid);
		let _guard = gate.lock().await;
		let mut credentials = vault::load::<minecraft_auth::Credentials>(&uuid.to_string())
			.await?
			.ok_or_else(|| {
				Error::OtherError(
					"Microsoft account credentials are absent; sign in again".to_owned(),
				)
			})?;
		if credentials.offline_profile.id != uuid {
			return Err(Error::OtherError("Minecraft profile UUID mismatch".into()));
		}
		let profile = if credentials.refresh().await? {
			credentials.offline_profile.clone()
		} else {
			credentials.profile().await?
		};
		if profile.id != uuid {
			return Err(Error::OtherError("Minecraft profile UUID mismatch".into()));
		}
		credentials.offline_profile = profile.clone();
		vault::save(&uuid.to_string(), &credentials).await?;
		Ok(profile.into())
	}
	pub async fn session(&self, uuid: Uuid) -> Result<GameSession> {
		let gate = account_gate(uuid);
		let _guard = gate.lock().await;
		let mut credentials = vault::load::<minecraft_auth::Credentials>(&uuid.to_string())
			.await?
			.ok_or_else(|| Error::OtherError("Microsoft account requires sign-in".into()))?;
		if credentials.offline_profile.id != uuid {
			return Err(Error::OtherError("Minecraft profile UUID mismatch".into()));
		}
		if credentials.refresh().await? {
			vault::save(&uuid.to_string(), &credentials).await?;
		}
		Ok(GameSession::new(
			GameIdentity {
				uuid: credentials.offline_profile.id,
				nickname: credentials.offline_profile.name.clone(),
			},
			AccountProvider::Microsoft,
			std::mem::take(&mut credentials.access_token),
		))
	}
	/// Skin mutations require a currently verified Minecraft entitlement.
	pub async fn licensed_session(&self, uuid: Uuid) -> Result<GameSession> {
		let session = self.session(uuid).await?;
		minecraft_auth::verify_license(session.token()).await?;
		Ok(session)
	}
	pub async fn remove(&self, uuid: Uuid) -> Result<()> {
		let gate = account_gate(uuid);
		let _guard = gate.lock().await;
		vault::remove(&uuid.to_string()).await
	}
}
