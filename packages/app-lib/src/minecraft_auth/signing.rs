//! Xbox proof keys and signed HTTP request envelopes.
use super::{MinecraftAuthStep, MinecraftAuthenticationError, auth_retry, safe_error_response};
use base64::{
	Engine,
	prelude::{BASE64_STANDARD, BASE64_URL_SAFE_NO_PAD},
};
use jiff::Timestamp;
use p256::ecdsa::{Signature, SigningKey, VerifyingKey, signature::Signer};
use p256::elliptic_curve::Generate;
use reqwest::header::HeaderMap;
use serde::de::DeserializeOwned;
use uuid::Uuid;

pub struct DeviceTokenKey {
	pub id: Uuid,
	pub key: SigningKey,
	pub x: String,
	pub y: String,
}

#[tracing::instrument(skip_all)]
pub(super) fn generate_key() -> Result<DeviceTokenKey, MinecraftAuthenticationError> {
	let uuid = Uuid::new_v4();

	let signing_key =
		SigningKey::try_generate().map_err(|_| MinecraftAuthenticationError::ReadingPublicKey)?;
	let public_key = VerifyingKey::from(&signing_key);

	let encoded_point = public_key.to_sec1_point(false);

	Ok(DeviceTokenKey {
		id: uuid,
		key: signing_key,
		x: BASE64_URL_SAFE_NO_PAD.encode(
			encoded_point
				.x()
				.ok_or_else(|| MinecraftAuthenticationError::ReadingPublicKey)?,
		),
		y: BASE64_URL_SAFE_NO_PAD.encode(
			encoded_point
				.y()
				.ok_or_else(|| MinecraftAuthenticationError::ReadingPublicKey)?,
		),
	})
}

pub(super) struct SignedRequestResponse<T> {
	pub headers: HeaderMap,
	pub current_date: Timestamp,
	pub body: T,
}

#[tracing::instrument(skip_all)]
pub(super) async fn send_signed_request<T: DeserializeOwned>(
	authorization: Option<&str>,
	url: &str,
	url_path: &str,
	raw_body: serde_json::Value,
	key: &DeviceTokenKey,
	step: MinecraftAuthStep,
	current_date: Timestamp,
) -> Result<SignedRequestResponse<T>, MinecraftAuthenticationError> {
	let auth = authorization.map_or(Vec::new(), |v| v.as_bytes().to_vec());

	let body = serde_json::to_vec(&raw_body).map_err(|source| {
		MinecraftAuthenticationError::SerializeBody {
			source: source.into(),
			step,
		}
	})?;
	let time = windows_timestamp(current_date)?;

	let mut buffer = Vec::new();
	buffer.extend_from_slice(&1_u32.to_be_bytes()[..]);
	buffer.push(0_u8);
	buffer.extend_from_slice(&time.to_be_bytes()[..]);
	buffer.push(0_u8);
	buffer.extend_from_slice("POST".as_bytes());
	buffer.push(0_u8);
	buffer.extend_from_slice(url_path.as_bytes());
	buffer.push(0_u8);
	buffer.extend_from_slice(&auth);
	buffer.push(0_u8);
	buffer.extend_from_slice(&body);
	buffer.push(0_u8);

	let ecdsa_sig: Signature = key.key.sign(&buffer);

	let mut sig_buffer = Vec::new();
	sig_buffer.extend_from_slice(&1_i32.to_be_bytes()[..]);
	sig_buffer.extend_from_slice(&time.to_be_bytes()[..]);
	sig_buffer.extend_from_slice(&ecdsa_sig.r().to_bytes());
	sig_buffer.extend_from_slice(&ecdsa_sig.s().to_bytes());

	let signature = BASE64_STANDARD.encode(&sig_buffer);

	let res = auth_retry(|| {
		let mut request = crate::transport::post(url)
			.header("Content-Type", "application/json; charset=utf-8")
			.header("Accept", "application/json")
			.header("Signature", &signature);

		if url != "https://sisu.xboxlive.com/authorize" {
			request = request.header("x-xbl-contract-version", "1");
		}

		if let Some(auth) = authorization {
			request = request.header("Authorization", auth);
		}

		request.body(body.clone()).send()
	})
	.await
	.map_err(|source| MinecraftAuthenticationError::Request { source, step })?;

	let status = res.status();
	if !status.is_success() {
		return Err(MinecraftAuthenticationError::HttpStatus {
			step,
			status_code: status,
		});
	}
	let headers = res.headers().clone();

	let current_date = get_date_header(&headers);

	let body = res
		.text()
		.await
		.map_err(|source| MinecraftAuthenticationError::Request { source, step })?;

	let body = serde_json::from_str(&body).map_err(|source| {
		MinecraftAuthenticationError::DeserializeResponse {
			source: source.into(),
			raw: safe_error_response(&body),
			step,
			status_code: status,
		}
	})?;
	Ok(SignedRequestResponse {
		headers,
		current_date,
		body,
	})
}

#[tracing::instrument(skip_all)]
pub(super) fn get_date_header(headers: &HeaderMap) -> Timestamp {
	headers
		.get(reqwest::header::DATE)
		.and_then(|x| x.to_str().ok())
		.and_then(|x| {
			jiff::fmt::rfc2822::DateTimeParser::new()
				.parse_timestamp(x)
				.ok()
		})
		.unwrap_or_else(Timestamp::now)
}

fn windows_timestamp(date: Timestamp) -> Result<u64, MinecraftAuthenticationError> {
	date.as_second()
		.checked_add(11_644_473_600)
		.and_then(|seconds| u64::try_from(seconds).ok())
		.and_then(|seconds| seconds.checked_mul(10_000_000))
		.ok_or(MinecraftAuthenticationError::InvalidExpiry)
}

#[cfg(test)]
mod tests {
	use super::*;
	#[test]
	fn signed_timestamp_is_checked_before_encoding() {
		assert_eq!(
			windows_timestamp("1970-01-01T00:00:00Z".parse().unwrap()).unwrap(),
			116_444_736_000_000_000
		);
		assert_eq!(
			windows_timestamp("1601-01-01T00:00:00Z".parse().unwrap()).unwrap(),
			0
		);
		assert!(windows_timestamp("1600-12-31T23:59:59Z".parse().unwrap()).is_err());
	}
}
