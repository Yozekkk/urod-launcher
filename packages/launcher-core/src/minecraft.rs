//! Minecraft metadata, loader merging and argument substitutions adapted from Modrinth's launcher.
use crate::{
	Engine, Error, GameVersion, Instance, JavaRuntime, LaunchIdentity, Loader, LoaderVersion,
	Operation, Result, RunningGame,
};
use daedalus::minecraft::{
	Argument, ArgumentType, ArgumentValue, DownloadType, Os, Rule, RuleAction, VersionInfo,
	VersionManifest,
};
use futures_util::{StreamExt, TryStreamExt, stream};
use std::{
	collections::HashMap,
	path::{Path, PathBuf},
	process::Stdio,
};
impl Engine {
	pub async fn game_versions(&self) -> Result<Vec<GameVersion>> {
		let manifest: VersionManifest = self
			.read_json(daedalus::minecraft::VERSION_MANIFEST_URL, "metadata")
			.await?;
		Ok(manifest
			.versions
			.into_iter()
			.map(|v| GameVersion {
				id: v.id,
				kind: v.type_.as_str().into(),
				release_time: v.release_time.to_string(),
			})
			.collect())
	}
	async fn loader_manifest(
		&self,
		loader: Loader,
		op: &Operation,
	) -> Result<daedalus::modded::Manifest> {
		let key = if loader == Loader::Neoforge {
			"neo"
		} else {
			loader.key()
		};
		let metadata = daedalus::modded::loader_manifest_metadata(key);
		self.downloads
			.json(
				&format!("https://launcher-meta.modrinth.com/{}", metadata.path),
				op,
			)
			.await
	}
	pub async fn loader_versions(
		&self,
		loader: Loader,
		game_version: &str,
	) -> Result<Vec<LoaderVersion>> {
		if loader == Loader::Vanilla {
			return Ok(Vec::new());
		}
		let op = self.begin("loader_versions", None);
		let result = async {
			let manifest = self.loader_manifest(loader, &op).await?;
			let versions = loader_matches(&manifest, game_version)?;
			Ok(versions
				.into_iter()
				.map(|v| LoaderVersion {
					id: v.id,
					stable: v.stable,
				})
				.collect())
		}
		.await;
		op.finish(&result);
		result
	}
	pub(crate) async fn version_info(
		&self,
		instance: &Instance,
		op: &Operation,
	) -> Result<VersionInfo> {
		let manifest: VersionManifest = self
			.downloads
			.json(daedalus::minecraft::VERSION_MANIFEST_URL, op)
			.await?;
		let version = manifest
			.versions
			.iter()
			.find(|v| v.id == instance.game_version)
			.ok_or_else(|| {
				Error::Invalid("Minecraft version not found in official metadata".into())
			})?;
		let bytes = self
			.downloads
			.bytes(&version.url, 32 * 1024 * 1024, op)
			.await?;
		crate::download::verify(&bytes, &version.sha1, "sha1")?;
		let mut info: VersionInfo = serde_json::from_slice(&bytes)?;
		if instance.loader != Loader::Vanilla {
			let partial: daedalus::modded::PartialVersionInfo =
				if instance.loader == Loader::Neoforge {
					self.neoforge_installer_info(instance, op).await?
				} else {
					let manifest = self.loader_manifest(instance.loader, op).await?;
					let versions = loader_matches(&manifest, &instance.game_version)?;
					let selected = versions
						.into_iter()
						.find(|v| Some(v.id.as_str()) == instance.loader_version.as_deref())
						.ok_or_else(|| {
							Error::Invalid(
							"loader version is incompatible with the selected Minecraft version".into(),
						)
						})?;
					self.downloads.json(&selected.url, op).await?
				};
			info = daedalus::modded::merge_partial_version(partial, info);
		}
		Ok(info)
	}
	async fn neoforge_installer_info(
		&self,
		instance: &Instance,
		op: &Operation,
	) -> Result<daedalus::modded::PartialVersionInfo> {
		let version = instance
			.loader_version
			.as_deref()
			.ok_or_else(|| Error::Invalid("NeoForge version is missing".into()))?;
		if version.is_empty()
			|| version.len() > 64
			|| !version
				.bytes()
				.all(|byte| byte.is_ascii_alphanumeric() || byte == b'.' || byte == b'-')
		{
			return Err(Error::Invalid("invalid NeoForge version".into()));
		}
		let base = format!(
			"https://maven.neoforged.net/releases/net/neoforged/neoforge/{version}/neoforge-{version}-installer.jar"
		);
		let expected = String::from_utf8(
			self.downloads
				.bytes(&format!("{base}.sha256"), 1024, op)
				.await?,
		)
		.map_err(|_| Error::Invalid("NeoForge checksum is invalid".into()))?;
		let expected = expected.split_whitespace().next().unwrap_or("");
		if expected.len() != 64 || !expected.bytes().all(|byte| byte.is_ascii_hexdigit()) {
			return Err(Error::Invalid("NeoForge checksum is invalid".into()));
		}
		let path = self
			.root
			.join("minecraft/installers")
			.join(format!("neoforge-{version}-installer.jar"));
		if crate::download::verify_file(&path, expected, "sha256", 0)
			.await
			.is_err()
		{
			let bytes = self.downloads.bytes(&base, 64 * 1024 * 1024, op).await?;
			crate::download::verify(&bytes, expected, "sha256")?;
			tokio::fs::create_dir_all(
				path.parent()
					.ok_or_else(|| Error::Invalid("installer path has no parent".into()))?,
			)
			.await?;
			let temporary = path.with_extension("jar.next");
			tokio::fs::write(&temporary, bytes).await?;
			tokio::fs::rename(temporary, &path).await?;
		}
		let (mut partial, mut data, bytes) = {
			let mut archive = zip::ZipArchive::new(std::fs::File::open(&path)?)?;
			let (version_json, profile) = {
				let mut read_json = |name: &str| -> Result<serde_json::Value> {
					use std::io::Read;
					let entry = archive.by_name(name)?;
					if entry.size() > 16 * 1024 * 1024 {
						return Err(Error::Invalid(
							"NeoForge installer metadata exceeds limit".into(),
						));
					}
					let mut bytes = Vec::with_capacity(entry.size() as usize);
					entry.take(16 * 1024 * 1024 + 1).read_to_end(&mut bytes)?;
					Ok(serde_json::from_slice(&bytes)?)
				};
				(
					read_json("version.json")?,
					read_json("install_profile.json")?,
				)
			};
			if version_json["inheritsFrom"] != instance.game_version
				|| profile["minecraft"] != instance.game_version
				|| profile["version"] != format!("neoforge-{version}")
			{
				return Err(Error::Invalid(
					"NeoForge installer targets a different Minecraft version".into(),
				));
			}
			let mut partial: daedalus::modded::PartialVersionInfo =
				serde_json::from_value(version_json)?;
			let mut profile_libraries: Vec<daedalus::minecraft::Library> =
				serde_json::from_value(profile["libraries"].clone())?;
			for mut library in profile_libraries.drain(..) {
				if !partial
					.libraries
					.iter()
					.any(|existing| existing.name == library.name)
				{
					library.include_in_classpath = false;
					partial.libraries.push(library);
				}
			}
			partial.processors = Some(serde_json::from_value(profile["processors"].clone())?);
			let data: std::collections::HashMap<String, daedalus::modded::SidedDataEntry> =
				serde_json::from_value(profile["data"].clone())?;
			let patch = archive.by_name("data/client.lzma")?;
			if patch.size() > 32 * 1024 * 1024 {
				return Err(Error::Invalid("NeoForge client patch exceeds limit".into()));
			}
			use std::io::Read;
			let mut bytes = Vec::with_capacity(patch.size() as usize);
			patch.take(32 * 1024 * 1024 + 1).read_to_end(&mut bytes)?;
			(partial, data, bytes)
		};
		let patch_path = self
			.root
			.join("minecraft/installers")
			.join(format!("neoforge-{version}-client.lzma"));
		tokio::fs::write(&patch_path, bytes).await?;
		let client = patch_path.to_string_lossy().into_owned();
		data.insert(
			"BINPATCH".into(),
			daedalus::modded::SidedDataEntry {
				client: client.clone(),
				server: client,
			},
		);
		partial.data = Some(data);
		Ok(partial)
	}
	pub async fn install_game(&self, instance_id: &str, op: &Operation) -> Result<Instance> {
		let _guard = self.mutation.lock().await;
		self.ensure_stopped(instance_id).await?;
		let mut instance = self.instance(instance_id).await?;
		let info = self.version_info(&instance, op).await?;
		let stored: Option<String> =
			sqlx::query_scalar("SELECT data FROM launcher_manifests WHERE instance_id=?")
				.bind(instance_id)
				.fetch_optional(&self.pool)
				.await?;
		let edition = stored
			.map(|s| serde_json::from_str::<crate::EditionManifest>(&s))
			.transpose()?;
		let required = edition.as_ref().map_or_else(
			|| info.java_version.as_ref().map_or(8, |j| j.major_version),
			|m| m.java.major,
		);
		let java = self.choose_java(&instance, required, op).await?;
		let runtime = self.root.join("minecraft");
		let libraries = runtime.join("libraries");
		let assets = runtime.join("assets");
		let natives = self
			.instance_path(instance_id)?
			.join(".urod-runtime/natives");
		tokio::fs::create_dir_all(&natives).await?;
		tokio::fs::create_dir_all(runtime.join("versions")).await?;
		let client = info
			.downloads
			.get(&DownloadType::Client)
			.ok_or_else(|| Error::Invalid("Minecraft metadata has no client artifact".into()))?;
		let client_path = runtime
			.join("versions")
			.join(format!("{}.jar", instance.game_version));
		self.downloads
			.file(
				&client.url,
				&client_path,
				&client.sha1,
				"sha1",
				client.size as u64,
				op,
			)
			.await?;
		let index_path = assets
			.join("indexes")
			.join(crate::files::safe_relative(&format!(
				"{}.json",
				info.asset_index.id
			))?);
		self.downloads
			.file(
				&info.asset_index.url,
				&index_path,
				&info.asset_index.sha1,
				"sha1",
				info.asset_index.size as u64,
				op,
			)
			.await?;
		let index: daedalus::minecraft::AssetsIndex =
			serde_json::from_slice(&tokio::fs::read(&index_path).await?)?;
		stream::iter(index.objects.into_values())
			.map(|asset| {
				let assets = assets.clone();
				async move {
					op.check()?;
					if asset.hash.len() != 40 || !asset.hash.chars().all(|c| c.is_ascii_hexdigit())
					{
						return Err(Error::Invalid("invalid asset hash".into()));
					}
					let prefix = &asset.hash[..2];
					self.downloads
						.file(
							&format!(
								"https://resources.download.minecraft.net/{prefix}/{}",
								asset.hash
							),
							&assets.join("objects").join(prefix).join(&asset.hash),
							&asset.hash,
							"sha1",
							asset.size as u64,
							op,
						)
						.await
				}
			})
			.buffer_unordered(6)
			.try_collect::<Vec<_>>()
			.await?;
		for library in &info.libraries {
			op.check()?;
			// Forge metadata includes server-only installer patches in the merged
			// library list. The desktop client never executes server processors.
			if instance.loader == Loader::Forge
				&& library
					.name
					.starts_with("com.modrinth.daedalus:forge-installer-extracts:")
				&& library.name.ends_with(":server@lzma")
			{
				continue;
			}
			if library
				.rules
				.as_deref()
				.is_some_and(|r| !rules_allow(r, &java.architecture))
				|| !library.downloadable
			{
				continue;
			}
			if let Some(artifact) = library.downloads.as_ref().and_then(|d| d.artifact.as_ref()) {
				if !artifact.url.is_empty() {
					let relative = artifact.path.clone().unwrap_or(
						daedalus::get_path_from_artifact(&library.name)
							.map_err(|e| Error::Invalid(e.to_string()))?,
					);
					self.downloads
						.file(
							&artifact.url,
							&libraries.join(crate::files::safe_relative(&relative)?),
							&artifact.sha1,
							"sha1",
							artifact.size as u64,
							op,
						)
						.await?;
				}
			} else {
				let relative = daedalus::get_path_from_artifact(&library.name)
					.map_err(|e| Error::Invalid(e.to_string()))?;
				let base = library_base(
					library
						.url
						.as_deref()
						.unwrap_or("https://libraries.minecraft.net/"),
					&library.name,
					instance.loader,
				);
				let url = format!(
					"{}{relative}",
					if base.ends_with('/') {
						base.to_string()
					} else {
						format!("{base}/")
					}
				);
				// The upstream Forge installer extract has no checksum sidecar.
				// Accept only this exact metadata-owned client patch, with a strict
				// byte limit. The Forge processor verifies its patched output SHA-1.
				if instance.loader == Loader::Forge
					&& library
						.name
						.starts_with("com.modrinth.daedalus:forge-installer-extracts:")
					&& library.name.ends_with(":client@lzma")
					&& base == "https://launcher-meta.modrinth.com/maven/"
				{
					let target = libraries.join(crate::files::safe_relative(&relative)?);
					let bytes = self.downloads.bytes(&url, 16 * 1024 * 1024, op).await?;
					if let Some(parent) = target.parent() {
						tokio::fs::create_dir_all(parent).await?;
					}
					let temporary =
						target.with_extension(format!("lzma.{}.part", uuid::Uuid::new_v4()));
					tokio::fs::write(&temporary, bytes).await?;
					if let Err(error) = tokio::fs::rename(&temporary, &target).await {
						let _ = tokio::fs::remove_file(&temporary).await;
						return Err(error.into());
					}
					continue;
				}
				let hash = if let Some(hash) = library.checksums.as_ref().and_then(|x| x.first()) {
					hash.clone()
				} else {
					String::from_utf8(
						self.downloads
							.bytes(&format!("{url}.sha1"), 4096, op)
							.await?,
					)
					.map_err(|_| Error::Invalid("library checksum is invalid".into()))?
					.split_whitespace()
					.next()
					.ok_or_else(|| Error::Invalid("library checksum is empty".into()))?
					.to_string()
				};
				self.downloads
					.file(
						&url,
						&libraries.join(crate::files::safe_relative(&relative)?),
						&hash,
						"sha1",
						0,
						op,
					)
					.await?;
			}
			if let Some((classifier, classifiers)) =
				library.natives_os_key_and_classifiers(&java.architecture)
			{
				let classifier = classifier.replace(
					"${arch}",
					if cfg!(target_pointer_width = "64") {
						"64"
					} else {
						"32"
					},
				);
				if let Some(native) = classifiers.get(&classifier) {
					let path = runtime
						.join("native-cache")
						.join(format!("{}.jar", native.sha1));
					self.downloads
						.file(
							&native.url,
							&path,
							&native.sha1,
							"sha1",
							native.size as u64,
							op,
						)
						.await?;
					extract_natives(
						&path,
						&natives,
						library.extract.as_ref().and_then(|e| e.exclude.as_deref()),
					)?;
				}
			}
		}
		if let Some(logging) = &info.logging {
			for config in logging.values() {
				match config {
					daedalus::minecraft::LoggingConfiguration::Log4j2Xml { file, .. } => {
						self.downloads
							.file(
								&file.url,
								&runtime
									.join("log-configs")
									.join(crate::files::safe_relative(&file.id)?),
								&file.sha1,
								"sha1",
								file.size as u64,
								op,
							)
							.await?;
					}
				}
			}
		}
		self.run_processors(&info, &java, &libraries, &client_path, &instance, op)
			.await?;
		op.check()?;
		let path = self
			.instance_path(instance_id)?
			.join(".urod-runtime/version.json");
		let temporary = path.with_extension("next");
		tokio::fs::write(&temporary, serde_json::to_vec(&info)?).await?;
		tokio::fs::rename(temporary, path).await?;
		instance.status = "ready".into();
		self.save_instance(&instance).await?;
		Ok(instance)
	}
	async fn run_processors(
		&self,
		info: &VersionInfo,
		java: &JavaRuntime,
		libraries: &Path,
		client: &Path,
		instance: &Instance,
		op: &Operation,
	) -> Result<()> {
		let Some(processors) = &info.processors else {
			return Ok(());
		};
		let mut data: HashMap<String, String> = info
			.data
			.as_ref()
			.map(|d| {
				d.iter()
					.map(|(k, v)| (k.clone(), v.client.clone()))
					.collect()
			})
			.unwrap_or_default();
		data.extend([
			("SIDE".into(), "client".into()),
			("MINECRAFT_JAR".into(), client.to_string_lossy().into()),
			("MINECRAFT_VERSION".into(), instance.game_version.clone()),
			("ROOT".into(), instance.directory.clone()),
			("LIBRARY_DIR".into(), libraries.to_string_lossy().into()),
		]);
		for (index, processor) in processors.iter().enumerate() {
			op.check()?;
			if processor
				.sides
				.as_ref()
				.is_some_and(|s| !s.iter().any(|v| v == "client"))
			{
				continue;
			}
			let jar = libraries.join(
				daedalus::get_path_from_artifact(&processor.jar)
					.map_err(|e| Error::Invalid(e.to_string()))?,
			);
			let mut archive = zip::ZipArchive::new(std::fs::File::open(&jar)?)?;
			let mut manifest = String::new();
			use std::io::Read;
			archive
				.by_name("META-INF/MANIFEST.MF")?
				.take(65536)
				.read_to_string(&mut manifest)?;
			let main = manifest
				.lines()
				.find_map(|l| l.strip_prefix("Main-Class:").map(str::trim))
				.ok_or_else(|| Error::Invalid("loader processor has no main class".into()))?;
			let cp = processor
				.classpath
				.iter()
				.chain(std::iter::once(&processor.jar))
				.map(|a| {
					daedalus::get_path_from_artifact(a)
						.map(|p| libraries.join(p).to_string_lossy().into_owned())
						.map_err(|e| Error::Invalid(e.to_string()))
				})
				.collect::<Result<Vec<_>>>()?
				.join(separator());
			let args = processor
				.args
				.iter()
				.map(|a| processor_argument(a, &data, libraries))
				.collect::<Result<Vec<_>>>()?;
			op.progress(
				"loader_processors",
				index as u64,
				processors.len() as u64,
				"Running loader installation processors",
			);
			let mut command = tokio::process::Command::new(&java.path);
			command
				.arg("-cp")
				.arg(cp)
				.arg(main)
				.args(args)
				.current_dir(&instance.directory)
				.stdout(Stdio::null())
				.stderr(Stdio::null())
				.kill_on_drop(true);
			#[cfg(windows)]
			command.creation_flags(0x08000000);
			let mut child = command.spawn()?;
			loop {
				op.check()?;
				if let Some(status) = child.try_wait()? {
					if !status.success() {
						return Err(Error::Invalid(
							"loader processor failed; installation was not marked ready".into(),
						));
					}
					break;
				}
				tokio::time::sleep(std::time::Duration::from_millis(100)).await;
			}
			if let Some(outputs) = &processor.outputs {
				for (path, hash) in outputs {
					let path = processor_argument(path, &data, libraries)?;
					let hash = processor_argument(hash, &data, libraries)?;
					let hash = processor_output_hash(&hash)?;
					crate::download::verify_file(Path::new(&path), hash, "sha1", 0)
						.await
						.map_err(|error| {
							Error::Invalid(format!(
								"loader processor {index} output verification failed: {error}"
							))
						})?;
				}
			}
		}
		Ok(())
	}
	pub async fn launch(&self, instance_id: &str, identity: LaunchIdentity) -> Result<RunningGame> {
		self.launch_with_java_paths(instance_id, identity, &std::collections::BTreeMap::new())
			.await
	}
	pub async fn launch_with_java_paths(
		&self,
		instance_id: &str,
		identity: LaunchIdentity,
		java_paths: &std::collections::BTreeMap<u32, String>,
	) -> Result<RunningGame> {
		self.launch_with_options(instance_id, identity, java_paths, None, None, None)
			.await
	}
	pub async fn launch_with_options(
		&self,
		instance_id: &str,
		identity: LaunchIdentity,
		java_paths: &std::collections::BTreeMap<u32, String>,
		window_size: Option<(u32, u32)>,
		fullscreen: Option<bool>,
		target: Option<crate::LaunchTarget>,
	) -> Result<RunningGame> {
		let _guard = self.mutation.lock().await;
		self.ensure_stopped(instance_id).await?;
		let mut instance = self.instance(instance_id).await?;
		if instance.memory_mb > crate::resources::memory_budget().maximum_mb {
			return Err(Error::Invalid(
				"Minecraft RAM exceeds the safe limit for this computer".into(),
			));
		}
		let window_size = instance
			.window_width
			.zip(instance.window_height)
			.or(window_size);
		let fullscreen = instance.fullscreen.or(fullscreen);
		if instance.status != "ready" {
			return Err(Error::Invalid(
				"install Minecraft before launching this instance".into(),
			));
		}
		if window_size.is_some_and(|(width, height)| {
			!(320..=7680).contains(&width) || !(240..=4320).contains(&height)
		}) {
			return Err(Error::Invalid("Invalid Minecraft window dimensions".into()));
		}
		let info: VersionInfo = serde_json::from_slice(
			&tokio::fs::read(
				self.instance_path(instance_id)?
					.join(".urod-runtime/version.json"),
			)
			.await?,
		)?;
		let stored: Option<String> =
			sqlx::query_scalar("SELECT data FROM launcher_manifests WHERE instance_id=?")
				.bind(instance_id)
				.fetch_optional(&self.pool)
				.await?;
		let edition = stored
			.map(|s| serde_json::from_str::<crate::EditionManifest>(&s))
			.transpose()?;
		let java_major = edition.as_ref().map_or_else(
			|| info.java_version.as_ref().map_or(8, |v| v.major_version),
			|m| m.java.major,
		);
		let mut java_instance = instance.clone();
		apply_default_java_path(&mut java_instance.java_path, java_major, java_paths);
		if let Some(m) = &edition
			&& (instance.memory_mb < m.memory.minimum_mb
				|| instance.memory_mb > m.memory.maximum_mb)
		{
			return Err(Error::Invalid(
				"RAM is outside this edition manifest bounds".into(),
			));
		}

		let java_op = self.begin("java", Some(instance_id));
		let resolved = self.choose_java(&java_instance, java_major, &java_op).await;
		java_op.finish(&resolved);
		let java = resolved?;
		let runtime = self.root.join("minecraft");
		let libraries = runtime.join("libraries");
		let natives = self
			.instance_path(instance_id)?
			.join(".urod-runtime/natives");
		let (natives, native_alias) = native_launch_path(natives)?;
		let mut classpath = Vec::new();
		for lib in &info.libraries {
			if !lib.include_in_classpath
				|| lib
					.rules
					.as_deref()
					.is_some_and(|r| !rules_allow(r, &java.architecture))
			{
				continue;
			}
			let relative = lib
				.downloads
				.as_ref()
				.and_then(|d| d.artifact.as_ref())
				.and_then(|d| d.path.clone())
				.unwrap_or(
					daedalus::get_path_from_artifact(&lib.name)
						.map_err(|e| Error::Invalid(e.to_string()))?,
				);
			let path = libraries.join(crate::files::safe_relative(&relative)?);
			if path.exists() {
				classpath.push(path.to_string_lossy().into_owned());
			} else if lib.natives.is_none() {
				return Err(Error::Invalid(format!(
					"missing runtime library {}",
					lib.name
				)));
			}
		}
		classpath.push(
			runtime
				.join("versions")
				.join(format!("{}.jar", instance.game_version))
				.to_string_lossy()
				.into_owned(),
		);
		let substitutions = SecretMap(HashMap::from([
			("natives_directory", natives.to_string_lossy().into_owned()),
			(
				"library_directory",
				libraries.to_string_lossy().into_owned(),
			),
			("classpath", classpath.join(separator())),
			("classpath_separator", separator().into()),
			("launcher_name", "Urod Launcher".into()),
			("launcher_version", env!("CARGO_PKG_VERSION").into()),
			("version_name", info.id.clone()),
			("auth_player_name", identity.nickname.clone()),
			("auth_uuid", identity.uuid.replace('-', "")),
			("uuid", identity.uuid.replace('-', "")),
			("auth_access_token", identity.access_token.clone()),
			("auth_session", identity.access_token.clone()),
			("accessToken", identity.access_token.clone()),
			(
				"auth_xuid",
				identity.xuid.clone().unwrap_or_else(|| "0".into()),
			),
			("clientid", "0".into()),
			("user_properties", "{}".into()),
			("user_type", identity.user_type.clone()),
			("game_directory", instance.directory.clone()),
			(
				"assets_root",
				runtime.join("assets").to_string_lossy().into_owned(),
			),
			(
				"game_assets",
				runtime.join("assets").to_string_lossy().into_owned(),
			),
			("assets_index_name", info.asset_index.id.clone()),
			("version_type", info.type_.as_str().into()),
		]));
		let mut jvm = if let Some(args) = info
			.arguments
			.as_ref()
			.and_then(|a| a.get(&ArgumentType::Jvm))
		{
			expand_arguments(args, &substitutions, &java.architecture)?
		} else {
			vec![
				format!("-Djava.library.path={}", natives.display()),
				"-cp".into(),
				classpath.join(separator()),
			]
		};
		if matches!(
			instance.loader,
			crate::Loader::Forge | crate::Loader::Neoforge
		) {
			// Forge and NeoForge supply a transformed Minecraft module. Keep the
			// inherited vanilla JAR for classpath compatibility, but exclude it
			// from ModLauncher's module discovery.
			ignore_vanilla_client_module(&mut jvm, &instance.game_version);
		}
		if let Some(agent) = identity.authlib_injector.as_ref() {
			if !Path::new(&agent).is_file() {
				return Err(Error::Invalid("Ely.by authlib-injector is missing".into()));
			}
			jvm.push(format!("-javaagent:{agent}=ely.by"));
		}
		let mut game = if let Some(args) = info
			.arguments
			.as_ref()
			.and_then(|a| a.get(&ArgumentType::Game))
		{
			expand_arguments(args, &substitutions, &java.architecture)?
		} else {
			info.minecraft_arguments
				.as_deref()
				.unwrap_or_default()
				.split_whitespace()
				.map(|x| substitute(x, &substitutions))
				.collect::<Result<Vec<_>>>()?
		};
		if let Some(m) = &edition {
			for argument in &m.launch.jvm_args {
				jvm.push(substitute(argument, &substitutions)?);
			}
			for argument in &m.launch.game_args {
				game.push(substitute(argument, &substitutions)?);
			}
		}
		jvm.extend(crate::jvm_args::parse(&instance.jvm_args)?);
		if let Some(target) = target {
			if let crate::LaunchTarget::World(folder) = &target {
				self.world_directory(instance_id, folder).await?;
			}
			let arguments = info
				.arguments
				.as_ref()
				.and_then(|arguments| arguments.get(&ArgumentType::Game));
			apply_launch_target(&mut game, &target, arguments)?;
		}
		if let Some((width, height)) = window_size {
			apply_window_size(&mut game, width, height);
		}
		if let Some(fullscreen) = fullscreen {
			apply_fullscreen_option(
				Path::new(&instance.directory).join("options.txt"),
				fullscreen,
			)
			.await?;
		}
		if let Some(logging) = info
			.logging
			.as_ref()
			.and_then(|v| v.get(&daedalus::minecraft::LoggingSide::Client))
		{
			let daedalus::minecraft::LoggingConfiguration::Log4j2Xml { file, argument, .. } =
				logging;
			let log_config = runtime.join("log-configs").join(&file.id);
			jvm.push(argument.replace("${path}", &log_config.to_string_lossy()));
		}
		jvm.retain(|argument| !argument.starts_with("-Xmx"));
		jvm.push(format!("-Xmx{}M", instance.memory_mb));
		let logs = self.instance_path(instance_id)?.join("logs");
		tokio::fs::create_dir_all(&logs).await?;
		let log_path = logs.join(format!(
			"launcher-{}.log",
			jiff::Timestamp::now().as_millisecond()
		));
		let jvm = zeroize::Zeroizing::new(jvm);
		let game = zeroize::Zeroizing::new(game);
		let mut command = tokio::process::Command::new(&java.path);
		command
			.args(jvm.iter())
			.arg(&info.main_class)
			.args(game.iter())
			.current_dir(&instance.directory)
			.stdout(Stdio::piped())
			.stderr(Stdio::piped());
		#[cfg(windows)]
		command.creation_flags(0x08000000);
		let mut child = command.spawn()?;
		let pid = child
			.id()
			.ok_or_else(|| Error::Invalid("game process did not start".into()))?;
		if let Some(stdout) = child.stdout.take() {
			capture_log(stdout, log_path.clone(), identity.access_token.clone());
		}
		if let Some(stderr) = child.stderr.take() {
			capture_log(stderr, log_path.clone(), identity.access_token.clone());
		}
		let session = match crate::statistics::SessionClock::begin(
			&self.pool,
			&identity.uuid,
			instance_id,
			&instance.name,
		)
		.await
		{
			Ok(session) => session,
			Err(error) => {
				let _ = child.kill().await;
				return Err(error);
			}
		};
		self.running.lock().await.insert(
			instance_id.into(),
			crate::GameProcess {
				child,
				session,
				native_alias,
			},
		);
		instance.last_played = Some(jiff::Timestamp::now().as_second());
		self.save_instance(&instance).await?;
		Ok(RunningGame {
			instance_id: instance_id.into(),
			pid,
			started_at: jiff::Timestamp::now().as_second(),
			log_path: log_path.to_string_lossy().into(),
		})
	}
	pub async fn game_log_tail(&self, instance_id: &str) -> Result<String> {
		Ok(crate::diagnostics::redact(&sanitize_game_log(
			&readable_game_log(&self.read_latest_log(instance_id, 32_768).await?),
		)))
	}
	/// The latest log without secrets, long enough to explain a crash.
	pub(crate) async fn clean_game_log(&self, instance_id: &str) -> Result<String> {
		let text = self.read_latest_log(instance_id, 8 * 1024 * 1024).await?;
		// Redaction limits its input, so a long log is cleaned line by line.
		Ok(sanitize_game_log(&readable_game_log(&text))
			.lines()
			.map(crate::diagnostics::redact)
			.collect::<Vec<_>>()
			.join("\n"))
	}
	async fn read_latest_log(&self, instance_id: &str, limit: u64) -> Result<String> {
		use tokio::io::{AsyncReadExt, AsyncSeekExt};
		self.instance(instance_id).await?;
		let directory = self.instance_path(instance_id)?.join("logs");
		let metadata = match tokio::fs::symlink_metadata(&directory).await {
			Ok(metadata) => metadata,
			Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(String::new()),
			Err(error) => return Err(error.into()),
		};
		if metadata.file_type().is_symlink() || !metadata.is_dir() {
			return Err(Error::Invalid("Unsafe game log directory".into()));
		}
		let mut entries = tokio::fs::read_dir(&directory).await?;
		let mut latest: Option<(String, PathBuf)> = None;
		for _ in 0..1024 {
			let Some(entry) = entries.next_entry().await? else {
				break;
			};
			let name = entry.file_name();
			let Some(name) = name.to_str() else { continue };
			if !name.starts_with("launcher-") || !name.ends_with(".log") {
				continue;
			}
			if latest
				.as_ref()
				.is_none_or(|(current, _)| name > current.as_str())
			{
				latest = Some((name.to_string(), entry.path()));
			}
		}
		let Some((_, path)) = latest else {
			return Ok(String::new());
		};
		let metadata = tokio::fs::symlink_metadata(&path).await?;
		if metadata.file_type().is_symlink() || !metadata.is_file() {
			return Err(Error::Invalid("Unsafe game log file".into()));
		}
		let mut file = tokio::fs::File::open(path).await?;
		let start = metadata.len().saturating_sub(limit);
		file.seek(std::io::SeekFrom::Start(start)).await?;
		let mut bytes = Vec::with_capacity((metadata.len() - start) as usize);
		file.take(limit).read_to_end(&mut bytes).await?;
		let text = String::from_utf8_lossy(&bytes);
		Ok(if start == 0 {
			text.into_owned()
		} else {
			text.split_once('\n')
				.map_or_else(String::new, |(_, rest)| rest.into())
		})
	}
	pub async fn prepare_ely_runtime(&self, op: &Operation) -> Result<String> {
		let release: serde_json::Value = self
			.downloads
			.json(
				"https://api.github.com/repos/yushijinhun/authlib-injector/releases/latest",
				op,
			)
			.await?;
		let assets = release["assets"]
			.as_array()
			.ok_or_else(|| Error::Invalid("authlib-injector release has no assets".into()))?;
		let asset = assets
			.iter()
			.find(|a| {
				a["name"]
					.as_str()
					.is_some_and(|n| n.starts_with("authlib-injector-") && n.ends_with(".jar"))
			})
			.ok_or_else(|| Error::Invalid("official authlib-injector JAR not found".into()))?;
		let name = asset["name"]
			.as_str()
			.ok_or_else(|| Error::Invalid("authlib-injector filename missing".into()))?;
		if !path_util::is_safe_file_name(name) {
			return Err(Error::Invalid("unsafe authlib-injector filename".into()));
		}
		let hash=asset["digest"].as_str().and_then(|s|s.strip_prefix("sha256:")).ok_or_else(||Error::Invalid("official authlib-injector release has no SHA256 digest; configure a verified release before Ely.by launch".into()))?;
		if hash.len() != 64 {
			return Err(Error::Invalid("invalid authlib-injector digest".into()));
		}
		let url = asset["browser_download_url"]
			.as_str()
			.filter(|u| {
				u.starts_with("https://github.com/yushijinhun/authlib-injector/releases/download/")
			})
			.ok_or_else(|| Error::Invalid("unexpected authlib-injector download origin".into()))?;
		let size = asset["size"]
			.as_u64()
			.filter(|s| *s < 16 * 1024 * 1024)
			.ok_or_else(|| Error::Invalid("authlib-injector exceeds safe size".into()))?;
		let path = self.root.join("java-agents").join(name);
		self.downloads
			.file(url, &path, hash, "sha256", size, op)
			.await?;
		let mut jar = zip::ZipArchive::new(std::fs::File::open(&path)?)?;
		let mut manifest = String::new();
		use std::io::Read;
		jar.by_name("META-INF/MANIFEST.MF")?
			.take(65536)
			.read_to_string(&mut manifest)?;
		if !manifest.contains("Premain-Class:") {
			return Err(Error::Invalid(
				"authlib-injector JAR has no Java agent entrypoint".into(),
			));
		}
		Ok(path.to_string_lossy().into())
	}
	pub async fn stop(&self, instance_id: &str) -> Result<()> {
		if let Some(mut child) = self.running.lock().await.remove(instance_id) {
			child.child.kill().await?;
			child.child.wait().await?;
			child.session.checkpoint(&self.pool, true).await?;
			Ok(())
		} else {
			Err(Error::Invalid("this instance is not running".into()))
		}
	}
}
fn native_launch_path(path: PathBuf) -> Result<(PathBuf, Option<tempfile::TempDir>)> {
	// LWJGL 3.2.x encodes Linux dlopen paths as ASCII. Keep a private ASCII alias
	// alive for the child without moving an instance or changing its user files.
	#[cfg(target_os = "linux")]
	if !path.as_os_str().is_ascii() {
		use std::os::unix::fs::PermissionsExt;
		let directory = tempfile::Builder::new()
			.prefix("urod-natives-")
			.permissions(std::fs::Permissions::from_mode(0o700))
			.tempdir_in("/tmp")?;
		let alias = directory.path().join("natives");
		std::os::unix::fs::symlink(std::fs::canonicalize(&path)?, &alias)?;
		return Ok((alias, Some(directory)));
	}
	Ok((path, None))
}

fn library_base<'a>(base: &'a str, coordinate: &str, loader: Loader) -> &'a str {
	if base != "https://launcher-meta.modrinth.com/maven/" {
		return base;
	}
	let group = coordinate.split(':').next().unwrap_or("");
	match group {
		"net.fabricmc" => "https://maven.fabricmc.net/",
		"org.ow2.asm" => "https://repo.maven.apache.org/maven2/",
		"org.quiltmc" => "https://maven.quiltmc.org/repository/release/",
		"net.minecraftforge" => "https://maven.minecraftforge.net/",
		g if g.starts_with("net.neoforged") => "https://maven.neoforged.net/releases/",
		"cpw.mods" if loader == Loader::Neoforge => "https://maven.neoforged.net/releases/",
		"cpw.mods" => "https://maven.minecraftforge.net/",
		_ => base,
	}
}

fn loader_matches(
	manifest: &daedalus::modded::Manifest,
	game: &str,
) -> Result<Vec<daedalus::modded::LoaderVersion>> {
	let version = manifest
		.game_versions
		.iter()
		.find(|v| v.id.replace(daedalus::modded::DUMMY_REPLACE_STRING, game) == game)
		.ok_or_else(|| Error::Invalid("loader does not support this Minecraft version".into()))?;
	if let Some(group) = &version.version_group {
		manifest
			.version_groups
			.iter()
			.find(|g| &g.id == group)
			.map(|g| g.loaders.clone())
			.ok_or_else(|| Error::Invalid("loader metadata has a missing version group".into()))
	} else {
		Ok(version.loaders.clone())
	}
}
/// Minecraft 1.20 introduced `--quickPlay…`; older versions only know `--server` and `--port`.
fn apply_launch_target(
	game: &mut Vec<String>,
	target: &crate::LaunchTarget,
	arguments: Option<&Vec<Argument>>,
) -> Result<()> {
	let quick_play = arguments.is_some_and(|arguments| {
		arguments.iter().any(|argument| {
			matches!(argument, Argument::Ruled { rules, .. } if rules.iter().any(|rule| {
				rule.features
					.as_ref()
					.is_some_and(|features| features.is_quick_play_singleplayer == Some(true))
			}))
		})
	});
	match target {
		crate::LaunchTarget::World(folder) if quick_play => {
			game.extend(["--quickPlaySingleplayer".into(), folder.clone()]);
		}
		crate::LaunchTarget::World(_) => {
			return Err(Error::Invalid(
				"сразу открыть мир можно только в Minecraft 1.20 и новее".into(),
			));
		}
		crate::LaunchTarget::Server(address) => {
			let (host, port) = crate::servers::parse_address(address)?;
			if quick_play {
				game.extend(["--quickPlayMultiplayer".into(), address.trim().into()]);
			} else {
				game.extend(["--server".into(), host, "--port".into(), port.to_string()]);
			}
		}
	}
	Ok(())
}
fn separator() -> &'static str {
	if cfg!(windows) { ";" } else { ":" }
}
fn rules_allow(rules: &[Rule], arch: &str) -> bool {
	let mut allow = false;
	for rule in rules {
		let os_match = rule.os.as_ref().is_none_or(|os| {
			os.name
				.as_ref()
				.is_none_or(|name| name.get_os() == Os::native())
				&& os
					.arch
					.as_ref()
					.is_none_or(|a| a == arch || (a == "x86_64" && arch == "amd64"))
		});
		let feature_match = rule.features.as_ref().is_none_or(|f| {
			!f.is_demo_user.unwrap_or(false)
				&& !f.has_custom_resolution.unwrap_or(false)
				&& !f.has_quick_plays_support.unwrap_or(false)
				&& !f.is_quick_play_singleplayer.unwrap_or(false)
				&& !f.is_quick_play_multiplayer.unwrap_or(false)
				&& !f.is_quick_play_realms.unwrap_or(false)
		});
		if os_match && feature_match {
			allow = matches!(rule.action, RuleAction::Allow);
		}
	}
	allow
}
fn substitute(arg: &str, values: &HashMap<&str, String>) -> Result<String> {
	let mut out = arg.to_string();
	for (key, value) in values {
		out = out.replace(&format!("${{{key}}}"), value);
	}
	if out.contains("${") {
		return Err(Error::Invalid(
			"Minecraft argument contains unsupported feature placeholders".into(),
		));
	}
	Ok(out)
}
fn expand_arguments(
	args: &[Argument],
	values: &HashMap<&str, String>,
	arch: &str,
) -> Result<Vec<String>> {
	let mut out = Vec::new();
	for arg in args {
		match arg {
			Argument::Normal(v) => out.push(substitute(v, values)?),
			Argument::Ruled { rules, value } if rules_allow(rules, arch) => match value {
				ArgumentValue::Single(v) => out.push(substitute(v, values)?),
				ArgumentValue::Many(vs) => {
					for v in vs {
						out.push(substitute(v, values)?);
					}
				}
			},
			_ => {}
		}
	}
	Ok(out)
}
fn processor_argument(
	arg: &str,
	data: &HashMap<String, String>,
	libraries: &Path,
) -> Result<String> {
	if let Some(artifact) = arg.strip_prefix('[').and_then(|s| s.strip_suffix(']')) {
		return Ok(libraries
			.join(
				daedalus::get_path_from_artifact(artifact)
					.map_err(|e| Error::Invalid(e.to_string()))?,
			)
			.to_string_lossy()
			.into());
	}
	let mut out = arg.to_string();
	for (k, v) in data {
		let value = if let Some(artifact) = v.strip_prefix('[').and_then(|s| s.strip_suffix(']')) {
			libraries
				.join(
					daedalus::get_path_from_artifact(artifact)
						.map_err(|e| Error::Invalid(e.to_string()))?,
				)
				.to_string_lossy()
				.into_owned()
		} else {
			v.clone()
		};
		out = out.replace(&format!("{{{k}}}"), &value);
	}
	Ok(out)
}
fn processor_output_hash(value: &str) -> Result<&str> {
	let hash = value
		.strip_prefix('\'')
		.and_then(|quoted| quoted.strip_suffix('\''))
		.unwrap_or(value);
	if hash.len() != 40 || !hash.bytes().all(|byte| byte.is_ascii_hexdigit()) {
		return Err(Error::Invalid(
			"invalid loader processor output hash".into(),
		));
	}
	Ok(hash)
}
fn ignore_vanilla_client_module(jvm: &mut [String], game_version: &str) {
	let vanilla_jar = format!("{game_version}.jar");
	for argument in jvm {
		if argument.starts_with("-DignoreList=")
			&& !argument.split(',').any(|part| part == vanilla_jar)
		{
			argument.push(',');
			argument.push_str(&vanilla_jar);
		}
	}
}
fn extract_natives(archive: &Path, directory: &Path, exclude: Option<&[String]>) -> Result<()> {
	let mut zip = zip::ZipArchive::new(std::fs::File::open(archive)?)?;
	if zip.len() > 10000 {
		return Err(Error::Invalid("native archive has too many entries".into()));
	}
	let mut total = 0u64;
	for index in 0..zip.len() {
		let mut file = zip.by_index(index)?;
		let name = file.name()?.into_owned();
		if file.is_dir()
			|| name.starts_with("META-INF/")
			|| exclude.is_some_and(|xs| xs.iter().any(|prefix| name.starts_with(prefix)))
		{
			continue;
		}
		if file.unix_mode().is_some_and(|m| m & 0o170000 == 0o120000) {
			return Err(Error::Invalid("native archive contains symlink".into()));
		}
		total = total.saturating_add(file.size());
		if total > 512 * 1024 * 1024 {
			return Err(Error::Invalid("native archive too large".into()));
		}
		let path = crate::files::contained(directory, &name)?;
		if let Some(parent) = path.parent() {
			std::fs::create_dir_all(parent)?;
		}
		let mut out = std::fs::File::create(path)?;
		std::io::copy(&mut file, &mut out)?;
	}
	Ok(())
}
fn readable_game_log(input: &str) -> String {
	static EVENT: std::sync::OnceLock<regex::Regex> = std::sync::OnceLock::new();
	let pattern = EVENT.get_or_init(|| {
		regex::Regex::new(
			r#"(?s)<log4j:Event\b[^>]*\blevel="([^"]+)"[^>]*>.*?<log4j:Message><!\[CDATA\[(.*?)\]\]></log4j:Message>.*?</log4j:Event>"#,
		)
		.expect("constant game log event pattern")
	});
	pattern
		.replace_all(input, |captures: &regex::Captures<'_>| {
			format!("[{}] {}", &captures[1], &captures[2])
		})
		.into_owned()
}

fn apply_window_size(args: &mut Vec<String>, width: u32, height: u32) {
	for option in ["--width", "--height"] {
		let mut index = 0;
		while index < args.len() {
			if args[index] == option {
				args.remove(index);
				if index < args.len() && !args[index].starts_with("--") {
					args.remove(index);
				}
			} else {
				index += 1;
			}
		}
	}
	args.extend(["--width".into(), width.to_string()]);
	args.extend(["--height".into(), height.to_string()]);
}

async fn apply_fullscreen_option(path: std::path::PathBuf, fullscreen: bool) -> Result<()> {
	let original = match tokio::fs::read_to_string(&path).await {
		Ok(text) => text,
		Err(error) if error.kind() == std::io::ErrorKind::NotFound => String::new(),
		Err(error) => return Err(error.into()),
	};
	let updated = fullscreen_options_text(&original, fullscreen);
	if updated != original {
		let temporary = path.with_file_name(format!("options.txt.{}.tmp", uuid::Uuid::new_v4()));
		tokio::fs::write(&temporary, updated).await?;
		if let Err(error) = tokio::fs::rename(&temporary, path).await {
			let _ = tokio::fs::remove_file(temporary).await;
			return Err(error.into());
		}
	}
	Ok(())
}

fn fullscreen_options_text(original: &str, fullscreen: bool) -> String {
	let value = if fullscreen { "true" } else { "false" };
	let mut updated = String::with_capacity(original.len() + 16);
	let mut found = false;
	for line in original.split_inclusive('\n') {
		let content = line.trim_end_matches(['\r', '\n']);
		if content.starts_with("fullscreen:") {
			found = true;
			let ending = &line[content.len()..];
			updated.push_str("fullscreen:");
			updated.push_str(value);
			updated.push_str(ending);
		} else {
			updated.push_str(line);
		}
	}
	if !found {
		if !updated.is_empty() && !updated.ends_with('\n') {
			updated.push('\n');
		}
		updated.push_str("fullscreen:");
		updated.push_str(value);
		updated.push('\n');
	}
	updated
}

fn sanitize_game_log(input: &str) -> String {
	static SECRET: std::sync::OnceLock<regex::Regex> = std::sync::OnceLock::new();
	let pattern = SECRET.get_or_init(|| {
		regex::Regex::new(
			r#"(?i)\b(access[_-]?token|refresh[_-]?token|authorization|password|session[_-]?id)\b["']?(?:\s*[:=]\s*|\s+)(?:Bearer\s+)?["']?[^\s"',;]+"#,
		)
		.expect("constant log redaction pattern")
	});
	pattern.replace_all(input, "$1=[redacted]").into_owned()
}

fn redact_identity_token(line: &str, token: &str) -> String {
	if token.is_empty() || token == "0" {
		line.to_owned()
	} else {
		line.replace(token, "[redacted]")
	}
}

fn capture_log<R: tokio::io::AsyncRead + Unpin + Send + 'static>(
	reader: R,
	path: PathBuf,
	token: String,
) {
	tokio::spawn(async move {
		use tokio::io::{AsyncBufReadExt, AsyncWriteExt};
		let token = zeroize::Zeroizing::new(token);
		let mut reader = tokio::io::BufReader::new(reader);
		let mut line = String::new();
		let Ok(mut file) = tokio::fs::OpenOptions::new()
			.append(true)
			.create(true)
			.open(path)
			.await
		else {
			return;
		};
		loop {
			line.clear();
			match reader.read_line(&mut line).await {
				Ok(0) | Err(_) => break,
				Ok(_) => {
					let safe =
						crate::diagnostics::redact(&redact_identity_token(&line, token.as_str()));
					if file.write_all(safe.as_bytes()).await.is_err() {
						break;
					}
				}
			}
		}
	});
}
struct SecretMap(HashMap<&'static str, String>);
impl std::ops::Deref for SecretMap {
	type Target = HashMap<&'static str, String>;
	fn deref(&self) -> &Self::Target {
		&self.0
	}
}
impl Drop for SecretMap {
	fn drop(&mut self) {
		use zeroize::Zeroize;
		for value in self.0.values_mut() {
			value.zeroize();
		}
	}
}

fn apply_default_java_path(
	instance_path: &mut Option<String>,
	required: u32,
	java_paths: &std::collections::BTreeMap<u32, String>,
) {
	if instance_path.as_deref().is_none_or(str::is_empty)
		&& let Some(path) = java_paths
			.get(&required)
			.filter(|path| !path.trim().is_empty())
	{
		*instance_path = Some(path.clone());
	}
}

#[cfg(test)]
mod tests {
	#[test]
	fn fullscreen_option_keeps_other_game_settings_and_line_endings() {
		let source = "music:0.5\r\nfullscreen:false\r\nfov:0.7\r\n";
		assert_eq!(
			super::fullscreen_options_text(source, true),
			"music:0.5\r\nfullscreen:true\r\nfov:0.7\r\n"
		);
		assert_eq!(
			super::fullscreen_options_text("music:0.5", false),
			"music:0.5\nfullscreen:false\n"
		);
	}
	#[tokio::test]
	async fn fullscreen_option_updates_file_without_changing_other_options() {
		let directory = tempfile::tempdir().unwrap();
		let path = directory.path().join("options.txt");
		tokio::fs::write(&path, "gamma:1.0\nfullscreen:false\n")
			.await
			.unwrap();
		super::apply_fullscreen_option(path.clone(), true)
			.await
			.unwrap();
		assert_eq!(
			tokio::fs::read_to_string(path).await.unwrap(),
			"gamma:1.0\nfullscreen:true\n"
		);
	}
	#[test]
	fn custom_window_size_replaces_existing_resolution_without_duplicate_flags() {
		let mut args = vec![
			"--username".into(),
			"Player".into(),
			"--width".into(),
			"854".into(),
			"--height".into(),
			"480".into(),
		];
		super::apply_window_size(&mut args, 1280, 720);
		assert_eq!(
			args,
			["--username", "Player", "--width", "1280", "--height", "720"]
		);
	}
	#[test]
	fn xml_game_events_are_readable_in_sidebar() {
		let input = "<log4j:Event logger=\"Minecraft\" level=\"WARN\" thread=\"main\"><log4j:Message><![CDATA[Missing optional mod]]></log4j:Message></log4j:Event>";
		assert_eq!(
			super::readable_game_log(input),
			"[WARN] Missing optional mod"
		);
	}
	#[test]
	fn offline_placeholder_does_not_corrupt_game_versions_in_logs() {
		let line = "Fabric Loader 0.19.5 and Minecraft 1.21.1";
		assert_eq!(super::redact_identity_token(line, "0"), line);
		assert_eq!(
			super::redact_identity_token("token=secret", "secret"),
			"token=[redacted]"
		);
	}
	#[test]
	fn game_log_redacts_common_credentials_before_frontend_delivery() {
		let input =
			"accessToken=secret123\nAuthorization: Bearer abc.def\npassword: hunter2\nINFO Started";
		let output = super::sanitize_game_log(input);
		assert!(!output.contains("secret123"));
		assert!(!output.contains("abc.def"));
		assert!(!output.contains("hunter2"));
		assert!(output.contains("INFO Started"));
	}
	#[test]
	fn configured_java_path_uses_required_major_and_keeps_pack_override() {
		let paths = std::collections::BTreeMap::from([
			(21, "/java-21/bin/java".to_string()),
			(25, "/java-25/bin/java".to_string()),
		]);
		let mut automatic = None;
		super::apply_default_java_path(&mut automatic, 25, &paths);
		assert_eq!(automatic.as_deref(), Some("/java-25/bin/java"));
		let mut override_path = Some("/pack-specific/java".to_string());
		super::apply_default_java_path(&mut override_path, 21, &paths);
		assert_eq!(override_path.as_deref(), Some("/pack-specific/java"));
		let mut missing = None;
		super::apply_default_java_path(&mut missing, 17, &paths);
		assert!(missing.is_none());
	}
	#[cfg(target_os = "linux")]
	#[test]
	fn unicode_native_directory_has_private_ascii_alias_until_cleanup() {
		use std::os::unix::fs::PermissionsExt;
		let root = tempfile::tempdir().unwrap();
		let original = root.path().join("Кириллица with spaces");
		std::fs::create_dir(&original).unwrap();
		std::fs::write(original.join("libtest.so"), b"verified native").unwrap();
		let (alias, guard) = super::native_launch_path(original.clone()).unwrap();
		assert!(alias.as_os_str().is_ascii());
		assert_eq!(
			std::fs::read(alias.join("libtest.so")).unwrap(),
			b"verified native"
		);
		assert_eq!(
			std::fs::metadata(alias.parent().unwrap())
				.unwrap()
				.permissions()
				.mode() & 0o077,
			0
		);
		drop(guard);
		assert!(!alias.exists());
		assert!(original.join("libtest.so").exists());
	}

	use super::*;
	#[test]
	fn modded_loaders_do_not_load_the_vanilla_jar_as_a_second_minecraft_module() {
		for (version, initial) in [
			("1.21.1", "-DignoreList=client-extra,neoforge-21.1.250.jar"),
			(
				"1.20.1",
				"-DignoreList=client-extra,1.20.1-forge-47.4.29.jar",
			),
		] {
			let mut args = vec![initial.into()];
			ignore_vanilla_client_module(&mut args, version);
			assert_eq!(args[0], format!("{initial},{version}.jar"));
			ignore_vanilla_client_module(&mut args, version);
			assert_eq!(args[0].matches(&format!("{version}.jar")).count(), 1);
		}
	}
	#[test]
	fn upstream_mirror_maven_coordinates_use_official_repositories() {
		let mirror = "https://launcher-meta.modrinth.com/maven/";
		for (coordinate, loader, expected) in [
			(
				"org.ow2.asm:asm:9.8",
				Loader::Fabric,
				"https://repo.maven.apache.org/maven2/",
			),
			(
				"net.fabricmc:intermediary:1.21.1",
				Loader::Fabric,
				"https://maven.fabricmc.net/",
			),
			(
				"org.quiltmc:quilt-loader:0.28.1",
				Loader::Quilt,
				"https://maven.quiltmc.org/repository/release/",
			),
			(
				"net.minecraftforge:forge:52.1.14",
				Loader::Forge,
				"https://maven.minecraftforge.net/",
			),
			(
				"net.neoforged:neoforge:21.1.219",
				Loader::Neoforge,
				"https://maven.neoforged.net/releases/",
			),
		] {
			assert_eq!(library_base(mirror, coordinate, loader), expected);
		}
		assert_eq!(
			library_base(mirror, "unknown:library:1", Loader::Fabric),
			mirror
		);
		assert_eq!(
			library_base(
				"https://libraries.minecraft.net/",
				"org.ow2.asm:asm:9.8",
				Loader::Fabric
			),
			"https://libraries.minecraft.net/"
		);
	}
	#[test]
	fn arguments_keep_spaces_and_tokens_out_of_models() {
		let values = HashMap::from([
			("game_directory", "/home/test/my game".into()),
			("auth_access_token", "secret".into()),
		]);
		assert_eq!(
			substitute("${game_directory}", &values).unwrap(),
			"/home/test/my game"
		);
		assert!(substitute("${unhandled}", &values).is_err());
	}
	#[test]
	fn processor_placeholders_resolve_maven() {
		let values = HashMap::from([("ROOT".into(), "/game".into())]);
		assert_eq!(
			processor_argument("{ROOT}/libraries", &values, Path::new("/cache")).unwrap(),
			"/game/libraries"
		);
		assert!(processor_argument("[invalid]", &values, Path::new("/cache")).is_err());
	}
	#[test]
	fn forge_processor_hashes_accept_one_metadata_quote_pair() {
		let hash = "2a8064cf9359dd03125bc6f4aa99715dbbf50492";
		assert_eq!(processor_output_hash(hash).unwrap(), hash);
		assert_eq!(processor_output_hash(&format!("'{hash}'")).unwrap(), hash);
		assert!(processor_output_hash(&format!("''{hash}''")).is_err());
		assert!(processor_output_hash("'not-a-hash'").is_err());
		assert!(processor_output_hash(&"a".repeat(39)).is_err());
		assert!(processor_output_hash(&"z".repeat(40)).is_err());
	}
}

#[cfg(test)]
#[path = "minecraft_tests.rs"]
mod stability_tests;
