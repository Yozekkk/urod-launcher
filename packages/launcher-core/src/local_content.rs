//! Mods, resource packs and shaders that come from the player's own files.
use crate::{
	Engine, Error, InstalledContent, Loader, Operation, Result,
	files::{Change, contained, unsafe_link},
};
use std::{
	collections::HashSet,
	path::{Path, PathBuf},
};

const MAX_FILE_BYTES: u64 = 2 * 1024 * 1024 * 1024;
const MAX_FILES: usize = 200;

/// Kind of a file by what the archive really contains, not by its name.
fn detect(path: &Path) -> Result<&'static str> {
	let unknown = || {
		Error::Invalid(format!(
			"«{}» не похож на мод, ресурспак или шейдер",
			file_name(path)
		))
	};
	let extension = path
		.extension()
		.map(|extension| extension.to_string_lossy().to_ascii_lowercase());
	let archive = zip::ZipArchive::new(std::fs::File::open(path)?).map_err(|_| unknown())?;
	let has = |name: &str| archive.index_for_name(name).is_some();
	let inside = |folder: &str| {
		archive
			.file_names()
			.any(|name| name.is_ok_and(|name| name.starts_with(folder)))
	};
	let is_mod = [
		"fabric.mod.json",
		"quilt.mod.json",
		"META-INF/mods.toml",
		"META-INF/neoforge.mods.toml",
		"mcmod.info",
		"META-INF/MANIFEST.MF",
	]
	.into_iter()
	.any(has);
	match extension.as_deref() {
		Some("jar") if is_mod => Ok("mod"),
		Some("zip") if inside("shaders/") => Ok("shader"),
		Some("zip") if has("pack.mcmeta") && inside("assets/") => Ok("resourcepack"),
		Some("zip") if has("pack.mcmeta") => Err(Error::Invalid(format!(
			"«{}» это датапак, его кладут в папку datapacks нужного мира",
			file_name(path)
		))),
		_ => Err(unknown()),
	}
}
fn file_name(path: &Path) -> String {
	path.file_name()
		.map(|name| name.to_string_lossy().into_owned())
		.unwrap_or_default()
}
fn record(instance_id: &str, kind: &str, path: String, sha512: String) -> InstalledContent {
	let name = path.rsplit('/').next().unwrap_or(&path);
	InstalledContent {
		id: uuid::Uuid::new_v4().to_string(),
		instance_id: instance_id.into(),
		project_id: None,
		version_id: None,
		name: name.strip_suffix(".disabled").unwrap_or(name).into(),
		kind: kind.into(),
		enabled: !path.ends_with(".disabled"),
		path,
		sha512,
		managed: false,
		source_url: None,
		version_number: None,
	}
}

impl Engine {
	/// Adds files to an instance in one transaction: either all of them or none.
	pub async fn add_local_files(
		&self,
		instance_id: &str,
		paths: &[PathBuf],
		op: &Operation,
	) -> Result<Vec<InstalledContent>> {
		let _guard = self.mutation.lock().await;
		self.ensure_stopped(instance_id).await?;
		let instance = self.instance(instance_id).await?;
		if paths.is_empty() || paths.len() > MAX_FILES {
			return Err(Error::Invalid("выберите от 1 до 200 файлов".into()));
		}
		let root = self.instance_path(instance_id)?;
		let mut plan = Vec::new();
		let mut targets = HashSet::new();
		for path in paths {
			op.check()?;
			let name = file_name(path);
			if !path_util::is_safe_file_name(&name) {
				return Err(Error::Invalid(format!("недопустимое имя файла «{name}»")));
			}
			if tokio::fs::metadata(path).await?.len() > MAX_FILE_BYTES {
				return Err(Error::Invalid(format!("«{name}» больше 2 ГБ")));
			}
			let kind = detect(path)?;
			if kind == "mod" && instance.loader == Loader::Vanilla {
				return Err(Error::Invalid(
					"в сборке без загрузчика моды не работают, сначала выберите загрузчик".into(),
				));
			}
			let relative = format!("{}/{name}", crate::content::content_folder(kind)?);
			let target = contained(&root, &relative)?;
			if !targets.insert(relative.to_lowercase())
				|| target.exists()
				|| contained(&root, &format!("{relative}.disabled"))?.exists()
			{
				return Err(Error::Invalid(format!("«{name}» уже есть в сборке")));
			}
			plan.push((path, relative, kind));
		}
		let mut transaction = self.prepare_transaction(instance_id, Vec::new()).await?;
		let mut records = Vec::new();
		for (source, relative, kind) in plan {
			op.check()?;
			let staged = contained(&transaction.directory.join("stage"), &relative)?;
			if let Some(parent) = staged.parent() {
				tokio::fs::create_dir_all(parent).await?;
			}
			tokio::fs::copy(source, &staged).await?;
			let hash = crate::download::hash_file(&staged).await?;
			transaction.journal.changes.push(Change {
				path: relative.clone(),
				before_hash: None,
				after_hash: Some(hash.clone()),
			});
			records.push(record(instance_id, kind, relative, hash));
		}
		transaction.persist().await?;
		self.apply_files(&mut transaction, op).await?;
		self.complete_transaction(&mut transaction, self.save_content(&records))
			.await?;
		Ok(records)
	}
	/// Lists files that the player put into the instance folders without the launcher.
	/// Nothing is moved: the files only become visible and manageable. Returns how many were found.
	pub async fn find_untracked_content(&self, instance_id: &str) -> Result<usize> {
		let _guard = self.mutation.lock().await;
		self.ensure_stopped(instance_id).await?;
		let root = self.instance_path(instance_id)?;
		let known: HashSet<String> = self
			.content(instance_id)
			.await?
			.into_iter()
			.map(|item| item.path.to_lowercase())
			.collect();
		let mut records = Vec::new();
		for (kind, folder) in [
			("mod", "mods"),
			("resourcepack", "resourcepacks"),
			("shader", "shaderpacks"),
		] {
			let directory = contained(&root, folder)?;
			let Ok(entries) = std::fs::read_dir(&directory) else {
				continue;
			};
			for entry in entries.flatten() {
				let path = entry.path();
				let name = file_name(&path);
				let relative = format!("{folder}/{name}");
				let base = name.strip_suffix(".disabled").unwrap_or(&name);
				let extension = if kind == "mod" { ".jar" } else { ".zip" };
				if unsafe_link(&path)
					|| !path.is_file()
					|| !base.to_ascii_lowercase().ends_with(extension)
					|| known.contains(&relative.to_lowercase())
					|| crate::files::safe_relative(&relative).is_err()
				{
					continue;
				}
				let hash = crate::download::hash_file(&path).await?;
				records.push(record(instance_id, kind, relative, hash));
			}
		}
		self.save_content(&records).await?;
		Ok(records.len())
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use std::io::Write;

	fn archive(path: &Path, files: &[&str]) {
		let mut writer = zip::ZipWriter::new(std::fs::File::create(path).unwrap());
		for file in files {
			writer
				.start_file(*file, zip::write::SimpleFileOptions::default())
				.unwrap();
			writer.write_all(b"x").unwrap();
		}
		writer.finish().unwrap();
	}
	#[test]
	fn kind_comes_from_the_content_of_the_archive() {
		let root = tempfile::tempdir().unwrap();
		let check = |name: &str, files: &[&str]| {
			let path = root.path().join(name);
			archive(&path, files);
			detect(&path).ok()
		};
		assert_eq!(check("a.jar", &["fabric.mod.json"]), Some("mod"));
		assert_eq!(check("b.zip", &["shaders/final.fsh"]), Some("shader"));
		assert_eq!(
			check("c.zip", &["pack.mcmeta", "assets/minecraft/x.png"]),
			Some("resourcepack")
		);
		assert_eq!(check("d.zip", &["pack.mcmeta", "data/x.json"]), None);
		assert_eq!(check("e.zip", &["photo.png"]), None);
		assert_eq!(check("f.jar", &["photo.png"]), None);
		std::fs::write(root.path().join("g.jar"), b"not an archive").unwrap();
		assert!(detect(&root.path().join("g.jar")).is_err());
	}
}
