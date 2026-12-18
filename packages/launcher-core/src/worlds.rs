//! Read-only list of singleplayer worlds. The returned fields follow `api/worlds.rs` of Modrinth
//! App; the bounded NBT reader is UrodLauncher's own, so no NBT dependency is needed.
use crate::{Engine, Error, Result, files::unsafe_link};
use base64::{Engine as _, prelude::BASE64_STANDARD};
use serde::Serialize;
use std::{
	io::Read,
	path::{Path, PathBuf},
};

const MAX_WORLDS: usize = 500;
const MAX_LEVEL_BYTES: u64 = 4 * 1024 * 1024;
const MAX_NBT_BYTES: u64 = 32 * 1024 * 1024;
const MAX_ICON_BYTES: u64 = 512 * 1024;
const MAX_NBT_DEPTH: usize = 64;
/// Counting a huge world stops here and its size is reported as unknown.
const MAX_SIZED_FILES: usize = 50_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum GameMode {
	Survival,
	Creative,
	Adventure,
	Spectator,
}

#[derive(Clone, Debug, Serialize)]
pub struct World {
	pub folder: String,
	pub name: String,
	/// Unix seconds.
	pub last_played: Option<i64>,
	pub size_bytes: Option<u64>,
	pub icon: Option<String>,
	pub mode: Option<GameMode>,
	pub hardcore: bool,
	pub version: Option<String>,
}

#[derive(Debug, Default, PartialEq)]
struct Level {
	name: Option<String>,
	last_played: Option<i64>,
	mode: Option<GameMode>,
	hardcore: bool,
	version: Option<String>,
}

impl Engine {
	pub async fn worlds(&self, instance_id: &str) -> Result<Vec<World>> {
		let saves = PathBuf::from(self.instance(instance_id).await?.directory).join("saves");
		tokio::task::spawn_blocking(move || list(&saves))
			.await
			.map_err(|_| Error::Invalid("world list was interrupted".into()))?
	}
	/// Resolves a world folder for opening; only direct, unlinked children of `saves` qualify.
	pub async fn world_directory(&self, instance_id: &str, folder: &str) -> Result<PathBuf> {
		let saves = PathBuf::from(self.instance(instance_id).await?.directory).join("saves");
		let mut parts = Path::new(folder).components();
		let direct = matches!(parts.next(), Some(std::path::Component::Normal(part)) if part == folder)
			&& parts.next().is_none();
		let path = saves.join(folder);
		if !direct || unsafe_link(&saves) || unsafe_link(&path) || !path.is_dir() {
			return Err(Error::Invalid("world not found".into()));
		}
		Ok(path)
	}
}

fn list(saves: &Path) -> Result<Vec<World>> {
	if unsafe_link(saves) {
		return Err(Error::Invalid("linked saves directory".into()));
	}
	let entries = match std::fs::read_dir(saves) {
		Ok(entries) => entries,
		Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
		Err(error) => return Err(error.into()),
	};
	let mut worlds = Vec::new();
	for entry in entries.flatten() {
		let path = entry.path();
		let level_path = path.join("level.dat");
		if unsafe_link(&path) || unsafe_link(&level_path) || !level_path.is_file() {
			continue;
		}
		let folder = entry.file_name().to_string_lossy().into_owned();
		// A damaged level.dat must not hide the world: its folder can still be opened.
		let level = read_level(&level_path).unwrap_or_default();
		worlds.push(World {
			name: level
				.name
				.filter(|name| !name.trim().is_empty())
				.unwrap_or_else(|| folder.clone()),
			folder,
			last_played: level.last_played.or_else(|| modified(&level_path)),
			size_bytes: size(&path),
			icon: icon(&path.join("icon.png")),
			mode: level.mode,
			hardcore: level.hardcore,
			version: level.version,
		});
		if worlds.len() == MAX_WORLDS {
			break;
		}
	}
	worlds.sort_by(|a, b| {
		b.last_played
			.cmp(&a.last_played)
			.then_with(|| a.folder.cmp(&b.folder))
	});
	Ok(worlds)
}

fn modified(path: &Path) -> Option<i64> {
	let elapsed = std::fs::metadata(path)
		.ok()?
		.modified()
		.ok()?
		.duration_since(std::time::UNIX_EPOCH)
		.ok()?;
	i64::try_from(elapsed.as_secs()).ok()
}

fn size(world: &Path) -> Option<u64> {
	let mut pending = vec![world.to_path_buf()];
	let mut total = 0_u64;
	let mut files = 0;
	while let Some(directory) = pending.pop() {
		for entry in std::fs::read_dir(directory).ok()?.flatten() {
			let Ok(metadata) = entry.metadata() else {
				continue;
			};
			if metadata.is_dir() {
				if !unsafe_link(&entry.path()) {
					pending.push(entry.path());
				}
			} else if metadata.is_file() {
				total = total.saturating_add(metadata.len());
			}
			files += 1;
			if files > MAX_SIZED_FILES {
				return None;
			}
		}
	}
	Some(total)
}

fn icon(path: &Path) -> Option<String> {
	let metadata = std::fs::symlink_metadata(path).ok()?;
	if unsafe_link(path) || !metadata.is_file() || metadata.len() > MAX_ICON_BYTES {
		return None;
	}
	let bytes = std::fs::read(path).ok()?;
	bytes
		.starts_with(b"\x89PNG\r\n\x1a\n")
		.then(|| format!("data:image/png;base64,{}", BASE64_STANDARD.encode(bytes)))
}

fn read_level(path: &Path) -> Option<Level> {
	let file = std::fs::File::open(path).ok()?;
	if file.metadata().ok()?.len() > MAX_LEVEL_BYTES {
		return None;
	}
	let mut bytes = Vec::new();
	flate2::read::GzDecoder::new(file)
		.take(MAX_NBT_BYTES)
		.read_to_end(&mut bytes)
		.ok()?;
	parse_level(&bytes)
}

fn parse_level(bytes: &[u8]) -> Option<Level> {
	let mut nbt = Nbt(bytes);
	if nbt.byte()? != COMPOUND {
		return None;
	}
	nbt.string()?;
	let mut level = Level::default();
	nbt.level(Scope::Root, &mut level)?;
	Some(level)
}

const BYTE: u8 = 1;
const INT: u8 = 3;
const LONG: u8 = 4;
const STRING: u8 = 8;
const COMPOUND: u8 = 10;

#[derive(Clone, Copy)]
enum Scope {
	Root,
	Data,
	Version,
	Difficulty,
}

/// Cursor over uncompressed big-endian NBT. Every read is bounds-checked.
struct Nbt<'a>(&'a [u8]);
impl<'a> Nbt<'a> {
	fn bytes(&mut self, count: usize) -> Option<&'a [u8]> {
		let (head, tail) = self.0.split_at_checked(count)?;
		self.0 = tail;
		Some(head)
	}
	fn byte(&mut self) -> Option<u8> {
		Some(self.bytes(1)?[0])
	}
	fn int(&mut self) -> Option<i32> {
		Some(i32::from_be_bytes(self.bytes(4)?.try_into().ok()?))
	}
	fn length(&mut self) -> Option<usize> {
		usize::try_from(self.int()?).ok()
	}
	fn string(&mut self) -> Option<String> {
		let length = u16::from_be_bytes(self.bytes(2)?.try_into().ok()?);
		Some(String::from_utf8_lossy(self.bytes(length.into())?).into_owned())
	}
	fn level(&mut self, scope: Scope, level: &mut Level) -> Option<()> {
		loop {
			let tag = self.byte()?;
			if tag == 0 {
				return Some(());
			}
			let name = self.string()?;
			match (scope, name.as_str(), tag) {
				(Scope::Root, "Data", COMPOUND) => self.level(Scope::Data, level)?,
				(Scope::Data, "Version", COMPOUND) => self.level(Scope::Version, level)?,
				(Scope::Data, "difficulty_settings", COMPOUND) => {
					self.level(Scope::Difficulty, level)?;
				}
				(Scope::Data, "LevelName", STRING) => level.name = Some(self.string()?),
				(Scope::Data, "LastPlayed", LONG) => {
					let milliseconds = i64::from_be_bytes(self.bytes(8)?.try_into().ok()?);
					level.last_played = (milliseconds > 0).then_some(milliseconds / 1000);
				}
				(Scope::Data, "GameType", INT) => {
					level.mode = match self.int()? {
						0 => Some(GameMode::Survival),
						1 => Some(GameMode::Creative),
						2 => Some(GameMode::Adventure),
						3 => Some(GameMode::Spectator),
						_ => None,
					};
				}
				(Scope::Data | Scope::Difficulty, "hardcore", BYTE) => {
					level.hardcore = self.byte()? != 0;
				}
				(Scope::Version, "Name", STRING) => level.version = Some(self.string()?),
				_ => self.skip(tag, 0)?,
			}
		}
	}
	fn skip(&mut self, tag: u8, depth: usize) -> Option<()> {
		if depth > MAX_NBT_DEPTH {
			return None;
		}
		let fixed = match tag {
			BYTE => 1,
			2 => 2,
			INT | 5 => 4,
			LONG | 6 => 8,
			7 => self.length()?,
			STRING => u16::from_be_bytes(self.bytes(2)?.try_into().ok()?).into(),
			9 => {
				let item = self.byte()?;
				let count = self.length()?;
				if item == 0 {
					return Some(());
				}
				for _ in 0..count {
					self.skip(item, depth + 1)?;
				}
				return Some(());
			}
			COMPOUND => loop {
				let item = self.byte()?;
				if item == 0 {
					return Some(());
				}
				self.string()?;
				self.skip(item, depth + 1)?;
			},
			11 => self.length()?.checked_mul(4)?,
			12 => self.length()?.checked_mul(8)?,
			_ => return None,
		};
		self.bytes(fixed)?;
		Some(())
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use std::io::Write;

	fn tag(out: &mut Vec<u8>, kind: u8, name: &str) {
		out.push(kind);
		text(out, name);
	}
	fn text(out: &mut Vec<u8>, value: &str) {
		out.extend(u16::try_from(value.len()).unwrap().to_be_bytes());
		out.extend(value.as_bytes());
	}
	fn level() -> Vec<u8> {
		let mut out = Vec::new();
		tag(&mut out, COMPOUND, "");
		tag(&mut out, COMPOUND, "Data");
		// Unknown values of every shape are skipped.
		tag(&mut out, 9, "ServerBrands");
		out.push(STRING);
		out.extend(2_i32.to_be_bytes());
		text(&mut out, "vanilla");
		text(&mut out, "fabric");
		tag(&mut out, 12, "Longs");
		out.extend(1_i32.to_be_bytes());
		out.extend([0; 8]);
		tag(&mut out, COMPOUND, "Player");
		tag(&mut out, STRING, "LevelName");
		text(&mut out, "не имя мира");
		out.push(0);
		tag(&mut out, STRING, "LevelName");
		text(&mut out, "Мой мир");
		tag(&mut out, LONG, "LastPlayed");
		out.extend(1_700_000_000_123_i64.to_be_bytes());
		tag(&mut out, INT, "GameType");
		out.extend(1_i32.to_be_bytes());
		tag(&mut out, BYTE, "hardcore");
		out.push(1);
		tag(&mut out, COMPOUND, "Version");
		tag(&mut out, STRING, "Name");
		text(&mut out, "1.21.11");
		out.extend([0, 0, 0]);
		out
	}
	fn gzip(bytes: &[u8]) -> Vec<u8> {
		let mut encoder = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
		encoder.write_all(bytes).unwrap();
		encoder.finish().unwrap()
	}

	#[test]
	fn reads_level_fields_and_rejects_damaged_data() {
		let bytes = level();
		assert_eq!(
			parse_level(&bytes),
			Some(Level {
				name: Some("Мой мир".into()),
				last_played: Some(1_700_000_000),
				mode: Some(GameMode::Creative),
				hardcore: true,
				version: Some("1.21.11".into()),
			})
		);
		for end in 0..bytes.len() {
			assert_eq!(parse_level(&bytes[..end]), None);
		}
		let mut nested = vec![COMPOUND, 0, 0];
		for _ in 0..1000 {
			nested.extend([COMPOUND, 0, 0]);
		}
		assert_eq!(parse_level(&nested), None);
	}

	#[test]
	fn lists_worlds_newest_first_and_keeps_damaged_ones() {
		let root = tempfile::tempdir().unwrap();
		let saves = root.path().join("saves");
		assert!(list(&saves).unwrap().is_empty());
		for name in ["Первый", "damaged", "not-a-world"] {
			std::fs::create_dir_all(saves.join(name).join("region")).unwrap();
		}
		let data = gzip(&level());
		std::fs::write(saves.join("Первый/level.dat"), &data).unwrap();
		std::fs::write(saves.join("Первый/region/r.0.0.mca"), [0; 100]).unwrap();
		std::fs::write(saves.join("damaged/level.dat"), b"broken").unwrap();
		let worlds = list(&saves).unwrap();
		assert_eq!(worlds.len(), 2);
		// The damaged world falls back to its folder name and the file time.
		assert_eq!(worlds[0].name, "damaged");
		assert!(worlds[0].last_played.is_some());
		assert_eq!(worlds[1].name, "Мой мир");
		assert_eq!(worlds[1].folder, "Первый");
		assert_eq!(worlds[1].size_bytes, Some(data.len() as u64 + 100));
	}
}
