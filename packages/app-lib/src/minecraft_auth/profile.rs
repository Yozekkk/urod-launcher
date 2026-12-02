//! Minecraft profile wire models and skin/cape accessors.
use crate::Error;
use heck::ToTitleCase;
use serde::{Deserialize, Deserializer, Serialize};
use std::{borrow::Cow, sync::Arc, time::Instant};
use url::Url;
use uuid::Uuid;

#[derive(Deserialize, Serialize, Debug, Copy, Clone, PartialEq, Eq)]
#[serde(rename_all = "UPPERCASE")]
pub enum MinecraftSkinVariant {
	/// The classic player model, with arms that are 4 pixels wide.
	Classic,
	/// The slim player model, with arms that are 3 pixels wide.
	Slim,
	/// The player model is unknown.
	#[serde(other)]
	Unknown, // Defensive handling of unexpected Mojang API return values to
	         // prevent breaking the entire profile parsing
}

#[derive(Deserialize, Serialize, Debug, Copy, Clone, PartialEq, Eq)]
#[serde(rename_all = "UPPERCASE")]
pub enum MinecraftCharacterExpressionState {
	/// This expression is selected for being displayed ingame.
	///
	/// At the moment, at most one expression can be selected at a time.
	Active,
	/// This expression is not selected for being displayed ingame.
	Inactive,
	/// The expression selection status is unknown.
	#[serde(other)]
	Unknown, // Defensive handling of unexpected Mojang API return values to
	         // prevent breaking the entire profile parsing
}

#[derive(Deserialize, Serialize, Debug, Clone)]
pub struct MinecraftSkin {
	/// The UUID of this skin object.
	///
	/// As of 2025-04-08, in the production Mojang profile endpoint this UUID
	/// changes every time the player changes their skin, even if the skin
	/// texture is the same as before.
	pub id: Uuid,
	/// The selection state of the skin.
	///
	/// As of 2025-04-08, in the production Mojang profile endpoint this
	/// is always `ACTIVE`, as only a single skin representing the current
	/// skin is returned.
	pub state: MinecraftCharacterExpressionState,
	/// The URL to the skin texture.
	///
	/// As of 2025-04-08, in the production Mojang profile endpoint the file
	/// name for this URL is a hash of the skin texture, so that different
	/// players using the same skin texture will share a texture URL.
	pub url: Arc<Url>,
	/// A hash of the skin texture.
	///
	/// As of 2025-04-08, in the production Mojang profile endpoint this
	/// is always set and the same as the file name of the skin texture URL.
	#[serde(
        default, // Defensive handling of unexpected Mojang API return values to
                 // prevent breaking the entire profile parsing
        rename = "textureKey"
    )]
	pub texture_key: Option<Arc<str>>,
	/// The player model variant this skin is for.
	pub variant: MinecraftSkinVariant,
	/// User-friendly name for the skin.
	///
	/// As of 2025-04-08, in the production Mojang profile endpoint this is
	/// only set if the player has not set a custom skin, and this skin object
	/// is therefore the default skin for the player's UUID.
	#[serde(
		default,
		rename = "alias",
		deserialize_with = "normalize_skin_alias_case"
	)]
	pub name: Option<String>,
}

impl MinecraftSkin {
	/// Robustly computes the texture key for this skin, falling back to its
	/// URL file name and finally to the skin UUID when necessary.
	pub fn texture_key(&self) -> Arc<str> {
		self.texture_key.as_ref().cloned().unwrap_or_else(|| {
			self.url
				.path_segments()
				.and_then(|mut path_segments| path_segments.next_back().map(String::from))
				.unwrap_or_else(|| self.id.as_simple().to_string())
				.into()
		})
	}
}

fn normalize_skin_alias_case<'de, D: Deserializer<'de>>(
	deserializer: D,
) -> Result<Option<String>, D::Error> {
	// Skin aliases have been spotted to be returned in all caps, so make sure
	// they are normalized to a prettier title case
	Ok(<Option<Cow<'_, str>>>::deserialize(deserializer)?.map(|alias| alias.to_title_case()))
}

#[derive(Deserialize, Serialize, Debug, Clone)]
pub struct MinecraftCape {
	/// The UUID of the cape.
	pub id: Uuid,
	/// The selection state of the cape.
	pub state: MinecraftCharacterExpressionState,
	/// The URL to the cape texture.
	pub url: Arc<Url>,
	/// The user-friendly name for the cape.
	#[serde(rename = "alias")]
	pub name: Arc<str>,
}

#[derive(Deserialize, Serialize, Debug, Default, Clone)]
pub struct MinecraftProfile {
	/// The UUID of the player.
	#[serde(default)]
	pub id: Uuid,
	/// The username of the player.
	pub name: String,
	/// The skins the player is known to have.
	///
	/// As of 2025-04-08, in the production Mojang profile endpoint every
	/// player has a single skin.
	pub skins: Vec<MinecraftSkin>,
	/// The capes the player is known to have.
	pub capes: Vec<MinecraftCape>,
	/// The instant when the profile was fetched. See also [Self::is_fresh].
	#[serde(skip)]
	pub fetch_time: Option<Instant>,
}

impl MinecraftProfile {
	/// Returns the currently selected skin for this profile.
	pub fn current_skin(&self) -> crate::Result<&MinecraftSkin> {
		self.skins
			.iter()
			.find(|skin| skin.state == MinecraftCharacterExpressionState::Active)
			// There should always be one active skin, even when the player uses their default skin
			.ok_or_else(|| Error::OtherError("No active skin found".into()))
	}

	/// Returns the currently selected cape for this profile.
	pub fn current_cape(&self) -> Option<&MinecraftCape> {
		self.capes
			.iter()
			.find(|cape| cape.state == MinecraftCharacterExpressionState::Active)
	}
}
