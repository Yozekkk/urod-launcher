//! Urod's isolated reuse of the Modrinth App Microsoft/Xbox/Minecraft pipeline.
mod ely_auth;
mod minecraft_auth;
mod models;
mod transport;
mod vault;
pub use ely_auth::{ElyAuthEngine, ElyAuthError, ElyOAuthConfig, ElyOAuthFlow, ElyProfile};
pub use models::*;
#[cfg(test)]
mod auth_tests;

pub use minecraft_auth::{
	MinecraftAuthStep as AuthStep, MinecraftAuthenticationError as AuthenticationError,
	MinecraftLoginFlow as LoginFlow,
};
use std::sync::LazyLock;

pub(crate) static HTTP_CLIENT: LazyLock<reqwest::Client> = LazyLock::new(|| {
	reqwest::Client::builder()
		.https_only(true)
		.redirect(reqwest::redirect::Policy::none())
		.connect_timeout(std::time::Duration::from_secs(15))
		.timeout(std::time::Duration::from_secs(30))
		.user_agent("Urod Launcher (https://github.com/Yozekkk/urod-launcher)")
		.build()
		.expect("static HTTPS client configuration is valid")
});

#[derive(thiserror::Error, Debug)]
pub enum Error {
	#[error(transparent)]
	Authentication(#[from] minecraft_auth::MinecraftAuthenticationError),
	#[error("secure credential storage is unavailable: {0}")]
	Vault(#[from] keyring::Error),
	#[error("credential storage contains invalid data")]
	Data(minecraft_auth::RedactedJsonError),
	#[error("secure credential storage task failed")]
	Task(#[from] tokio::task::JoinError),
	#[error("stored Xbox device key is invalid")]
	Key(#[from] p256::pkcs8::Error),
	#[error("{0}")]
	OtherError(String),
}
impl From<serde_json::Error> for Error {
	fn from(error: serde_json::Error) -> Self {
		Self::Data(error.into())
	}
}

pub type Result<T> = std::result::Result<T, Error>;

mod session;
pub use session::{AuthEngine, MicrosoftProfile};
