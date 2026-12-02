//! Authentication errors expose stage/status, never raw response values.
use reqwest::StatusCode;
use serde::Deserialize;

#[derive(Debug, Clone, Copy)]
pub enum MinecraftAuthStep {
	GetDeviceToken,
	SisuAuthenticate,
	GetOAuthToken,
	RefreshOAuthToken,
	SisuAuthorize,
	XstsAuthorize,
	MinecraftToken,
	MinecraftEntitlements,
	MinecraftProfile,
}

/// Serde errors may include response string values; expose only location metadata.
pub struct RedactedJsonError {
	line: usize,
	column: usize,
}
impl From<serde_json::Error> for RedactedJsonError {
	fn from(error: serde_json::Error) -> Self {
		Self {
			line: error.line(),
			column: error.column(),
		}
	}
}
impl std::fmt::Display for RedactedJsonError {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		write!(
			f,
			"invalid authentication JSON at line {}, column {}",
			self.line, self.column
		)
	}
}
impl std::fmt::Debug for RedactedJsonError {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		std::fmt::Display::fmt(self, f)
	}
}
impl std::error::Error for RedactedJsonError {}

#[derive(thiserror::Error, Debug)]
pub enum MinecraftAuthenticationError {
	#[error("Error reading public key during generation")]
	ReadingPublicKey,
	#[error("Failed to serialize private key to PEM: {0}")]
	PEMSerialize(#[from] p256::pkcs8::Error),
	#[error("Failed to serialize body to JSON during step {step:?}: {source}")]
	SerializeBody {
		step: MinecraftAuthStep,
		#[source]
		source: RedactedJsonError,
	},
	#[error(
		"Failed to deserialize response to JSON during step {step:?}: {source}. Status Code: {status_code}"
	)]
	DeserializeResponse {
		step: MinecraftAuthStep,
		raw: String,
		#[source]
		source: RedactedJsonError,
		status_code: StatusCode,
	},
	#[error("Request failed during step {step:?}: {source}")]
	Request {
		step: MinecraftAuthStep,
		#[source]
		source: reqwest::Error,
	},
	#[error("authentication request failed at {step:?} (HTTP {status_code})")]
	HttpStatus {
		step: MinecraftAuthStep,
		status_code: StatusCode,
	},
	#[error("Error reading XBOX Session ID header")]
	NoSessionId,
	#[error("Minecraft profile is invalid")]
	InvalidProfile,
	#[error("authentication token expiry is invalid")]
	InvalidExpiry,
	#[error("Error reading user hash")]
	NoUserHash,
	#[error("Minecraft Java play entitlement is absent")]
	MissingEntitlement,
}

#[derive(Deserialize)]
pub(super) struct OAuthErrorResponse {
	pub(super) error: String,
}
