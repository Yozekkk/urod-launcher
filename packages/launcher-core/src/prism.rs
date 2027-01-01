//! Description of an instance exported by Prism Launcher or MultiMC.
use crate::{Error, Loader, Result};
use std::io::{Read, Seek};

const MAX_DESCRIPTION: u64 = 1024 * 1024;

#[derive(Debug, PartialEq)]
pub(crate) struct PrismPack {
	pub name: String,
	pub minecraft: String,
	pub loader: Loader,
	pub loader_version: Option<String>,
	pub memory_mb: Option<u32>,
	/// Folder of the archive with the game files, ending with `/`.
	pub game_folder: String,
}
#[derive(serde::Deserialize)]
struct Components {
	components: Vec<Component>,
}
#[derive(serde::Deserialize)]
struct Component {
	uid: String,
	version: Option<String>,
}

/// Returns `None` when the archive is not an exported Prism or MultiMC instance.
pub(crate) fn read<R: Read + Seek>(archive: &mut zip::ZipArchive<R>) -> Result<Option<PrismPack>> {
	// The files lie in the root of the archive or in one folder named after the instance.
	let Some(root) = archive.file_names().flatten().find_map(|name| {
		let root = name.strip_suffix("mmc-pack.json")?;
		(root.matches('/').count() == usize::from(!root.is_empty()) && !root.starts_with('/'))
			.then(|| root.to_owned())
	}) else {
		return Ok(None);
	};
	let components: Components =
		serde_json::from_str(&text(archive, &format!("{root}mmc-pack.json"))?)?;
	let config = text(archive, &format!("{root}instance.cfg")).unwrap_or_default();
	let option = |key: &str| {
		config.lines().find_map(|line| {
			let (name, value) = line.split_once('=')?;
			(name.trim() == key).then(|| value.trim().trim_matches('"'))
		})
	};
	let mut minecraft = None;
	let mut loader = None;
	for component in components.components {
		let kind = match component.uid.as_str() {
			"net.minecraft" => {
				minecraft = component.version;
				continue;
			}
			"net.fabricmc.fabric-loader" => Loader::Fabric,
			"org.quiltmc.quilt-loader" => Loader::Quilt,
			"net.minecraftforge" => Loader::Forge,
			"net.neoforged" => Loader::Neoforge,
			// LWJGL, mappings and similar parts are chosen by the launcher itself.
			_ => continue,
		};
		if loader.replace((kind, component.version)).is_some() {
			return Err(Error::Invalid(
				"в сборке указано несколько загрузчиков".into(),
			));
		}
	}
	let minecraft =
		minecraft.ok_or_else(|| Error::Invalid("в сборке не указана версия Minecraft".into()))?;
	let (loader, loader_version) = loader.unwrap_or((Loader::Vanilla, None));
	let folder = [".minecraft/", "minecraft/"]
		.into_iter()
		.map(|folder| format!("{root}{folder}"))
		.find(|folder| {
			archive
				.file_names()
				.flatten()
				.any(|name| name.starts_with(folder.as_str()))
		})
		.unwrap_or_else(|| format!("{root}.minecraft/"));
	Ok(Some(PrismPack {
		name: option("name")
			.filter(|name| !name.is_empty())
			.unwrap_or(root.trim_end_matches('/'))
			.to_owned(),
		minecraft,
		loader,
		loader_version,
		memory_mb: (option("OverrideMemory") == Some("true"))
			.then(|| option("MaxMemAlloc")?.parse().ok())
			.flatten(),
		game_folder: folder,
	}))
}
fn text<R: Read + Seek>(archive: &mut zip::ZipArchive<R>, name: &str) -> Result<String> {
	let mut bytes = Vec::new();
	archive
		.by_name(name)?
		.take(MAX_DESCRIPTION + 1)
		.read_to_end(&mut bytes)?;
	if bytes.len() as u64 > MAX_DESCRIPTION {
		return Err(Error::Invalid("описание сборки слишком большое".into()));
	}
	Ok(String::from_utf8_lossy(&bytes).into_owned())
}

#[cfg(test)]
mod tests {
	use super::*;
	use std::io::{Cursor, Write};

	fn archive(files: &[(&str, &str)]) -> zip::ZipArchive<Cursor<Vec<u8>>> {
		let mut writer = zip::ZipWriter::new(Cursor::new(Vec::new()));
		for (name, body) in files {
			writer
				.start_file(*name, zip::write::SimpleFileOptions::default())
				.unwrap();
			writer.write_all(body.as_bytes()).unwrap();
		}
		zip::ZipArchive::new(writer.finish().unwrap()).unwrap()
	}
	const PACK: &str = r#"{"formatVersion":1,"components":[{"uid":"org.lwjgl3","version":"3.3.3"},{"uid":"net.minecraft","version":"1.21.1"},{"uid":"net.fabricmc.intermediary","version":"1.21.1"},{"uid":"net.fabricmc.fabric-loader","version":"0.16.5"}]}"#;

	#[test]
	fn reads_versions_name_and_memory() {
		let pack = read(&mut archive(&[
			("My pack/mmc-pack.json", PACK),
			(
				"My pack/instance.cfg",
				"[General]\nname=Моя сборка\nOverrideMemory=true\nMaxMemAlloc=6144\n",
			),
			("My pack/minecraft/options.txt", "fov:0"),
		]))
		.unwrap()
		.unwrap();
		assert_eq!(
			pack,
			PrismPack {
				name: "Моя сборка".into(),
				minecraft: "1.21.1".into(),
				loader: Loader::Fabric,
				loader_version: Some("0.16.5".into()),
				memory_mb: Some(6144),
				game_folder: "My pack/minecraft/".into(),
			}
		);
	}
	#[test]
	fn other_archives_are_left_to_the_modrinth_importer() {
		assert!(
			read(&mut archive(&[("modrinth.index.json", "{}")]))
				.unwrap()
				.is_none()
		);
		assert!(
			read(&mut archive(&[("a/b/mmc-pack.json", PACK)]))
				.unwrap()
				.is_none()
		);
	}
}
