//! Opt-in network/desktop smoke matrix. Offline identity tests process launch, not Microsoft login.
use urod_launcher_core::{CreateInstance, Engine, LaunchIdentity, Loader};

#[tokio::test]
#[ignore = "downloads five Minecraft runtimes and opens game windows"]
async fn five_loader_install_and_launch_matrix() {
	let temporary = tempfile::tempdir().unwrap();
	let root = std::env::var_os("UROD_MATRIX_ROOT")
		.map(std::path::PathBuf::from)
		.unwrap_or_else(|| temporary.path().to_path_buf());
	let pool = sqlx::sqlite::SqlitePoolOptions::new()
		.max_connections(1)
		.connect("sqlite::memory:")
		.await
		.unwrap();
	let engine = Engine::open(root, pool).await.unwrap();
	let mut failures = Vec::new();
	for loader in [
		Loader::Vanilla,
		Loader::Forge,
		Loader::Neoforge,
		Loader::Fabric,
		Loader::Quilt,
	] {
		let outcome = tokio::time::timeout(std::time::Duration::from_secs(900), async {
			let version = if loader == Loader::Vanilla {
				None
			} else {
				let versions = engine.loader_versions(loader, "1.21.1").await?;
				Some(
					versions
						.iter()
						.find(|v| v.stable)
						.or_else(|| versions.first())
						.ok_or_else(|| {
							urod_launcher_core::Error::Invalid("no loader versions".into())
						})?
						.id
						.clone(),
				)
			};
			println!("MATRIX {loader:?}: selected {version:?}");
			let instance = engine
				.create_instance(CreateInstance {
					name: format!("matrix {loader:?}"),
					game_version: "1.21.1".into(),
					loader,
					loader_version: version,
					memory_mb: 4096,
					window_width: None,
					window_height: None,
					fullscreen: None,
					java_path: std::env::var("UROD_MATRIX_JAVA").ok(),
					jvm_args: String::new(),
				})
				.await?;
			let op = engine.begin("install_game", Some(&instance.id));
			let installed = engine.install_game(&instance.id, &op).await;
			op.finish(&installed);
			let installed = installed?;
			assert_eq!(installed.status, "ready");
			println!("MATRIX {loader:?}: installation passed");
			let game = engine
				.launch(
					&instance.id,
					LaunchIdentity {
						nickname: "UrodQA".into(),
						uuid: "88611cf2-09a6-3ea9-b10a-62faecf8157a".into(),
						access_token: "0".into(),
						user_type: "legacy".into(),
						xuid: None,
						authlib_injector: None,
					},
				)
				.await?;
			println!("MATRIX {loader:?}: pid {}", game.pid);
			tokio::time::sleep(std::time::Duration::from_secs(20)).await;
			let status = engine.instance(&instance.id).await?.status;
			let stop = engine.stop(&instance.id).await;
			if status != "running" {
				return Err(urod_launcher_core::Error::Invalid(format!(
					"game exited early; instance {}",
					instance.directory
				)));
			}
			stop?;
			Ok::<(), urod_launcher_core::Error>(())
		})
		.await;
		match outcome {
			Ok(Ok(())) => println!("MATRIX {loader:?}: PASS"),
			other => {
				let message = format!("MATRIX {loader:?}: {other:?}");
				println!("{message}");
				failures.push(message);
			}
		}
	}
	assert!(failures.is_empty(), "{}", failures.join("\n"));
}
