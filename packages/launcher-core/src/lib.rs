//! Transactional Urod installation engine, adapted from the upstream desktop backend.
mod content;
mod details;
pub mod diagnostics;
mod download;
mod editions;
mod files;
mod instances;
mod java;
mod jvm_args;
mod local_content;
mod log_share;
mod maintenance;
mod minecraft;
mod models;
mod nbt;
mod packs;
mod prism;
pub mod resources;
mod servers;
mod statistics;
mod world_backups;
mod worlds;
pub use download::{DownloadManager, Operation};
pub use maintenance::StorageUsage;
pub use models::*;
pub use servers::{Server, ServerStatus, ping_server};
use sqlx::SqlitePool;
pub use statistics::AccountStatistics;
use std::{
	collections::HashMap,
	path::PathBuf,
	sync::{Arc, RwLock},
};
use tokio::sync::Mutex;
pub use world_backups::WorldBackup;
pub use worlds::{GameMode, World};

#[derive(thiserror::Error, Debug)]
pub enum Error {
	#[error("UROD_JAVA:{0}")]
	Java(String),
	#[error("{0}")]
	Invalid(String),
	#[error("operation cancelled")]
	Cancelled,
	#[error("file operation failed: {0}")]
	Io(#[from] std::io::Error),
	#[error("database operation failed: {0}")]
	Database(#[from] sqlx::Error),
	#[error("metadata could not be read: {0}")]
	Json(#[from] serde_json::Error),
	#[error("network request failed")]
	Network(#[from] reqwest::Error),
	#[error("archive could not be read: {0}")]
	Zip(#[from] zip::result::ZipError),
}
pub type Result<T> = std::result::Result<T, Error>;
pub(crate) struct GameProcess {
	pub child: tokio::process::Child,
	pub session: statistics::SessionClock,
	pub native_alias: Option<tempfile::TempDir>,
}
impl Drop for GameProcess {
	fn drop(&mut self) {
		// Closing the launcher must not remove a path still used by a living game.
		// Normal stop/exit removes the alias; an abrupt launcher exit leaves a tiny
		// private directory for the OS temporary-directory cleanup.
		if !matches!(self.child.try_wait(), Ok(Some(_)))
			&& let Some(directory) = self.native_alias.take()
		{
			let _ = directory.keep();
		}
	}
}
pub struct Engine {
	pub(crate) root: PathBuf,
	pub(crate) pool: SqlitePool,
	pub(crate) downloads: DownloadManager,
	pub(crate) mutation: Mutex<()>,
	pub(crate) running: Mutex<std::collections::HashMap<String, GameProcess>>,
	pub(crate) providers: Mutex<ManifestProviders>,
	pub(crate) instance_paths: RwLock<HashMap<String, PathBuf>>,
}
impl Engine {
	pub async fn open(root: PathBuf, pool: SqlitePool) -> Result<Arc<Self>> {
		Self::open_with_download_parallelism(root, pool, 6).await
	}
	pub async fn open_with_download_parallelism(
		root: PathBuf,
		pool: SqlitePool,
		parallelism: usize,
	) -> Result<Arc<Self>> {
		tokio::fs::create_dir_all(root.join("instances")).await?;
		if files::unsafe_link(&root.join("instances")) {
			return Err(Error::Invalid("linked instances root".into()));
		}
		let mut tx = pool.begin().await?;
		sqlx::query(
			"CREATE TABLE IF NOT EXISTS launcher_instances (id TEXT PRIMARY KEY, data TEXT NOT NULL)",
		)
		.execute(&mut *tx)
		.await?;
		sqlx::query("CREATE TABLE IF NOT EXISTS launcher_content (id TEXT PRIMARY KEY, instance_id TEXT NOT NULL, data TEXT NOT NULL)").execute(&mut *tx).await?;
		sqlx::query("CREATE TABLE IF NOT EXISTS launcher_manifests (instance_id TEXT PRIMARY KEY, data TEXT NOT NULL)").execute(&mut *tx).await?;
		sqlx::query("CREATE TABLE IF NOT EXISTS launcher_instance_details (instance_id TEXT PRIMARY KEY, data TEXT NOT NULL)").execute(&mut *tx).await?;
		sqlx::query(
			"CREATE TABLE IF NOT EXISTS launcher_jobs (id TEXT PRIMARY KEY, data TEXT NOT NULL)",
		)
		.execute(&mut *tx)
		.await?;
		sqlx::query("CREATE TABLE IF NOT EXISTS launcher_sessions (id TEXT PRIMARY KEY,account TEXT NOT NULL,instance TEXT NOT NULL,name TEXT NOT NULL,started INTEGER NOT NULL,elapsed_ms INTEGER NOT NULL,finished BOOLEAN NOT NULL)").execute(&mut *tx).await?;
		sqlx::query(
			"CREATE INDEX IF NOT EXISTS launcher_sessions_account ON launcher_sessions(account)",
		)
		.execute(&mut *tx)
		.await?;
		sqlx::query("UPDATE launcher_sessions SET finished=1 WHERE finished=0")
			.execute(&mut *tx)
			.await?;
		let version: i64 = sqlx::query_scalar("PRAGMA user_version")
			.fetch_one(&mut *tx)
			.await?;
		if version < 3 {
			sqlx::query("PRAGMA user_version=3")
				.execute(&mut *tx)
				.await?;
		}
		tx.commit().await?;
		instances::recover_rename_journals(&root, &pool).await?;
		let rows: Vec<(String, String)> = sqlx::query_as("SELECT id, data FROM launcher_instances")
			.fetch_all(&pool)
			.await?;
		let mut instance_paths = HashMap::new();
		for (id, data) in rows {
			let instance: Instance = serde_json::from_str(&data)?;
			if id != instance.id {
				return Err(Error::Invalid("instance identity mismatch".into()));
			}
			let path = PathBuf::from(&instance.directory);
			files::validate_instance_directory(&root, &id, &path)?;
			instance_paths.insert(id, path);
		}
		let providers_path = root.join("manifest-providers.json");
		let providers = match tokio::fs::read(providers_path).await {
			Ok(bytes) => serde_json::from_slice(&bytes)?,
			Err(e) if e.kind() == std::io::ErrorKind::NotFound => ManifestProviders::default(),
			Err(e) => return Err(e.into()),
		};
		let engine = Arc::new(Self {
			root,
			pool,
			downloads: DownloadManager::with_parallelism(parallelism)?,
			mutation: Mutex::new(()),
			running: Mutex::new(std::collections::HashMap::new()),
			providers: Mutex::new(providers),
			instance_paths: RwLock::new(instance_paths),
		});
		engine.recover().await?;
		let weak = Arc::downgrade(&engine);
		tokio::spawn(async move {
			loop {
				tokio::time::sleep(std::time::Duration::from_secs(1)).await;
				let Some(engine) = weak.upgrade() else {
					break;
				};
				if let Err(error) = engine.checkpoint_games().await {
					eprintln!("Could not checkpoint game statistics: {error}");
				}
			}
		});
		Ok(engine)
	}
	pub fn begin(&self, operation: &str, instance_id: Option<&str>) -> Operation {
		self.downloads.begin(operation, instance_id)
	}
	pub fn cancel(&self, id: &str) -> Result<()> {
		self.downloads.cancel(id)
	}
	pub fn jobs(&self) -> Vec<Progress> {
		self.downloads.jobs()
	}
	pub(crate) async fn read_json<T: serde::de::DeserializeOwned>(
		&self,
		url: &str,
		kind: &str,
	) -> Result<T> {
		let op = self.begin(kind, None);
		let result = self.downloads.json(url, &op).await;
		op.finish(&result);
		result
	}
}

#[cfg(test)]
mod integration_tests;
