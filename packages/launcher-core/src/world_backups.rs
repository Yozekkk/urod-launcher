//! Copies of singleplayer worlds. Restoring always creates a new folder beside the current world.
use crate::{
	Engine, Error, Result,
	files::{safe_relative, unsafe_link},
};
use serde::Serialize;
use std::{
	collections::HashSet,
	io::{Read, Write},
	path::{Path, PathBuf},
};

const MAX_FILES: usize = 200_000;
const MAX_BYTES: u64 = 64 * 1024 * 1024 * 1024;
const MAX_BACKUPS: usize = 1000;

#[derive(Clone, Debug, Serialize)]
pub struct WorldBackup {
	pub file: String,
	/// Folder of the world at the time of the copy.
	pub world: String,
	/// Unix seconds.
	pub created_at: i64,
	pub size_bytes: u64,
}

/// Backup files are named `<world folder>--<unix milliseconds>.zip`.
fn parse_name(file: &str) -> Option<(&str, i64)> {
	let (world, time) = file.strip_suffix(".zip")?.rsplit_once("--")?;
	let time = time.parse::<i64>().ok().filter(|time| *time > 0)?;
	(!world.is_empty() && safe_relative(file).is_ok() && !file.contains('/'))
		.then_some((world, time))
}

impl Engine {
	async fn world_backup_directory(&self, instance_id: &str) -> Result<PathBuf> {
		// Resolving the instance also proves that the id is a UUID and cannot leave the folder.
		let id = self.instance(instance_id).await?.id;
		let backups = self.root.join("backups");
		let worlds = backups.join("worlds");
		let directory = worlds.join(id);
		if unsafe_link(&backups) || unsafe_link(&worlds) || unsafe_link(&directory) {
			return Err(Error::Invalid("linked backup directory".into()));
		}
		Ok(directory)
	}
	async fn world_backup_file(&self, instance_id: &str, file: &str) -> Result<PathBuf> {
		let path = self.world_backup_directory(instance_id).await?.join(file);
		if parse_name(file).is_none() || unsafe_link(&path) || !path.is_file() {
			return Err(Error::Invalid("копия мира не найдена".into()));
		}
		Ok(path)
	}
	pub async fn world_backups(&self, instance_id: &str) -> Result<Vec<WorldBackup>> {
		let directory = self.world_backup_directory(instance_id).await?;
		let entries = match std::fs::read_dir(directory) {
			Ok(entries) => entries,
			Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
			Err(error) => return Err(error.into()),
		};
		let mut backups: Vec<_> = entries
			.flatten()
			.filter_map(|entry| {
				let metadata = entry
					.metadata()
					.ok()
					.filter(|metadata| metadata.is_file())?;
				let file = entry.file_name().into_string().ok()?;
				let (world, time) = parse_name(&file)?;
				Some(WorldBackup {
					world: world.into(),
					created_at: time / 1000,
					size_bytes: metadata.len(),
					file,
				})
			})
			.take(MAX_BACKUPS)
			.collect();
		backups.sort_by(|a, b| b.file.len().cmp(&a.file.len()).then(b.file.cmp(&a.file)));
		backups.sort_by_key(|backup| std::cmp::Reverse(backup.created_at));
		Ok(backups)
	}
	pub async fn backup_world(&self, instance_id: &str, folder: &str) -> Result<Vec<WorldBackup>> {
		let _guard = self.mutation.lock().await;
		// Region files change while the game runs, so a copy could be torn.
		self.ensure_stopped(instance_id).await?;
		let world = self.world_directory(instance_id, folder).await?;
		let file = format!("{folder}--{}.zip", jiff::Timestamp::now().as_millisecond());
		if parse_name(&file).is_none() {
			return Err(Error::Invalid(
				"название папки мира нельзя использовать в имени файла".into(),
			));
		}
		let directory = self.world_backup_directory(instance_id).await?;
		tokio::fs::create_dir_all(&directory).await?;
		let temporary = directory.join(format!("{}.tmp", uuid::Uuid::new_v4()));
		let target = directory.join(file);
		blocking(move || {
			let result = pack(&world, &temporary);
			if result.is_err() {
				let _ = std::fs::remove_file(&temporary);
			}
			result?;
			std::fs::rename(temporary, target)?;
			Ok(())
		})
		.await?;
		self.world_backups(instance_id).await
	}
	/// Returns the name of the new world folder.
	pub async fn restore_world(&self, instance_id: &str, file: &str) -> Result<String> {
		let _guard = self.mutation.lock().await;
		self.ensure_stopped(instance_id).await?;
		let source = self.world_backup_file(instance_id, file).await?;
		let world = parse_name(file)
			.map(|(world, _)| world.to_owned())
			.ok_or_else(|| Error::Invalid("копия мира не найдена".into()))?;
		let saves = PathBuf::from(self.instance(instance_id).await?.directory).join("saves");
		if unsafe_link(&saves) {
			return Err(Error::Invalid("linked saves directory".into()));
		}
		tokio::fs::create_dir_all(&saves).await?;
		let folder = free_name(&saves, &world)?;
		let staging = self
			.root
			.join("backups")
			.join(format!(".restore-{}", uuid::Uuid::new_v4()));
		let target = saves.join(&folder);
		blocking(move || {
			let result =
				unpack(&source, &staging).and_then(|()| Ok(std::fs::rename(&staging, target)?));
			if result.is_err() {
				let _ = std::fs::remove_dir_all(&staging);
			}
			result
		})
		.await?;
		Ok(folder)
	}
	/// Moves the world to the launcher trash.
	pub async fn delete_world(&self, instance_id: &str, folder: &str) -> Result<()> {
		let _guard = self.mutation.lock().await;
		self.ensure_stopped(instance_id).await?;
		let world = self.world_directory(instance_id, folder).await?;
		self.move_to_trash(&world, "world").await
	}
	pub async fn delete_world_backup(
		&self,
		instance_id: &str,
		file: &str,
	) -> Result<Vec<WorldBackup>> {
		let _guard = self.mutation.lock().await;
		let path = self.world_backup_file(instance_id, file).await?;
		self.move_to_trash(&path, "backup").await?;
		self.world_backups(instance_id).await
	}
	async fn move_to_trash(&self, path: &Path, prefix: &str) -> Result<()> {
		let trash = self.root.join("trash");
		if unsafe_link(&trash) {
			return Err(Error::Invalid("linked trash directory".into()));
		}
		tokio::fs::create_dir_all(&trash).await?;
		tokio::fs::rename(
			path,
			trash.join(format!("{prefix}-{}", uuid::Uuid::new_v4())),
		)
		.await?;
		Ok(())
	}
	/// Copies the worlds of one stopped instance to another that has none yet.
	pub(crate) async fn copy_worlds(&self, from: &Path, to: &Path) -> Result<()> {
		let (from, to) = (from.join("saves"), to.join("saves"));
		if !from.is_dir() || unsafe_link(&from) {
			return Ok(());
		}
		blocking(move || {
			for (relative, source) in files(&from)? {
				let target = to.join(safe_relative(&relative)?);
				if let Some(parent) = target.parent() {
					std::fs::create_dir_all(parent)?;
				}
				std::fs::copy(source, target)?;
			}
			Ok(())
		})
		.await
	}
}
async fn blocking<T: Send + 'static>(
	action: impl FnOnce() -> Result<T> + Send + 'static,
) -> Result<T> {
	tokio::task::spawn_blocking(action)
		.await
		.map_err(|_| Error::Invalid("операция с миром прервана".into()))?
}
fn free_name(saves: &Path, world: &str) -> Result<String> {
	std::iter::once(world.to_owned())
		.chain((2..1000).map(|number| format!("{world} ({number})")))
		.find(|name| std::fs::symlink_metadata(saves.join(name)).is_err())
		.ok_or_else(|| Error::Invalid("слишком много копий этого мира".into()))
}
/// Regular files with `/`-separated relative paths. Linked entries stop the copy, because a world
/// restored without them would be incomplete.
fn files(root: &Path) -> Result<Vec<(String, PathBuf)>> {
	let mut out = Vec::new();
	let mut pending = vec![(String::new(), root.to_path_buf())];
	while let Some((prefix, directory)) = pending.pop() {
		for entry in std::fs::read_dir(directory)? {
			let entry = entry?;
			let path = entry.path();
			if unsafe_link(&path) {
				return Err(Error::Invalid(
					"в мире есть ссылки на другие папки, скопируйте его вручную".into(),
				));
			}
			let name = entry
				.file_name()
				.into_string()
				.map_err(|_| Error::Invalid("недопустимое имя файла в мире".into()))?;
			let relative = format!("{prefix}{name}");
			if entry.file_type()?.is_dir() {
				pending.push((format!("{relative}/"), path));
			} else if name != "session.lock" {
				safe_relative(&relative)?;
				out.push((relative, path));
			}
			if out.len() > MAX_FILES {
				return Err(Error::Invalid("в мире слишком много файлов".into()));
			}
		}
	}
	out.sort();
	Ok(out)
}
fn pack(world: &Path, target: &Path) -> Result<()> {
	let mut writer = zip::ZipWriter::new(std::fs::File::create_new(target)?);
	for (relative, path) in files(world)? {
		let mut file = std::fs::File::open(path)?;
		let options = zip::write::SimpleFileOptions::default()
			.compression_method(zip::CompressionMethod::Deflated)
			.large_file(file.metadata()?.len() >= u32::MAX.into());
		writer.start_file(relative, options)?;
		std::io::copy(&mut file, &mut writer)?;
	}
	writer.finish()?.sync_all()?;
	Ok(())
}
fn unpack(source: &Path, target: &Path) -> Result<()> {
	let mut archive = zip::ZipArchive::new(std::fs::File::open(source)?)?;
	if archive.len() > MAX_FILES {
		return Err(Error::Invalid("в копии мира слишком много файлов".into()));
	}
	std::fs::create_dir(target)?;
	let mut names = HashSet::new();
	let mut total = 0_u64;
	for index in 0..archive.len() {
		let mut entry = archive.by_index(index)?;
		if entry.is_dir() {
			continue;
		}
		let name = entry.name()?.into_owned();
		let relative = safe_relative(&name)?;
		total = total.saturating_add(entry.size());
		if total > MAX_BYTES || !names.insert(name.to_lowercase()) {
			return Err(Error::Invalid("копия мира повреждена".into()));
		}
		let path = target.join(relative);
		if let Some(parent) = path.parent() {
			std::fs::create_dir_all(parent)?;
		}
		let expected = entry.size();
		let mut output = std::fs::File::create_new(path)?;
		let copied = std::io::copy(&mut entry.by_ref().take(expected + 1), &mut output)?;
		if copied != expected {
			return Err(Error::Invalid("копия мира повреждена".into()));
		}
		output.flush()?;
	}
	if !target.join("level.dat").is_file() {
		return Err(Error::Invalid("в копии нет файла level.dat".into()));
	}
	Ok(())
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn copy_restores_every_file_and_ignores_the_lock() {
		let root = tempfile::tempdir().unwrap();
		let world = root.path().join("Мир");
		std::fs::create_dir_all(world.join("region")).unwrap();
		std::fs::write(world.join("level.dat"), b"level").unwrap();
		std::fs::write(world.join("session.lock"), b"x").unwrap();
		std::fs::write(world.join("region/r.0.0.mca"), vec![7; 70_000]).unwrap();
		let archive = root.path().join("copy.zip");
		pack(&world, &archive).unwrap();
		let target = root.path().join("restored");
		unpack(&archive, &target).unwrap();
		assert_eq!(std::fs::read(target.join("level.dat")).unwrap(), b"level");
		assert_eq!(
			std::fs::read(target.join("region/r.0.0.mca"))
				.unwrap()
				.len(),
			70_000
		);
		assert!(!target.join("session.lock").exists());
	}
	#[test]
	fn archive_cannot_leave_the_world_folder() {
		let root = tempfile::tempdir().unwrap();
		let archive = root.path().join("evil.zip");
		let mut writer = zip::ZipWriter::new(std::fs::File::create(&archive).unwrap());
		writer
			.start_file("../escape", zip::write::SimpleFileOptions::default())
			.unwrap();
		writer.write_all(b"x").unwrap();
		writer.finish().unwrap();
		assert!(unpack(&archive, &root.path().join("target")).is_err());
		assert!(!root.path().join("escape").exists());
	}
	#[test]
	fn names_are_parsed_and_never_overwrite() {
		assert_eq!(parse_name("My--World--12.zip"), Some(("My--World", 12)));
		for bad in [
			"--1.zip",
			"a--x.zip",
			"../a--1.zip",
			"a/b--1.zip",
			"a--1.rar",
		] {
			assert_eq!(parse_name(bad), None, "{bad}");
		}
		let root = tempfile::tempdir().unwrap();
		std::fs::create_dir(root.path().join("A")).unwrap();
		std::fs::create_dir(root.path().join("A (2)")).unwrap();
		assert_eq!(free_name(root.path(), "A").unwrap(), "A (3)");
	}
}
