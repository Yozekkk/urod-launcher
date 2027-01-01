//! Organisation of the library. It lives outside the instance record, so a long installation that
//! saves its own copy of the record cannot undo a change made meanwhile.
use crate::{Engine, Error, Instance, InstanceDetails, Result};
use std::collections::HashMap;

impl InstanceDetails {
	fn normalized(self) -> Result<Self> {
		let group = self
			.group
			.map(|group| group.trim().to_owned())
			.filter(|group| !group.is_empty());
		if group
			.as_ref()
			.is_some_and(|group| group.chars().count() > 40 || group.contains(char::is_control))
			|| self.notes.chars().count() > 5000
		{
			return Err(Error::Invalid("слишком длинная группа или заметка".into()));
		}
		Ok(Self { group, ..self })
	}
}
impl Engine {
	/// Adds details and play time to records read from the database.
	pub(crate) async fn fill_details(&self, instances: &mut [Instance]) -> Result<()> {
		let details: HashMap<String, String> =
			sqlx::query_as("SELECT instance_id,data FROM launcher_instance_details")
				.fetch_all(&self.pool)
				.await?
				.into_iter()
				.collect();
		let played: HashMap<String, i64> = sqlx::query_as(
			"SELECT instance,SUM(elapsed_ms) FROM launcher_sessions GROUP BY instance",
		)
		.fetch_all(&self.pool)
		.await?
		.into_iter()
		.collect();
		for instance in instances {
			instance.details = match details.get(&instance.id) {
				Some(data) => serde_json::from_str(data)?,
				None => InstanceDetails::default(),
			};
			instance.played_ms = played.get(&instance.id).copied().unwrap_or(0);
		}
		Ok(())
	}
	pub async fn set_instance_details(
		&self,
		id: &str,
		details: InstanceDetails,
	) -> Result<Instance> {
		self.instance(id).await?;
		sqlx::query("INSERT INTO launcher_instance_details(instance_id,data) VALUES(?,?) ON CONFLICT(instance_id) DO UPDATE SET data=excluded.data")
			.bind(id)
			.bind(serde_json::to_string(&details.normalized()?)?)
			.execute(&self.pool)
			.await?;
		self.instance(id).await
	}
}
