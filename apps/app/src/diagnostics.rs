use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{
	collections::VecDeque,
	fs::{self, File, OpenOptions},
	io::{BufRead, BufReader, Write},
	path::{Path, PathBuf},
	sync::{
		Arc, Mutex, OnceLock,
		atomic::{AtomicBool, AtomicU64, Ordering},
		mpsc::{self, SyncSender},
	},
	time::{Duration, SystemTime, UNIX_EPOCH},
};
use tracing_subscriber::{Layer, layer::Context, prelude::*};

const MAX_FILE_BYTES: u64 = 2 * 1024 * 1024;
const MAX_FILES: usize = 5;
const MAX_MEMORY_EVENTS: usize = 500;
static HUB: OnceLock<Arc<LogHub>> = OnceLock::new();
static SESSION_STARTED: AtomicBool = AtomicBool::new(false);

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DiagnosticEvent {
	pub id: u64,
	pub timestamp_ms: u64,
	pub level: String,
	pub source: String,
	pub code: String,
	pub message: String,
	pub duration_ms: Option<u64>,
}

pub struct LogHub {
	sender: SyncSender<WriterMessage>,
	recent: Mutex<VecDeque<DiagnosticEvent>>,
	next_id: AtomicU64,
	directory: PathBuf,
}
enum WriterMessage {
	Event(DiagnosticEvent),
	Flush(SyncSender<()>),
}

pub fn data_directory() -> Option<PathBuf> {
	#[cfg(debug_assertions)]
	if let Some(value) = std::env::var_os("UROD_TEST_DATA_DIR") {
		let path = PathBuf::from(value);
		if path.is_absolute()
			&& path
				.file_name()
				.and_then(|part| part.to_str())
				.is_some_and(|part| part.starts_with("urod"))
		{
			return Some(path);
		}
	}
	dirs::data_local_dir().map(|directory| directory.join("urod-launcher"))
}

pub fn log_directory() -> Option<PathBuf> {
	data_directory().map(|directory| directory.join("diagnostics"))
}

fn now_ms() -> u64 {
	SystemTime::now()
		.duration_since(UNIX_EPOCH)
		.unwrap_or_default()
		.as_millis() as u64
}

impl LogHub {
	fn start() -> std::io::Result<Arc<Self>> {
		let directory = log_directory()
			.ok_or_else(|| std::io::Error::other("local data directory unavailable"))?;
		fs::create_dir_all(&directory)?;
		let (sender, receiver) = mpsc::sync_channel(1024);
		let previous = read_recent(&directory, MAX_MEMORY_EVENTS);
		let next_id = previous
			.last()
			.map_or(1, |event| event.id.saturating_add(1));
		let hub = Arc::new(Self {
			sender,
			recent: Mutex::new(previous.into()),
			next_id: AtomicU64::new(next_id),
			directory: directory.clone(),
		});
		std::thread::Builder::new()
			.name("urod-diagnostic-writer".into())
			.spawn(move || {
				for message in receiver {
					match message {
						WriterMessage::Event(event) => {
							let _ = write_event(&directory, &event);
						}
						WriterMessage::Flush(ack) => {
							let _ = ack.try_send(());
						}
					}
				}
			})?;
		Ok(hub)
	}
	pub fn emit(
		&self,
		level: &str,
		source: &str,
		code: &str,
		message: &str,
		duration_ms: Option<u64>,
	) {
		let event = DiagnosticEvent {
			id: self.next_id.fetch_add(1, Ordering::Relaxed),
			timestamp_ms: now_ms(),
			level: level.to_owned(),
			source: source.to_owned(),
			code: code.to_owned(),
			message: urod_launcher_core::diagnostics::redact(message),
			duration_ms,
		};
		if let Ok(mut recent) = self.recent.lock() {
			recent.push_back(event.clone());
			if recent.len() > MAX_MEMORY_EVENTS {
				recent.pop_front();
			}
		}
		let _ = self.sender.try_send(WriterMessage::Event(event));
	}
	pub fn flush(&self) {
		let (sender, receiver) = mpsc::sync_channel(1);
		if self.sender.try_send(WriterMessage::Flush(sender)).is_ok() {
			let _ = receiver.recv_timeout(Duration::from_secs(2));
		}
	}
	pub fn since(&self, id: u64) -> Vec<DiagnosticEvent> {
		self.recent
			.lock()
			.map(|events| {
				events
					.iter()
					.filter(|event| event.id > id)
					.cloned()
					.collect()
			})
			.unwrap_or_default()
	}
	pub fn directory(&self) -> &Path {
		&self.directory
	}
}

fn write_event(directory: &Path, event: &DiagnosticEvent) -> std::io::Result<()> {
	let current = directory.join("events.log");
	let size = fs::metadata(&current)
		.map(|metadata| metadata.len())
		.unwrap_or(0);
	if size >= MAX_FILE_BYTES {
		let _ = fs::remove_file(directory.join(format!("events.{MAX_FILES}.log")));
		for index in (1..MAX_FILES).rev() {
			let from = directory.join(format!("events.{index}.log"));
			let to = directory.join(format!("events.{}.log", index + 1));
			if from.exists() {
				let _ = fs::rename(from, to);
			}
		}
		fs::rename(&current, directory.join("events.1.log"))?;
	}
	let mut file = OpenOptions::new().create(true).append(true).open(current)?;
	serde_json::to_writer(&mut file, event)?;
	file.write_all(b"\n")?;
	Ok(())
}

fn read_recent(directory: &Path, limit: usize) -> Vec<DiagnosticEvent> {
	let mut result = VecDeque::new();
	for index in (0..=MAX_FILES).rev() {
		let path = if index == 0 {
			directory.join("events.log")
		} else {
			directory.join(format!("events.{index}.log"))
		};
		let Ok(file) = File::open(path) else { continue };
		for line in BufReader::new(file).lines().map_while(Result::ok) {
			if line.len() > 16_384 {
				continue;
			}
			if let Ok(mut event) = serde_json::from_str::<DiagnosticEvent>(&line) {
				event.message = urod_launcher_core::diagnostics::redact(&event.message);
				result.push_back(event);
				if result.len() > limit {
					result.pop_front();
				}
			}
		}
	}
	for (index, event) in result.iter_mut().enumerate() {
		event.id = index as u64 + 1;
	}
	result.into()
}

pub fn recent_events(limit: usize) -> Vec<DiagnosticEvent> {
	log_directory()
		.map(|directory| read_recent(&directory, limit))
		.unwrap_or_default()
}

struct MessageVisitor(String);
impl tracing::field::Visit for MessageVisitor {
	fn record_debug(&mut self, field: &tracing::field::Field, value: &dyn std::fmt::Debug) {
		if field.name() == "message" {
			self.0 = format!("{value:?}");
		}
	}
	fn record_str(&mut self, field: &tracing::field::Field, value: &str) {
		if field.name() == "message" {
			self.0 = value.to_owned();
		}
	}
}
struct DiagnosticLayer(Arc<LogHub>);
impl<S: tracing::Subscriber> Layer<S> for DiagnosticLayer {
	fn on_event(&self, event: &tracing::Event<'_>, _context: Context<'_, S>) {
		let metadata = event.metadata();
		if !metadata
			.target()
			.starts_with("urod_launcher_core::statistics")
			&& !metadata
				.target()
				.starts_with("urod_launcher_core::download")
		{
			return;
		}
		let mut visitor = MessageVisitor(String::new());
		event.record(&mut visitor);
		if visitor.0.is_empty() {
			return;
		}
		self.0.emit(
			&metadata.level().to_string(),
			metadata.target(),
			"trace_event",
			&visitor.0,
			None,
		);
	}
}

pub fn initialize() -> std::io::Result<Arc<LogHub>> {
	let hub = LogHub::start()?;
	let _ = HUB.set(hub.clone());
	let subscriber = tracing_subscriber::registry()
		.with(tracing_subscriber::filter::LevelFilter::DEBUG)
		.with(DiagnosticLayer(hub.clone()));
	let _ = subscriber.try_init();
	hub.emit(
		"INFO",
		"launcher",
		"startup",
		"UrodLauncher process started",
		None,
	);
	std::panic::set_hook(Box::new(|info| {
		let message = urod_launcher_core::diagnostics::redact(&info.to_string());
		if let Some(hub) = HUB.get() {
			hub.emit("FATAL", "launcher", "panic", &message, None);
			let _ = fs::write(
				hub.directory().join("last-crash.json"),
				json!({"timestamp_ms": now_ms(), "reason": message}).to_string(),
			);
			hub.flush();
		}
	}));
	Ok(hub)
}

pub fn session_start() -> std::io::Result<()> {
	let Some(hub) = HUB.get() else { return Ok(()) };
	let previous = hub.directory().join("session.open");
	if previous.exists() {
		hub.emit(
			"WARN",
			"launcher",
			"previous_session_unclosed",
			"Previous launcher session may have ended unexpectedly",
			None,
		);
	}
	let marker = json!({"pid": std::process::id(), "started_at_ms": now_ms()});
	fs::write(previous, marker.to_string())?;
	SESSION_STARTED.store(true, Ordering::SeqCst);
	Ok(())
}

pub fn shutdown() {
	if let Some(hub) = HUB.get() {
		hub.emit(
			"INFO",
			"launcher",
			"shutdown",
			"UrodLauncher process stopped",
			None,
		);
		if SESSION_STARTED.load(Ordering::SeqCst) {
			let _ = fs::remove_file(hub.directory().join("session.open"));
		}
		hub.flush();
	}
}

pub fn hub() -> Option<&'static Arc<LogHub>> {
	HUB.get()
}

pub fn banner() -> Value {
	serde_json::from_str(include_str!("../../../shared/ascii-banner.json"))
		.expect("generated banner JSON")
}

pub fn formatted_logs(limit: usize) -> String {
	let Some(directory) = log_directory() else {
		return String::new();
	};
	read_recent(&directory, limit)
		.into_iter()
		.map(|event| {
			format!(
				"{} [{}] {}: {}\n",
				event.timestamp_ms, event.level, event.source, event.message
			)
		})
		.collect()
}

fn check(id: &str, status: &str, detail: &str, solution: Option<&str>) -> Value {
	json!({"id": id, "status": status, "detail": urod_launcher_core::diagnostics::redact(detail), "solution": solution})
}

#[cfg(windows)]
fn windows_hardware() -> (Option<String>, Option<String>, Option<u64>) {
	use winreg::{RegKey, enums::HKEY_LOCAL_MACHINE};
	let machine = RegKey::predef(HKEY_LOCAL_MACHINE);
	let cpu = machine
		.open_subkey("HARDWARE\\DESCRIPTION\\System\\CentralProcessor\\0")
		.ok()
		.and_then(|key| key.get_value::<String, _>("ProcessorNameString").ok());
	let gpu = machine
		.open_subkey("SYSTEM\\CurrentControlSet\\Control\\Video")
		.ok()
		.and_then(|key| {
			key.enum_keys()
				.filter_map(Result::ok)
				.take(64)
				.find_map(|name| {
					key.open_subkey(format!("{name}\\0000"))
						.ok()
						.and_then(|sub| sub.get_value::<String, _>("DriverDesc").ok())
						.filter(|name| !name.contains("Basic Display"))
				})
		});
	unsafe extern "system" {
		fn GetPhysicallyInstalledSystemMemory(total_memory_in_kilobytes: *mut u64) -> i32;
	}
	let mut kib = 0;
	let ram = if unsafe { GetPhysicallyInstalledSystemMemory(&mut kib) } != 0 {
		Some(kib.saturating_mul(1024))
	} else {
		None
	};
	(cpu, gpu, ram)
}

#[cfg(not(windows))]
fn windows_hardware() -> (Option<String>, Option<String>, Option<u64>) {
	let cpu = fs::read_to_string("/proc/cpuinfo").ok().and_then(|text| {
		text.lines()
			.find(|line| line.starts_with("model name"))
			.and_then(|line| {
				line.split_once(':')
					.map(|(_, value)| value.trim().to_owned())
			})
	});
	let ram = fs::read_to_string("/proc/meminfo").ok().and_then(|text| {
		text.lines()
			.find(|line| line.starts_with("MemTotal:"))
			.and_then(|line| line.split_whitespace().nth(1))
			.and_then(|value| value.parse::<u64>().ok())
			.map(|value| value.saturating_mul(1024))
	});
	(cpu, None, ram)
}

#[cfg(windows)]
fn free_space(path: &Path) -> Option<u64> {
	use std::os::windows::ffi::OsStrExt;
	unsafe extern "system" {
		fn GetDiskFreeSpaceExW(
			directory_name: *const u16,
			free_bytes_available: *mut u64,
			total_bytes: *mut u64,
			total_free_bytes: *mut u64,
		) -> i32;
	}
	let wide: Vec<u16> = path.as_os_str().encode_wide().chain(Some(0)).collect();
	let mut free = 0;
	if unsafe {
		GetDiskFreeSpaceExW(
			wide.as_ptr(),
			&mut free,
			std::ptr::null_mut(),
			std::ptr::null_mut(),
		)
	} != 0
	{
		Some(free)
	} else {
		None
	}
}

#[cfg(unix)]
fn free_space(path: &Path) -> Option<u64> {
	use std::os::unix::ffi::OsStrExt;
	let path = std::ffi::CString::new(path.as_os_str().as_bytes()).ok()?;
	let mut result = std::mem::MaybeUninit::<libc::statvfs>::uninit();
	if unsafe { libc::statvfs(path.as_ptr(), result.as_mut_ptr()) } != 0 {
		return None;
	}
	let result = unsafe { result.assume_init() };
	Some(result.f_bavail.saturating_mul(result.f_frsize))
}

fn java_runtimes(game_root: &Path) -> Vec<Value> {
	let mut candidates = Vec::new();
	let name = if cfg!(windows) { "java.exe" } else { "java" };
	if let Some(path) = std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default())
		.map(|entry| entry.join(name))
		.find(|path| path.is_file())
	{
		candidates.push(("system", path));
	}
	if let Ok(entries) = fs::read_dir(game_root.join("java")) {
		for entry in entries.flatten().take(32) {
			let path = entry.path().join("bin").join(name);
			if path.is_file() {
				candidates.push(("managed", path));
			}
		}
	}
	candidates.into_iter().take(12).filter_map(|(source, path)| {
		let output = std::process::Command::new(path).arg("-version").output().ok()?;
		let text = String::from_utf8_lossy(&output.stderr);
		let first = text.lines().next().unwrap_or("unknown");
		Some(json!({"source": source, "version": urod_launcher_core::diagnostics::redact(first), "status": if output.status.success() { "OK" } else { "WARNING" }}))
	}).collect()
}

pub async fn report() -> Value {
	let mut checks = Vec::<Value>::new();
	let data = data_directory();
	let mut game_root = if cfg!(windows) {
		dirs::data_dir()
	} else {
		dirs::home_dir()
	}
	.map(|base| base.join(".minecraft").join("urodlauncher"));
	let executable = std::env::current_exe().ok();
	let gui = executable
		.as_ref()
		.and_then(|path| path.parent())
		.map(|directory| {
			if cfg!(windows) {
				directory.join("UrodLauncherApp.exe")
			} else {
				directory.join("UrodLauncherApp")
			}
		});
	let installed = gui.as_ref().is_some_and(|path| path.is_file())
		|| executable.as_ref().is_some_and(|path| {
			path.file_name()
				.and_then(|name| name.to_str())
				.is_some_and(|name| name.eq_ignore_ascii_case("UrodLauncherApp.exe"))
		});
	checks.push(check(
		"installation",
		if installed { "OK" } else { "UNKNOWN" },
		if installed {
			"GUI executable is available"
		} else {
			"GUI executable was not found beside the command; this may be a development build"
		},
		None,
	));
	let data_exists = data.as_ref().is_some_and(|path| path.is_dir());
	checks.push(check(
		"data_directory",
		if data_exists { "OK" } else { "UNKNOWN" },
		if data_exists {
			"Launcher data directory exists"
		} else {
			"Launcher data directory has not been created or is inaccessible"
		},
		None,
	));
	let (cpu, gpu, ram) = windows_hardware();
	let disk = data
		.as_deref()
		.and_then(|path| free_space(path.parent().unwrap_or(path)));
	if let Some(bytes) = disk {
		checks.push(check(
			"disk_space",
			if bytes < 2 * 1024 * 1024 * 1024 {
				"WARNING"
			} else {
				"OK"
			},
			&format!("{} bytes free", bytes),
			Some("Free disk space before installing Minecraft if below 2 GiB"),
		));
	} else {
		checks.push(check(
			"disk_space",
			"UNKNOWN",
			"Free disk space could not be determined",
			None,
		));
	}
	let mut settings_status = "UNKNOWN";
	let mut instance_count: Option<i64> = None;
	let mut configuration = "No launcher database found".to_owned();
	if let Some(path) = data.as_ref().map(|directory| directory.join("launcher.db"))
		&& path.is_file()
	{
		let options = sqlx::sqlite::SqliteConnectOptions::new()
			.filename(&path)
			.read_only(true)
			.busy_timeout(Duration::from_secs(2));
		match sqlx::sqlite::SqlitePoolOptions::new()
			.max_connections(1)
			.connect_with(options)
			.await
		{
			Ok(pool) => {
				let quick: std::result::Result<String, _> =
					sqlx::query_scalar("PRAGMA quick_check(1)")
						.fetch_one(&pool)
						.await;
				let value: std::result::Result<Option<String>, _> =
					sqlx::query_scalar("SELECT value FROM settings WHERE id=0")
						.fetch_one(&pool)
						.await;
				instance_count = sqlx::query_scalar("SELECT COUNT(*) FROM launcher_instances")
					.fetch_one(&pool)
					.await
					.ok();
				let (valid_json, settings) = match value {
					Ok(None) => (true, None),
					Ok(Some(value)) => match serde_json::from_str::<Value>(&value) {
						Ok(settings) => (true, Some(settings)),
						Err(_) => (false, None),
					},
					Err(_) => (false, None),
				};
				if let Some(path) = settings
					.as_ref()
					.and_then(|settings| settings.get("game_directory"))
					.and_then(Value::as_str)
					.map(PathBuf::from)
					.filter(|path| path.is_absolute())
				{
					game_root = Some(path);
				}
				settings_status = if matches!(quick.as_deref(), Ok("ok")) && valid_json {
					"OK"
				} else {
					"ERROR"
				};
				configuration = if settings_status == "OK" {
					"SQLite quick check and settings JSON passed".into()
				} else {
					"SQLite quick check or settings JSON failed".into()
				};
				pool.close().await;
			}
			Err(_) => {
				settings_status = "ERROR";
				configuration = "Launcher database could not be opened read-only".into();
			}
		}
	}
	checks.push(check("configuration", settings_status, &configuration, Some("Restore a verified backup of launcher settings if corruption is confirmed; do not delete the database")));
	let permissions = data
		.as_ref()
		.and_then(|path| fs::metadata(path).ok())
		.map(|metadata| {
			if metadata.permissions().readonly() {
				"ERROR"
			} else {
				"UNKNOWN"
			}
		})
		.unwrap_or("UNKNOWN");
	checks.push(check(
		"permissions",
		permissions,
		if permissions == "ERROR" {
			"Launcher data directory is marked read-only"
		} else {
			"Directory permissions cannot be proven without creating a file; no write probe was performed"
		},
		Some("Review the launcher data directory permissions if file operations fail"),
	));
	#[cfg(debug_assertions)]
	if std::env::var_os("UROD_TEST_DATA_DIR").is_some() {
		game_root = data.as_ref().map(|directory| directory.join("game"));
	}
	let game_exists = game_root.as_ref().is_some_and(|path| path.is_dir());
	checks.push(check(
		"game_directory",
		if game_exists { "OK" } else { "UNKNOWN" },
		if game_exists {
			"UrodLauncher game directory exists"
		} else {
			"UrodLauncher game directory is unavailable"
		},
		None,
	));
	let java = game_root.as_deref().map(java_runtimes).unwrap_or_default();
	checks.push(check(
		"java",
		if java.is_empty() { "WARNING" } else { "OK" },
		if java.is_empty() {
			"No Java runtime was found on PATH or in managed runtimes"
		} else {
			"One or more Java runtimes were found"
		},
		Some("Install a game instance to let UrodLauncher obtain a matching Java runtime"),
	));
	let network = match tokio::time::timeout(Duration::from_secs(4), async {
		let addresses = tokio::net::lookup_host(("piston-meta.mojang.com", 443)).await?;
		for address in addresses {
			if tokio::net::TcpStream::connect(address).await.is_ok() {
				return Ok(());
			}
		}
		Err(std::io::Error::other("no reachable address"))
	})
	.await
	{
		Ok(Ok(())) => "OK",
		_ => "WARNING",
	};
	checks.push(check(
		"network",
		network,
		if network == "OK" {
			"Minecraft metadata host is reachable"
		} else {
			"Minecraft metadata host could not be reached in four seconds; offline use may still work"
		},
		Some("Check DNS, firewall and network connectivity before downloading new game files"),
	));
	let recent = log_directory()
		.map(|path| read_recent(&path, 100))
		.unwrap_or_default();
	let errors: Vec<_> = recent
		.iter()
		.filter(|event| matches!(event.level.as_str(), "ERROR" | "FATAL"))
		.cloned()
		.collect();
	let crash = log_directory().and_then(|path| fs::read_to_string(path.join("last-crash.json")).ok())
		.and_then(|text| serde_json::from_str::<Value>(&text).ok()).map(|value| json!({"timestamp_ms": value["timestamp_ms"], "reason": urod_launcher_core::diagnostics::redact(value["reason"].as_str().unwrap_or("unknown"))}));
	let overall = if checks.iter().any(|entry| entry["status"] == "ERROR") {
		"ERROR"
	} else if checks.iter().any(|entry| entry["status"] == "WARNING") {
		"WARNING"
	} else if checks.iter().any(|entry| entry["status"] == "UNKNOWN") {
		"UNKNOWN"
	} else {
		"OK"
	};
	let possible_causes: Vec<_> = checks.iter().filter(|entry| entry["status"] == "ERROR" || entry["status"] == "WARNING")
		.map(|entry| json!({"check_id": entry["id"], "confidence": "possible", "description": entry["detail"]})).collect();
	let recommended_solutions: Vec<_> = checks
		.iter()
		.filter_map(|entry| {
			entry["solution"]
				.as_str()
				.filter(|_| entry["status"] != "OK")
				.map(|solution| json!({"check_id": entry["id"], "action": solution}))
		})
		.collect();
	json!({
		"schema_version": "1.0.0",
		"launcher": {"name": "UrodLauncher", "version": env!("CARGO_PKG_VERSION"), "edition": "Pre-Release", "gui_available": installed},
		"operating_system": {"name": std::env::consts::OS, "architecture": std::env::consts::ARCH},
		"hardware": {"cpu_model": cpu.map(|value| urod_launcher_core::diagnostics::redact(&value)), "logical_processors": std::thread::available_parallelism().ok().map(|count| count.get()), "gpu_model": gpu.map(|value| urod_launcher_core::diagnostics::redact(&value)), "ram_bytes": ram},
		"java": {"runtimes": java},
		"environment": {"data_directory": if data_exists { "[APP_DATA]" } else { "unavailable" }, "launcher_on_path": std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default()).any(|part| part.join(if cfg!(windows) { "urodlauncher.exe" } else { "urodlauncher" }).is_file())},
		"instances": {"count": instance_count, "directory_status": if game_exists { "OK" } else { "UNKNOWN" }},
		"filesystem": {"data_directory_status": if data_exists { "OK" } else { "UNKNOWN" }, "free_bytes": disk, "configuration_status": settings_status, "configuration_detail": configuration},
		"network": {"minecraft_metadata_status": network, "checked_host": "piston-meta.mojang.com", "timeout_ms": 4000},
		"recent_events": recent.iter().rev().take(20).cloned().collect::<Vec<_>>(),
		"recent_errors": errors.iter().rev().take(20).cloned().collect::<Vec<_>>(),
		"crash_reports": crash.into_iter().collect::<Vec<_>>(),
		"diagnostic_checks": checks,
		"possible_causes": possible_causes,
		"recommended_solutions": recommended_solutions,
		"overall_status": overall
	})
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn restored_events_have_unique_ids_when_disk_ids_overlap() {
		let directory = std::env::temp_dir().join(format!("urod-log-id-{}", uuid::Uuid::new_v4()));
		fs::create_dir(&directory).unwrap();
		let event = DiagnosticEvent {
			id: 87,
			timestamp_ms: 1,
			level: "INFO".into(),
			source: "test".into(),
			code: "test".into(),
			message: "test".into(),
			duration_ms: None,
		};
		let line = serde_json::to_string(&event).unwrap();
		let path = directory.join("events.log");
		fs::write(&path, format!("{line}\n{line}\n")).unwrap();
		let restored = read_recent(&directory, 500);
		assert_eq!(
			restored.iter().map(|event| event.id).collect::<Vec<_>>(),
			vec![1, 2]
		);
		fs::remove_file(path).unwrap();
		fs::remove_dir(directory).unwrap();
	}
}
