//! Instance persistence, validation and lifecycle.
use crate::{CreateInstance, Engine, Error, Instance, Loader, Result, files};
use serde::{Deserialize, Serialize};
use sqlx::SqlitePool;
use std::path::{Path, PathBuf};

#[derive(Serialize, Deserialize)]
struct RenameJournal {
	id: String,
	old_directory: PathBuf,
	new_directory: PathBuf,
	new_name: String,
}

fn same_path_ignoring_case(left: &Path, right: &Path) -> bool {
	left.components()
		.map(|part| part.as_os_str().to_string_lossy().to_lowercase())
		.eq(right
			.components()
			.map(|part| part.as_os_str().to_string_lossy().to_lowercase()))
}

pub(crate) async fn recover_rename_journals(root: &Path, pool: &SqlitePool) -> Result<()> {
	let journal_root = root.join("instance-renames");
	tokio::fs::create_dir_all(&journal_root).await?;
	let mut entries = tokio::fs::read_dir(&journal_root).await?;
	while let Some(entry) = entries.next_entry().await? {
		let path = entry.path();
		if !entry.file_type().await?.is_file() {
			return Err(Error::Invalid("invalid instance rename journal".into()));
		}
		if path.extension().is_some_and(|part| part == "next") {
			let id = path
				.file_stem()
				.and_then(|part| part.to_str())
				.ok_or_else(|| Error::Invalid("invalid instance rename journal".into()))?;
			uuid::Uuid::parse_str(id)
				.map_err(|_| Error::Invalid("invalid instance rename journal".into()))?;
			tokio::fs::remove_file(path).await?;
			continue;
		}
		let journal: RenameJournal = serde_json::from_slice(&tokio::fs::read(&path).await?)?;
		if path.file_name().and_then(|part| part.to_str()) != Some(&format!("{}.json", journal.id))
			|| !valid_folder_name(&journal.new_name)
			|| journal
				.new_directory
				.parent()
				.and_then(Path::file_name)
				.and_then(|part| part.to_str())
				!= Some(journal.new_name.as_str())
			|| files::validate_instance_directory(root, &journal.id, &journal.old_directory)
				.is_err()
			|| files::validate_instance_directory(root, &journal.id, &journal.new_directory)
				.is_err()
			|| files::unsafe_link(&journal.new_directory)
			|| journal
				.new_directory
				.parent()
				.is_some_and(files::unsafe_link)
		{
			return Err(Error::Invalid("invalid instance rename journal".into()));
		}
		let data: String = sqlx::query_scalar("SELECT data FROM launcher_instances WHERE id=?")
			.bind(&journal.id)
			.fetch_one(pool)
			.await?;
		let mut instance: Instance = serde_json::from_str(&data)?;
		let staging = root
			.join("instances")
			.join(format!(".rename-{}", journal.id));
		if staging.exists() {
			if files::unsafe_link(&staging) || journal.new_directory.exists() {
				return Err(Error::Invalid(
					"instance rename staging needs manual recovery".into(),
				));
			}
			tokio::fs::rename(
				&staging,
				journal
					.new_directory
					.parent()
					.ok_or_else(|| Error::Invalid("invalid instance rename directory".into()))?,
			)
			.await?;
		}
		if Path::new(&instance.directory) == journal.new_directory {
			write_instance_metadata(&instance).await?;
		} else if Path::new(&instance.directory) == journal.old_directory {
			let case_only = same_path_ignoring_case(&journal.old_directory, &journal.new_directory);
			let actual_name = if case_only {
				let mut children = tokio::fs::read_dir(root.join("instances")).await?;
				let mut found = None;
				while let Some(child) = children.next_entry().await? {
					let name = child.file_name().to_string_lossy().into_owned();
					if name.to_lowercase() == journal.new_name.to_lowercase() {
						found = Some(name);
						break;
					}
				}
				found
			} else {
				None
			};
			let moved = if case_only {
				actual_name.as_deref() == Some(journal.new_name.as_str())
			} else {
				!journal.old_directory.exists() && journal.new_directory.exists()
			};
			if !moved
				&& journal.old_directory.exists()
				&& (!journal.new_directory.exists() || case_only)
			{
				// The rename never reached the filesystem. The old instance stays usable.
			} else if moved {
				instance.directory = journal.new_directory.to_string_lossy().into_owned();
				instance.name = journal.new_name;
				sqlx::query("UPDATE launcher_instances SET data=? WHERE id=?")
					.bind(serde_json::to_string(&instance)?)
					.bind(&instance.id)
					.execute(pool)
					.await?;
				write_instance_metadata(&instance).await?;
			} else {
				return Err(Error::Invalid(
					"instance rename needs manual recovery".into(),
				));
			}
		} else {
			return Err(Error::Invalid("instance rename identity mismatch".into()));
		}
		tokio::fs::remove_file(path).await?;
	}
	Ok(())
}

impl Engine {
	pub async fn instances(&self) -> Result<Vec<Instance>> {
		let rows: Vec<(String, i64)> = sqlx::query_as(
			"SELECT i.data, COALESCE(c.mod_count, 0) FROM launcher_instances i
			LEFT JOIN (SELECT instance_id, COUNT(*) AS mod_count FROM launcher_content
			WHERE json_extract(data, '$.kind') = 'mod' GROUP BY instance_id) c
			ON c.instance_id = i.id ORDER BY i.id",
		)
		.fetch_all(&self.pool)
		.await?;
		let mut instances = rows
			.into_iter()
			.map(|(data, count)| {
				let mut instance: Instance = serde_json::from_str(&data)?;
				instance.mod_count = u32::try_from(count).map_err(|_| {
					Error::Invalid("instance mod count exceeds supported range".into())
				})?;
				Ok(instance)
			})
			.collect::<Result<Vec<_>>>()?;
		for instance in &mut instances {
			if self.instance_path(&instance.id)?.as_path() != Path::new(&instance.directory) {
				return Err(Error::Invalid("instance path index mismatch".into()));
			}
			self.refresh_running_status(instance).await?;
		}
		self.fill_details(&mut instances).await?;
		Ok(instances)
	}
	pub async fn instance(&self, id: &str) -> Result<Instance> {
		let data: Option<String> =
			sqlx::query_scalar("SELECT data FROM launcher_instances WHERE id=?")
				.bind(id)
				.fetch_optional(&self.pool)
				.await?;
		let mut instance: Instance = serde_json::from_str(
			&data.ok_or_else(|| Error::Invalid("instance not found".into()))?,
		)?;
		if self.instance_path(&instance.id)?.as_path() != Path::new(&instance.directory) {
			return Err(Error::Invalid("instance path index mismatch".into()));
		}
		self.refresh_running_status(&mut instance).await?;
		self.fill_details(std::slice::from_mut(&mut instance))
			.await?;
		Ok(instance)
	}
	async fn refresh_running_status(&self, instance: &mut Instance) -> Result<()> {
		let mut processes = self.running.lock().await;
		if let Some(child) = processes.get_mut(&instance.id) {
			if child.child.try_wait()?.is_none() {
				instance.status = "running".into();
			} else {
				child.session.checkpoint(&self.pool, true).await?;
				processes.remove(&instance.id);
				if instance.status == "running" {
					instance.status = "ready".into();
				}
			}
		} else if instance.status == "running" {
			instance.status = "ready".into();
		}
		Ok(())
	}

	pub(crate) async fn save_instance(&self, instance: &Instance) -> Result<()> {
		sqlx::query("INSERT INTO launcher_instances(id,data) VALUES(?,?) ON CONFLICT(id) DO UPDATE SET data=excluded.data").bind(&instance.id).bind(serde_json::to_string(instance)?).execute(&self.pool).await?;
		Ok(())
	}
	pub async fn create_instance(&self, request: CreateInstance) -> Result<Instance> {
		validate_create(&request)?;
		let name = request.name.trim();
		self.ensure_name_available(name, None).await?;
		let id = uuid::Uuid::new_v4().to_string();
		let parent = self.root.join("instances").join(name);
		let directory = parent.join(".minecraft");
		let instance = Instance {
			id,
			name: name.into(),
			game_version: request.game_version,
			loader: request.loader,
			loader_version: request.loader_version,
			kind: "custom".into(),
			edition: None,
			manifest_version: None,
			status: "created".into(),
			memory_mb: request.memory_mb,
			window_width: request.window_width,
			window_height: request.window_height,
			fullscreen: request.fullscreen,
			java_path: request.java_path,
			directory: directory.to_string_lossy().into(),
			icon: None,
			mod_count: 0,
			last_played: None,
			jvm_args: request.jvm_args.trim().into(),
			played_ms: 0,
			details: Default::default(),
		};
		self.validate_instance_java(&instance).await?;
		tokio::fs::create_dir(&parent).await?;
		tokio::fs::create_dir(&directory).await?;
		write_instance_metadata(&instance).await?;
		self.save_instance(&instance).await?;
		self.set_instance_path(&instance.id, directory)?;
		Ok(instance)
	}
	pub async fn edit_instance(&self, id: &str, request: CreateInstance) -> Result<Instance> {
		let _guard = self.mutation.lock().await;
		self.ensure_stopped(id).await?;
		validate_create(&request)?;
		let mut instance = self.instance(id).await?;
		if instance.kind == "official"
			&& (instance.game_version != request.game_version
				|| instance.loader != request.loader
				|| instance.loader_version != request.loader_version)
		{
			return Err(Error::Invalid(
				"official instance version is managed by its manifest".into(),
			));
		}
		if instance.game_version != request.game_version
			|| instance.loader != request.loader
			|| instance.loader_version != request.loader_version
		{
			instance.status = "created".into();
		}
		let name = request.name.trim();
		let old_directory = PathBuf::from(&instance.directory);
		let new_directory = if instance.name != name
			|| old_directory
				.file_name()
				.is_some_and(|part| part != ".minecraft")
		{
			self.ensure_name_available(name, Some(id)).await?;
			let target = self.root.join("instances").join(name).join(".minecraft");
			let journal = RenameJournal {
				id: id.into(),
				old_directory: old_directory.clone(),
				new_directory: target,
				new_name: name.into(),
			};
			self.write_rename_journal(&journal).await?;
			match self.move_instance_directory(id, &old_directory, name).await {
				Ok(path) => Some(path),
				Err(error) => {
					if old_directory.exists() {
						self.remove_rename_journal(id).await?;
					}
					return Err(error);
				}
			}
		} else {
			None
		};
		instance.name = name.into();
		if let Some(path) = &new_directory {
			instance.directory = path.to_string_lossy().into_owned();
		}
		instance.game_version = request.game_version;
		instance.loader = request.loader;
		instance.loader_version = request.loader_version;
		instance.memory_mb = request.memory_mb;
		instance.window_width = request.window_width;
		instance.window_height = request.window_height;
		instance.fullscreen = request.fullscreen;
		instance.java_path = request.java_path;
		instance.jvm_args = request.jvm_args.trim().into();
		if let Err(error) = self.validate_instance_java(&instance).await {
			if let Some(path) = &new_directory {
				self.restore_instance_directory(path, &old_directory)
					.await?;
				self.remove_rename_journal(id).await?;
			}
			return Err(error);
		}
		if let Err(error) = self.save_instance(&instance).await {
			if let Some(path) = &new_directory {
				self.restore_instance_directory(path, &old_directory)
					.await?;
				self.remove_rename_journal(id).await?;
			}
			return Err(error);
		}
		if let Some(path) = &new_directory {
			self.set_instance_path(id, path.clone())?;
		}
		write_instance_metadata(&instance).await?;
		if new_directory.is_some() {
			self.remove_rename_journal(id).await?;
		}
		Ok(instance)
	}
	pub async fn delete_instance(&self, id: &str) -> Result<()> {
		let _guard = self.mutation.lock().await;
		self.ensure_stopped(id).await?;
		let instance = self.instance(id).await?;
		let directory = PathBuf::from(&instance.directory);
		let source = if directory
			.file_name()
			.is_some_and(|part| part == ".minecraft")
		{
			directory
				.parent()
				.ok_or_else(|| Error::Invalid("invalid instance directory".into()))?
				.to_path_buf()
		} else {
			directory
		};
		let trash = self.root.join("trash");
		tokio::fs::create_dir_all(&trash).await?;
		let trashed = trash.join(format!("{id}-{}", uuid::Uuid::new_v4()));
		tokio::fs::rename(&source, &trashed).await?;
		let result = async {
			let mut tx = self.pool.begin().await?;
			for query in [
				"DELETE FROM launcher_content WHERE instance_id=?",
				"DELETE FROM launcher_manifests WHERE instance_id=?",
				"DELETE FROM launcher_instance_details WHERE instance_id=?",
			] {
				sqlx::query(query).bind(id).execute(&mut *tx).await?;
			}
			sqlx::query("DELETE FROM launcher_instances WHERE id=?")
				.bind(id)
				.execute(&mut *tx)
				.await?;
			tx.commit().await?;
			Ok::<(), Error>(())
		}
		.await;
		if let Err(error) = result {
			tokio::fs::rename(&trashed, &source).await?;
			return Err(error);
		}
		self.instance_paths
			.write()
			.map_err(|_| Error::Invalid("instance path index unavailable".into()))?
			.remove(id);
		Ok(())
	}
	fn set_instance_path(&self, id: &str, path: PathBuf) -> Result<()> {
		self.instance_paths
			.write()
			.map_err(|_| Error::Invalid("instance path index unavailable".into()))?
			.insert(id.into(), path);
		Ok(())
	}
	async fn write_rename_journal(&self, journal: &RenameJournal) -> Result<()> {
		let root = self.root.join("instance-renames");
		tokio::fs::create_dir_all(&root).await?;
		if root.join(format!("{}.json", journal.id)).exists() {
			return Err(Error::Invalid(
				"unfinished instance rename needs recovery".into(),
			));
		}
		let temporary = root.join(format!("{}.next", journal.id));
		tokio::fs::write(&temporary, serde_json::to_vec(journal)?).await?;
		tokio::fs::rename(temporary, root.join(format!("{}.json", journal.id))).await?;
		Ok(())
	}
	async fn remove_rename_journal(&self, id: &str) -> Result<()> {
		tokio::fs::remove_file(
			self.root
				.join("instance-renames")
				.join(format!("{id}.json")),
		)
		.await?;
		Ok(())
	}
	async fn ensure_name_available(&self, name: &str, except: Option<&str>) -> Result<()> {
		if !valid_folder_name(name) {
			return Err(Error::Invalid("unsafe instance folder name".into()));
		}
		let rows: Vec<(String, String)> = sqlx::query_as("SELECT id, data FROM launcher_instances")
			.fetch_all(&self.pool)
			.await?;
		for (id, data) in rows {
			if Some(id.as_str()) != except
				&& serde_json::from_str::<Instance>(&data)?.name.to_lowercase()
					== name.to_lowercase()
			{
				return Err(Error::Invalid(
					"an instance with this name already exists".into(),
				));
			}
		}
		let candidate = self.root.join("instances").join(name);
		if candidate.exists() && except.is_none() {
			return Err(Error::Invalid("instance folder already exists".into()));
		}
		Ok(())
	}
	async fn move_instance_directory(&self, id: &str, old: &Path, name: &str) -> Result<PathBuf> {
		let parent = self.root.join("instances").join(name);
		let new = parent.join(".minecraft");
		if old == new {
			return Ok(new);
		}
		let old_parent = old
			.parent()
			.ok_or_else(|| Error::Invalid("invalid instance directory".into()))?;
		if old.file_name().is_some_and(|part| part == ".minecraft") {
			if parent != old_parent {
				if parent.exists() {
					if !same_path_ignoring_case(old_parent, &parent) {
						return Err(Error::Invalid("instance folder already exists".into()));
					}
					let staging = self.root.join("instances").join(format!(".rename-{id}"));
					tokio::fs::rename(old_parent, &staging).await?;
					if let Err(error) = tokio::fs::rename(&staging, &parent).await {
						tokio::fs::rename(&staging, old_parent).await?;
						return Err(error.into());
					}
				} else {
					tokio::fs::rename(old_parent, &parent).await?;
				}
			}
		} else {
			if parent.exists() {
				return Err(Error::Invalid("instance folder already exists".into()));
			}
			tokio::fs::create_dir(&parent).await?;
			if let Err(error) = tokio::fs::rename(old, &new).await {
				tokio::fs::remove_dir(&parent).await?;
				return Err(error.into());
			}
		}
		Ok(new)
	}
	async fn restore_instance_directory(&self, current: &Path, old: &Path) -> Result<()> {
		let current_parent = current
			.parent()
			.ok_or_else(|| Error::Invalid("invalid instance directory".into()))?;
		if old.file_name().is_some_and(|part| part == ".minecraft") {
			let old_parent = old
				.parent()
				.ok_or_else(|| Error::Invalid("invalid instance directory".into()))?;
			tokio::fs::rename(current_parent, old_parent).await?;
		} else {
			tokio::fs::rename(current, old).await?;
			tokio::fs::remove_dir(current_parent).await?;
		}
		Ok(())
	}
}
pub(crate) fn valid_folder_name(name: &str) -> bool {
	if name.is_empty()
		|| name.len() > 120
		|| name != name.trim()
		|| name.ends_with([' ', '.'])
		|| name == "."
		|| name == ".."
		|| name.chars().any(|c| {
			c.is_control() || matches!(c, '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*')
		}) {
		return false;
	}
	!windows_reserved_component(name)
}
pub(crate) fn windows_reserved_component(name: &str) -> bool {
	let stem = name
		.split('.')
		.next()
		.unwrap_or_default()
		.trim_end()
		.to_uppercase();
	if matches!(
		stem.as_str(),
		"CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$" | "CLOCK$"
	) {
		return true;
	}
	["COM", "LPT"].iter().any(|prefix| {
		stem.strip_prefix(prefix).is_some_and(|number| {
			matches!(
				number,
				"1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" | "¹" | "²" | "³"
			)
		})
	})
}
async fn write_instance_metadata(instance: &Instance) -> Result<()> {
	if Path::new(&instance.directory)
		.file_name()
		.is_none_or(|part| part != ".minecraft")
	{
		return Ok(());
	}
	let directory = Path::new(&instance.directory)
		.parent()
		.ok_or_else(|| Error::Invalid("invalid instance directory".into()))?;
	let temporary = directory.join("instance.next");
	let metadata =
		serde_json::json!({"schemaVersion": 1, "id": instance.id, "name": instance.name});
	tokio::fs::write(&temporary, serde_json::to_vec_pretty(&metadata)?).await?;
	tokio::fs::rename(temporary, directory.join("instance.json")).await?;
	Ok(())
}
fn validate_create(r: &CreateInstance) -> Result<()> {
	let dimensions_invalid = match (r.window_width, r.window_height) {
		(None, None) => false,
		(Some(width), Some(height)) => {
			!(320..=7680).contains(&width) || !(240..=4320).contains(&height)
		}
		_ => true,
	};
	if r.name.trim().is_empty()
		|| r.name.len() > 120
		|| r.game_version.is_empty()
		|| r.game_version.len() > 100
		|| !(512..=crate::resources::memory_budget().maximum_mb).contains(&r.memory_mb)
		|| dimensions_invalid
	{
		return Err(Error::Invalid(
			"invalid instance name, version, memory or window size".into(),
		));
	}
	files::safe_relative(&r.game_version)?;
	crate::jvm_args::parse(&r.jvm_args)?;
	if r.loader != Loader::Vanilla && r.loader_version.as_deref().is_none_or(str::is_empty) {
		return Err(Error::Invalid("choose a loader version".into()));
	}
	Ok(())
}
