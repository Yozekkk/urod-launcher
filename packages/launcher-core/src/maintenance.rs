//! Disk usage of the launcher folder and cleaning of files that are safe to lose.
use crate::{Engine, Error, Result, files::unsafe_link};
use serde::Serialize;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct StorageUsage {
	pub instances: u64,
	pub minecraft: u64,
	pub java: u64,
	pub backups: u64,
	/// Previous versions of changed files. They make the rollback of an update possible.
	pub history: u64,
	pub trash: u64,
	/// Old launcher logs of the game. They are also part of `instances`.
	pub logs: u64,
}

fn size(path: &Path) -> u64 {
	let mut pending = vec![path.to_path_buf()];
	let mut total = 0_u64;
	while let Some(path) = pending.pop() {
		if unsafe_link(&path) {
			continue;
		}
		let Ok(metadata) = std::fs::symlink_metadata(&path) else {
			continue;
		};
		if metadata.is_file() {
			total = total.saturating_add(metadata.len());
		} else if metadata.is_dir()
			&& let Ok(entries) = std::fs::read_dir(&path)
		{
			pending.extend(entries.flatten().map(|entry| entry.path()));
		}
	}
	total
}
/// Every `launcher-*.log` except the newest one, which the log screen still shows.
fn old_logs(instance: &Path) -> Vec<PathBuf> {
	let directory = instance.join("logs");
	if unsafe_link(&directory) {
		return Vec::new();
	}
	let mut logs: Vec<_> = std::fs::read_dir(directory)
		.into_iter()
		.flatten()
		.flatten()
		.map(|entry| entry.path())
		.filter(|path| {
			let name = path.file_name().and_then(|name| name.to_str());
			name.is_some_and(|name| {
				name.strip_prefix("launcher-")
					.and_then(|name| name.strip_suffix(".log"))
					.is_some_and(|time| time.bytes().all(|byte| byte.is_ascii_digit()))
			}) && !unsafe_link(path)
				&& path.is_file()
		})
		.collect();
	logs.sort();
	logs.pop();
	logs
}

impl Engine {
	fn instance_directories(&self) -> Result<Vec<PathBuf>> {
		Ok(self
			.instance_paths
			.read()
			.map_err(|_| Error::Invalid("instance path index unavailable".into()))?
			.values()
			.cloned()
			.collect())
	}
	pub async fn storage_usage(&self) -> Result<StorageUsage> {
		let root = self.root.clone();
		let instances = self.instance_directories()?;
		tokio::task::spawn_blocking(move || StorageUsage {
			instances: size(&root.join("instances")),
			minecraft: size(&root.join("minecraft")),
			java: size(&root.join("java")),
			backups: size(&root.join("backups")),
			history: size(&root.join("transactions")),
			trash: size(&root.join("trash")),
			logs: instances
				.iter()
				.flat_map(|path| old_logs(path))
				.map(|path| size(&path))
				.sum(),
		})
		.await
		.map_err(|_| Error::Invalid("подсчёт места прерван".into()))
	}
	/// Permanently removes deleted instances, worlds and backups.
	pub async fn empty_trash(&self) -> Result<()> {
		let _guard = self.mutation.lock().await;
		let trash = self.root.join("trash");
		if unsafe_link(&trash) {
			return Err(Error::Invalid("linked trash directory".into()));
		}
		tokio::task::spawn_blocking(move || {
			let entries = match std::fs::read_dir(&trash) {
				Ok(entries) => entries,
				Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
				Err(error) => return Err(error.into()),
			};
			for entry in entries {
				let entry = entry?;
				// `file_type` does not follow links, so a link is removed and its target stays.
				if entry.file_type()?.is_dir() {
					std::fs::remove_dir_all(entry.path())?;
				} else {
					std::fs::remove_file(entry.path())?;
				}
			}
			Ok(())
		})
		.await
		.map_err(|_| Error::Invalid("очистка корзины прервана".into()))?
	}
	pub async fn clear_old_logs(&self) -> Result<()> {
		let _guard = self.mutation.lock().await;
		for path in self.instance_directories()? {
			for log in old_logs(&path) {
				tokio::fs::remove_file(log).await?;
			}
		}
		Ok(())
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn only_older_launcher_logs_are_selected() {
		let root = tempfile::tempdir().unwrap();
		let logs = root.path().join("logs");
		std::fs::create_dir(&logs).unwrap();
		for name in [
			"launcher-1.log",
			"launcher-2.log",
			"launcher-x.log",
			"latest.log",
		] {
			std::fs::write(logs.join(name), b"1234").unwrap();
		}
		assert_eq!(old_logs(root.path()), [logs.join("launcher-1.log")]);
		assert_eq!(size(root.path()), 16);
	}
	#[cfg(unix)]
	#[test]
	fn links_are_not_followed() {
		let root = tempfile::tempdir().unwrap();
		std::fs::write(root.path().join("big"), vec![0; 100]).unwrap();
		let inside = root.path().join("inside");
		std::fs::create_dir(&inside).unwrap();
		std::os::unix::fs::symlink(root.path().join("big"), inside.join("link")).unwrap();
		assert_eq!(size(&inside), 0);
	}
}
