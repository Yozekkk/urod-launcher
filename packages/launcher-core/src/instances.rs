//! Instance persistence, validation and lifecycle.
use crate::{CreateInstance, Engine, Error, Instance, Loader, Result, files};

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
			self.refresh_running_status(instance).await?;
		}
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
		self.refresh_running_status(&mut instance).await?;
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
		let id = uuid::Uuid::new_v4().to_string();
		let directory = self.root.join("instances").join(&id);
		tokio::fs::create_dir_all(&directory).await?;
		let instance = Instance {
			id,
			name: request.name.trim().into(),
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
			java_path: request.java_path,
			directory: directory.to_string_lossy().into(),
			icon: None,
			mod_count: 0,
			last_played: None,
		};
		self.validate_instance_java(&instance).await?;
		self.save_instance(&instance).await?;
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
		instance.name = request.name.trim().into();
		instance.game_version = request.game_version;
		instance.loader = request.loader;
		instance.loader_version = request.loader_version;
		instance.memory_mb = request.memory_mb;
		instance.window_width = request.window_width;
		instance.window_height = request.window_height;
		instance.java_path = request.java_path;
		self.validate_instance_java(&instance).await?;
		self.save_instance(&instance).await?;
		Ok(instance)
	}
	pub async fn delete_instance(&self, id: &str) -> Result<()> {
		let _guard = self.mutation.lock().await;
		self.ensure_stopped(id).await?;
		self.instance(id).await?;
		let source = self.root.join("instances").join(id);
		let trash = self.root.join("trash");
		tokio::fs::create_dir_all(&trash).await?;
		tokio::fs::rename(source, trash.join(format!("{id}-{}", uuid::Uuid::new_v4()))).await?;
		let mut tx = self.pool.begin().await?;
		for query in [
			"DELETE FROM launcher_content WHERE instance_id=?",
			"DELETE FROM launcher_manifests WHERE instance_id=?",
		] {
			sqlx::query(query).bind(id).execute(&mut *tx).await?;
		}
		sqlx::query("DELETE FROM launcher_instances WHERE id=?")
			.bind(id)
			.execute(&mut *tx)
			.await?;
		tx.commit().await?;
		Ok(())
	}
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
		|| !(512..=65536).contains(&r.memory_mb)
		|| dimensions_invalid
	{
		return Err(Error::Invalid(
			"invalid instance name, version, memory or window size".into(),
		));
	}
	files::safe_relative(&r.game_version)?;
	if r.loader != Loader::Vanilla && r.loader_version.as_deref().is_none_or(str::is_empty) {
		return Err(Error::Invalid("choose a loader version".into()));
	}
	Ok(())
}
