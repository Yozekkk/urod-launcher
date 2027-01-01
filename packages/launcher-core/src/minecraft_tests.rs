//! Deterministic runtime orchestration tests; the executable is a test process, not Minecraft.
use super::*;
#[cfg(unix)]
use serde_json::Value;
use serde_json::json;
#[cfg(unix)]
use sha1::{Digest, Sha1};
use std::io::Write;

#[test]
fn rules_and_argument_expansion_reject_unknown_features_and_preserve_order() {
	let rules: Vec<Rule> = serde_json::from_value(json!([
		{"action":"allow"}, {"action":"disallow","os":{"arch":"amd64"}}
	]))
	.unwrap();
	assert!(!rules_allow(&rules, "amd64"));
	assert!(rules_allow(&rules, "arm64"));
	let args: Vec<Argument> = serde_json::from_value(json!([
		"--name", "${name}", {"rules":[{"action":"allow","features":{"is_demo_user":true}}],"value":"--demo"},
		{"rules":[{"action":"allow"}],"value":["--path","${path}"]}
	])).unwrap();
	let values = HashMap::from([
		("name", "Test Player".into()),
		("path", "/a path/with spaces".into()),
	]);
	assert_eq!(
		expand_arguments(&args, &values, "amd64").unwrap(),
		["--name", "Test Player", "--path", "/a path/with spaces"]
	);
	assert!(substitute("${unknown}", &values).is_err());
}

fn archive(path: &Path, name: &str, symlink: bool) {
	let mut zip = zip::ZipWriter::new(std::fs::File::create(path).unwrap());
	let options = zip::write::SimpleFileOptions::default();
	if symlink {
		zip.add_symlink(name, "../../outside", options).unwrap();
	} else {
		zip.start_file(name, options).unwrap();
		zip.write_all(b"native bytes").unwrap();
	}
	zip.finish().unwrap();
}

#[test]
fn native_archives_reject_traversal_and_links_and_honor_exclusions() {
	let temp = tempfile::tempdir().unwrap();
	let jar = temp.path().join("natives.jar");
	let output = temp.path().join("output");
	std::fs::create_dir(&output).unwrap();
	for (name, link) in [("../outside", false), ("link.so", true)] {
		archive(&jar, name, link);
		assert!(extract_natives(&jar, &output, None).is_err(), "{name}");
		assert!(!temp.path().join("outside").exists());
	}
	archive(&jar, "META-INF/signature", false);
	extract_natives(&jar, &output, None).unwrap();
	assert!(!output.join("META-INF").exists());
	archive(&jar, "skip/library.so", false);
	extract_natives(&jar, &output, Some(&["skip/".into()])).unwrap();
	assert!(!output.join("skip").exists());
	archive(&jar, "library.so", false);
	extract_natives(&jar, &output, None).unwrap();
	assert_eq!(
		std::fs::read(output.join("library.so")).unwrap(),
		b"native bytes"
	);
}

#[cfg(unix)]
async fn prepared(corrupt: bool) -> (tempfile::TempDir, std::sync::Arc<Engine>, Instance) {
	use std::os::unix::fs::PermissionsExt;
	let dir = tempfile::tempdir().unwrap();
	let java = dir.path().join("test java");
	std::fs::write(&java, "#!/bin/sh\nif [ \"$1\" = '-XshowSettings:properties' ]; then\necho 'java.version = 21.0.1' >&2\necho 'os.arch = amd64' >&2\nelse\nprintf '%s\\n' \"$@\" > arguments.tmp\nmv arguments.tmp arguments.txt\necho 'token=synthetic-secret'\nexec sleep 30\nfi\n").unwrap();
	std::fs::set_permissions(&java, std::fs::Permissions::from_mode(0o755)).unwrap();
	let pool = sqlx::sqlite::SqlitePoolOptions::new()
		.max_connections(1)
		.connect("sqlite::memory:")
		.await
		.unwrap();
	let e = Engine::open(dir.path().join("launcher"), pool)
		.await
		.unwrap();
	let instance = e
		.create_instance(crate::CreateInstance {
			name: "test".into(),
			game_version: "1.21.1".into(),
			loader: Loader::Vanilla,
			loader_version: None,
			memory_mb: 1024,
			window_width: Some(854),
			window_height: Some(480),
			fullscreen: None,
			java_path: Some(java.to_string_lossy().into_owned()),
			jvm_args: String::new(),
		})
		.await
		.unwrap();
	let mut info: Value =
		serde_json::from_str(include_str!("../tests/fixtures/minecraft-1.21.1.json")).unwrap();
	let client = b"synthetic client artifact";
	let assets = b"{\"objects\":{}}";
	let artifact = |url: &str, bytes: &[u8]| json!({"url":url,"sha1":hex::encode(Sha1::digest(bytes)),"size":bytes.len()});
	info["downloads"] = json!({"client":artifact("https://piston-data.mojang.com/client",client)});
	info["assetIndex"] = artifact("https://piston-meta.mojang.com/assets", assets);
	info["assetIndex"]["id"] = json!("test");
	info["assetIndex"]["totalSize"] = json!(0);
	info["libraries"] = json!([]);
	info["logging"] = Value::Null;
	let bytes = serde_json::to_vec(&info).unwrap();
	let manifest = json!({"latest":{"release":"1.21.1","snapshot":"1.21.1"},"versions":[{"id":"1.21.1","type":"release","url":"https://piston-meta.mojang.com/version","sha1":hex::encode(Sha1::digest(&bytes)),"time":"2024-08-08T12:24:45Z","releaseTime":"2024-08-08T12:24:45Z","complianceLevel":1}]});
	e.downloads.fixture(
		daedalus::minecraft::VERSION_MANIFEST_URL,
		serde_json::to_vec(&manifest).unwrap(),
	);
	e.downloads
		.fixture("https://piston-meta.mojang.com/version", bytes);
	e.downloads
		.fixture("https://piston-meta.mojang.com/assets", assets.to_vec());
	e.downloads.fixture(
		"https://piston-data.mojang.com/client",
		if corrupt {
			b"corrupt".to_vec()
		} else {
			client.to_vec()
		},
	);
	(dir, e, instance)
}

#[cfg(all(unix, target_arch = "x86_64"))]
#[tokio::test]
async fn verified_install_launch_arguments_duplicate_launch_and_stop() {
	let (_dir, e, instance) = prepared(false).await;
	let op = e.begin("install_game", Some(&instance.id));
	let installed = e.install_game(&instance.id, &op).await.unwrap();
	assert_eq!(installed.status, "ready");
	let identity = || LaunchIdentity {
		nickname: "TestPlayer".into(),
		uuid: "12345678-1234-4234-9234-123456789abc".into(),
		access_token: "synthetic-secret".into(),
		user_type: "msa".into(),
		xuid: None,
		authlib_injector: None,
	};
	let running = e.launch(&instance.id, identity()).await.unwrap();
	assert!(running.pid > 0);
	assert!(e.launch(&instance.id, identity()).await.is_err());
	let args_path = Path::new(&installed.directory).join("arguments.txt");
	tokio::time::timeout(std::time::Duration::from_secs(3), async {
		loop {
			if let Ok(args) = tokio::fs::read_to_string(&args_path).await {
				assert!(args.contains("-Xmx1024M"));
				assert!(args.contains("TestPlayer"));
				assert!(args.contains("854"));
				break;
			}
			tokio::task::yield_now().await;
		}
	})
	.await
	.unwrap();
	e.stop(&instance.id).await.unwrap();
	assert_eq!(e.instance(&instance.id).await.unwrap().status, "ready");
}

#[cfg(all(unix, target_arch = "x86_64"))]
#[tokio::test]
async fn corrupt_download_and_cancelled_install_never_mark_ready() {
	let (_dir, e, instance) = prepared(true).await;
	let op = e.begin("install_game", Some(&instance.id));
	assert!(e.install_game(&instance.id, &op).await.is_err());
	assert_eq!(e.instance(&instance.id).await.unwrap().status, "created");
	assert!(!e.root.join("minecraft/versions/1.21.1.jar").exists());
	e.downloads.cancel(&op.snapshot().id).unwrap();
	assert!(matches!(
		e.install_game(&instance.id, &op).await,
		Err(Error::Cancelled)
	));
}

#[test]
fn every_optional_feature_and_platform_rule_is_respected() {
	for feature in [
		"is_demo_user",
		"has_custom_resolution",
		"has_quick_plays_support",
		"is_quick_play_singleplayer",
		"is_quick_play_multiplayer",
		"is_quick_play_realms",
	] {
		for enabled in [false, true] {
			let rules: Vec<Rule> =
				serde_json::from_value(json!([{"action":"allow","features":{feature:enabled}}]))
					.unwrap();
			assert_eq!(
				rules_allow(&rules, "amd64"),
				!enabled,
				"{feature}={enabled}"
			);
		}
	}
	let native = match std::env::consts::OS {
		"macos" => "osx",
		name => name,
	};
	for (declared, actual, expected) in [
		("amd64", "amd64", true),
		("x86_64", "amd64", true),
		("arm64", "amd64", false),
		("amd64", "arm64", false),
	] {
		let rules: Vec<Rule> = serde_json::from_value(
			json!([{"action":"allow","os":{"name":native,"arch":declared}}]),
		)
		.unwrap();
		assert_eq!(rules_allow(&rules, actual), expected, "{declared}/{actual}");
	}
	let foreign = if native == "windows" {
		"linux"
	} else {
		"windows"
	};
	let rules: Vec<Rule> =
		serde_json::from_value(json!([{"action":"allow","os":{"name":foreign,"arch":"amd64"}}]))
			.unwrap();
	assert!(!rules_allow(&rules, "amd64"));
	let rules: Vec<Rule> = serde_json::from_value(
		json!([{"action":"allow"},{"action":"disallow","os":{"name":foreign}}]),
	)
	.unwrap();
	assert!(rules_allow(&rules, "amd64"));
}

#[test]
fn quick_launch_uses_the_arguments_of_the_game_version() {
	use crate::LaunchTarget;
	let modern: Vec<Argument> = serde_json::from_value(json!([
		{"rules":[{"action":"allow","features":{"is_quick_play_singleplayer":true}}],"value":["--quickPlaySingleplayer","${quickPlaySingleplayer}"]}
	]))
	.unwrap();
	let run = |target: LaunchTarget, arguments: Option<&Vec<Argument>>| {
		let mut game = Vec::new();
		apply_launch_target(&mut game, &target, arguments).map(|()| game)
	};
	let world = || LaunchTarget::World("Мой мир".into());
	let server = || LaunchTarget::Server("example.org:7".into());
	assert_eq!(
		run(world(), Some(&modern)).unwrap(),
		["--quickPlaySingleplayer", "Мой мир"]
	);
	assert_eq!(
		run(server(), Some(&modern)).unwrap(),
		["--quickPlayMultiplayer", "example.org:7"]
	);
	assert!(run(world(), None).is_err());
	assert_eq!(
		run(server(), None).unwrap(),
		["--server", "example.org", "--port", "7"]
	);
	assert!(run(LaunchTarget::Server("--demo".into()), None).is_err());
}
