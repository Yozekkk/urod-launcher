//! Local process playtime, adapted from Modrinth state/process.rs (Rinth, Inc., GPL-3.0-only).
//! Absolute checkpoints make retries idempotent; unobserved time after a launcher crash is not invented.
use crate::{Engine, Result};
use serde::Serialize;
use sqlx::SqlitePool;
use std::time::Instant;

pub(crate) struct SessionClock {
	id: String,
	start: Instant,
	finished_ms: Option<i64>,
}
impl SessionClock {
	pub(crate) async fn begin(
		pool: &SqlitePool,
		account: &str,
		instance: &str,
		name: &str,
	) -> Result<Self> {
		let id = uuid::Uuid::new_v4().to_string();
		sqlx::query("INSERT INTO launcher_sessions(id,account,instance,name,started,elapsed_ms,finished) VALUES(?,?,?,?,?,0,0)")
			.bind(&id).bind(account).bind(instance).bind(name).bind(jiff::Timestamp::now().as_second()).execute(pool).await?;
		Ok(Self {
			id,
			start: Instant::now(),
			finished_ms: None,
		})
	}
	pub(crate) async fn checkpoint(&mut self, pool: &SqlitePool, finished: bool) -> Result<()> {
		let elapsed = self
			.finished_ms
			.unwrap_or_else(|| i64::try_from(self.start.elapsed().as_millis()).unwrap_or(i64::MAX));
		if finished {
			self.finished_ms = Some(elapsed);
		}
		sqlx::query(
			"UPDATE launcher_sessions SET elapsed_ms=MAX(elapsed_ms,?),finished=MAX(finished,?) WHERE id=?",
		)
		.bind(elapsed)
		.bind(finished)
		.bind(&self.id)
		.execute(pool)
		.await?;
		Ok(())
	}
}
#[derive(Serialize, sqlx::FromRow)]
pub struct InstanceTime {
	pub instance: String,
	pub name: String,
	pub elapsed_ms: i64,
	pub launches: i64,
}
#[derive(Serialize)]
pub struct AccountStatistics {
	pub elapsed_ms: i64,
	pub launches: i64,
	pub last_started: Option<i64>,
	pub last_session_ms: Option<i64>,
	pub instances: Vec<InstanceTime>,
}
impl Engine {
	pub async fn has_running_games(&self) -> bool {
		!self.running.lock().await.is_empty()
	}
	pub(crate) async fn checkpoint_games(&self) -> Result<()> {
		let mut running = self.running.lock().await;
		let mut ended = Vec::new();
		for (id, process) in running.iter_mut() {
			let status = process.child.try_wait()?;
			let finished = status.is_some();
			process.session.checkpoint(&self.pool, finished).await?;
			if finished {
				if let Some(status) = status {
					if status.success() {
						tracing::info!(
							"Minecraft process finished with exit code {:?}",
							status.code()
						);
					} else {
						tracing::error!(
							"Minecraft process exited abnormally with exit code {:?}",
							status.code()
						);
					}
				}
				ended.push(id.clone());
			}
		}
		for id in ended {
			running.remove(&id);
		}
		Ok(())
	}
	pub async fn account_statistics(&self, account: &str) -> Result<AccountStatistics> {
		self.checkpoint_games().await?;
		let (elapsed_ms, launches): (i64, i64) = sqlx::query_as(
			"SELECT COALESCE(SUM(elapsed_ms),0),COUNT(*) FROM launcher_sessions WHERE account=?",
		)
		.bind(account)
		.fetch_one(&self.pool)
		.await?;
		let last: Option<(i64,i64)> = sqlx::query_as("SELECT started,elapsed_ms FROM launcher_sessions WHERE account=? ORDER BY started DESC,rowid DESC LIMIT 1").bind(account).fetch_optional(&self.pool).await?;
		let instances = sqlx::query_as("SELECT instance,MAX(name) AS name,SUM(elapsed_ms) AS elapsed_ms,COUNT(*) AS launches FROM launcher_sessions WHERE account=? GROUP BY instance ORDER BY elapsed_ms DESC,instance").bind(account).fetch_all(&self.pool).await?;
		Ok(AccountStatistics {
			elapsed_ms,
			launches,
			last_started: last.map(|l| l.0),
			last_session_ms: last.map(|l| l.1),
			instances,
		})
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	#[tokio::test]
	async fn checkpoints_are_idempotent_account_scoped_and_survive_reopen() {
		let dir = tempfile::tempdir().unwrap();
		let pool = sqlx::sqlite::SqlitePoolOptions::new()
			.max_connections(1)
			.connect("sqlite::memory:")
			.await
			.unwrap();
		let engine = Engine::open(dir.path().into(), pool.clone()).await.unwrap();
		assert_eq!(engine.account_statistics("a").await.unwrap().launches, 0);
		let mut session = SessionClock::begin(&pool, "a", "instance", "Pack")
			.await
			.unwrap();
		tokio::time::sleep(std::time::Duration::from_millis(20)).await;
		session.checkpoint(&pool, true).await.unwrap();
		let first = engine.account_statistics("a").await.unwrap();
		assert!(first.elapsed_ms >= 20);
		session.checkpoint(&pool, true).await.unwrap();
		assert_eq!(
			engine.account_statistics("a").await.unwrap().elapsed_ms,
			first.elapsed_ms
		);
		assert_eq!(engine.account_statistics("b").await.unwrap().launches, 0);
		drop(engine);
		let reopened = Engine::open(dir.path().into(), pool.clone()).await.unwrap();
		let saved = reopened.account_statistics("a").await.unwrap();
		assert_eq!(saved.launches, 1);
		assert_eq!(saved.elapsed_ms, first.elapsed_ms);
		assert_eq!(saved.instances[0].name, "Pack");
	}
	#[tokio::test]
	async fn interrupted_session_keeps_only_last_observed_duration() {
		let dir = tempfile::tempdir().unwrap();
		let pool = sqlx::sqlite::SqlitePoolOptions::new()
			.max_connections(1)
			.connect("sqlite::memory:")
			.await
			.unwrap();
		let engine = Engine::open(dir.path().into(), pool.clone()).await.unwrap();
		let mut session = SessionClock::begin(&pool, "a", "instance", "Pack")
			.await
			.unwrap();
		session.checkpoint(&pool, false).await.unwrap();
		let before = engine.account_statistics("a").await.unwrap().elapsed_ms;
		drop(engine);
		tokio::time::sleep(std::time::Duration::from_millis(20)).await;
		let reopened = Engine::open(dir.path().into(), pool.clone()).await.unwrap();
		assert_eq!(
			reopened.account_statistics("a").await.unwrap().elapsed_ms,
			before
		);
		assert_eq!(
			sqlx::query_scalar::<_, i64>("SELECT finished FROM launcher_sessions")
				.fetch_one(&pool)
				.await
				.unwrap(),
			1
		);
	}
}
