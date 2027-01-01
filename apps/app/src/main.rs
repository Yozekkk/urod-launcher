//! UrodLauncher composition root and application routing.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod account_commands;
mod core_commands;
#[cfg(debug_assertions)]
#[allow(dead_code, clippy::all)]
mod dev_bridge;
mod gallery;
mod launcher_updates;
mod library_commands;
#[cfg(target_os = "linux")]
mod linux_display;
mod news;
mod settings_commands;
mod skin_commands;
mod skin_library;
mod skin_profile;
mod skin_texture;
mod skins;
mod storage;

use account_commands::auth_error;
use std::sync::atomic::AtomicU64;
#[cfg(windows)]
use std::sync::atomic::{AtomicBool, Ordering};
use std::{collections::HashMap, path::PathBuf, sync::Arc};
use storage::{Result, Snapshot, Store};
use tauri::{Emitter, Manager};
use tokio::sync::{Mutex, OnceCell};
use urod_app_lib::{AuthEngine, ElyAuthEngine};
use urod_launcher::diagnostics;
use urod_launcher_core::Engine;

#[cfg(windows)]
fn fitted_inner_size(
	inner: tauri::PhysicalSize<u32>,
	outer: tauri::PhysicalSize<u32>,
	work_area: tauri::PhysicalSize<u32>,
) -> Option<tauri::PhysicalSize<u32>> {
	// Keep a small border inside the usable monitor area at every DPI scale.
	let max_width = work_area.width.saturating_sub(16);
	let max_height = work_area.height.saturating_sub(16);
	let width_overflow = outer.width.saturating_sub(max_width);
	let height_overflow = outer.height.saturating_sub(max_height);
	(width_overflow > 0 || height_overflow > 0).then(|| {
		tauri::PhysicalSize::new(
			inner.width.saturating_sub(width_overflow),
			inner.height.saturating_sub(height_overflow),
		)
	})
}

#[cfg(windows)]
fn fit_main_window(window: &tauri::Window) -> tauri::Result<()> {
	if window.is_maximized()? {
		return Ok(());
	}
	let monitor = match window.current_monitor()? {
		Some(monitor) => Some(monitor),
		None => window.primary_monitor()?,
	};
	let Some(monitor) = monitor else {
		return Ok(());
	};
	let work_area = monitor.work_area();
	let outer = window.outer_size()?;
	let inner = window.inner_size()?;
	let fitted = fitted_inner_size(inner, outer, work_area.size);
	let resized = fitted.is_some();
	if let Some(size) = fitted {
		window.set_size(size)?;
	}
	let position = window.outer_position()?;
	let outer = window.outer_size()?;
	let outside = i64::from(position.x) < i64::from(work_area.position.x)
		|| i64::from(position.y) < i64::from(work_area.position.y)
		|| i64::from(position.x) + i64::from(outer.width)
			> i64::from(work_area.position.x) + i64::from(work_area.size.width)
		|| i64::from(position.y) + i64::from(outer.height)
			> i64::from(work_area.position.y) + i64::from(work_area.size.height);
	if resized || outside {
		let left = i64::from(work_area.position.x)
			+ (i64::from(work_area.size.width) - i64::from(outer.width)).max(0) / 2;
		let top = i64::from(work_area.position.y)
			+ (i64::from(work_area.size.height) - i64::from(outer.height)).max(0) / 2;
		window.set_position(tauri::PhysicalPosition::new(left as i32, top as i32))?;
	}
	Ok(())
}

/// WebView2 keeps drawing the page of a minimized or hidden window unless the host reports that
/// nobody can see it. The page also gives its memory back until it is shown again.
/// Repeated calls with the same state are ignored.
#[cfg(windows)]
fn set_page_visible(window: &tauri::Window, visible: bool) {
	static VISIBLE: AtomicBool = AtomicBool::new(true);
	if window.label() != "main" || VISIBLE.swap(visible, Ordering::Relaxed) == visible {
		return;
	}
	let Some(webview) = window.app_handle().get_webview_window("main") else {
		return;
	};
	let result = webview.with_webview(move |webview| {
		use webview2_com::Microsoft::Web::WebView2::Win32::{
			COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW,
			COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL, ICoreWebView2_19,
		};
		use windows_core::Interface;
		let controller = webview.controller();
		// SAFETY: Tauri runs this on the thread that owns the live controller.
		let result = unsafe {
			controller.SetIsVisible(visible).and_then(|()| {
				controller
					.CoreWebView2()?
					.cast::<ICoreWebView2_19>()?
					.SetMemoryUsageTargetLevel(if visible {
						COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL
					} else {
						COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW
					})
			})
		};
		if let Err(error) = result {
			tracing::warn!("page visibility change failed: {error}");
		}
	});
	if let Err(error) = result {
		tracing::warn!("page visibility change failed: {error}");
	}
}

fn restore_main_window(window: &tauri::Window) -> tauri::Result<()> {
	use tauri_plugin_window_state::{StateFlags, WindowExt};
	window.restore_state(StateFlags::SIZE | StateFlags::POSITION | StateFlags::MAXIMIZED)?;
	#[cfg(windows)]
	fit_main_window(window)?;
	Ok(())
}

struct AppState {
	store: OnceCell<Store>,
	auth: AuthEngine,
	ely_auth: ElyAuthEngine,
	engine: OnceCell<Arc<Engine>>,
	file_grants: Mutex<HashMap<PathBuf, core_commands::FileGrant>>,
	skins: skins::SkinService,
	skin_gate: Mutex<()>,
	login: Mutex<()>,
	cancellation: AtomicU64,
	pending_update: Mutex<Option<launcher_updates::PendingUpdate>>,
	update_gate: Mutex<()>,
}
impl AppState {
	async fn engine(&self) -> Result<Arc<Engine>> {
		self.engine
			.get_or_try_init(|| async {
				let started = std::time::Instant::now();
				let store = self.store().await?;
				let parallelism = store.snapshot().await?.settings.download_parallelism as usize;
				let engine = Engine::open_with_download_parallelism(
					store.game_directory().await?,
					store.pool.clone(),
					parallelism,
				)
				.await
				.map_err(core_commands::core_error)?;
				if let Some(hub) = diagnostics::hub() {
					hub.emit(
						"SUCCESS",
						"backend",
						"engine_ready",
						"Minecraft engine initialized",
						Some(started.elapsed().as_millis() as u64),
					);
				}
				Ok(engine)
			})
			.await
			.cloned()
	}
	async fn store(&self) -> Result<&Store> {
		self.store
			.get_or_try_init(|| async {
				let started = std::time::Instant::now();
				let result = Store::new().await;
				if let Some(hub) = diagnostics::hub() {
					hub.emit(
						if result.is_ok() { "SUCCESS" } else { "ERROR" },
						"backend",
						"storage_init",
						if result.is_ok() {
							"Launcher storage initialized"
						} else {
							"Launcher storage initialization failed"
						},
						Some(started.elapsed().as_millis() as u64),
					);
				}
				result
			})
			.await
	}
}
fn local(window: &tauri::WebviewWindow) -> Result<()> {
	if window.label() != "main" {
		return Err("Операция недоступна в этом окне".into());
	}
	Ok(())
}
fn diagnostic_window(window: &tauri::WebviewWindow) -> Result<()> {
	if !matches!(window.label(), "main" | "debug-console") {
		return Err("Операция недоступна в этом окне".into());
	}
	Ok(())
}
#[tauri::command]
async fn open_debug_console(window: tauri::WebviewWindow, app: tauri::AppHandle) -> Result<()> {
	local(&window)?;
	if let Some(existing) = app.get_webview_window("debug-console") {
		existing.show().map_err(|error| error.to_string())?;
		existing.set_focus().map_err(|error| error.to_string())?;
		return Ok(());
	}
	let debug = tauri::WebviewWindowBuilder::new(
		&app,
		"debug-console",
		tauri::WebviewUrl::App("debug.html".into()),
	)
	.title("UrodLauncher — Debug Console")
	.inner_size(1160.0, 760.0)
	.min_inner_size(700.0, 420.0)
	.build()
	.map_err(|error| error.to_string())?;
	debug.set_focus().map_err(|error| error.to_string())?;
	if let Some(hub) = diagnostics::hub() {
		hub.emit(
			"INFO",
			"backend",
			"debug_console_opened",
			"Debug Console opened",
			None,
		);
	}
	Ok(())
}
/// Accepts a page of the launcher or `launch/<instance id>` from a desktop shortcut.
fn launcher_route(url: &url::Url) -> Option<String> {
	let host = url.host_str()?;
	if !["urod", "urodlauncher"].contains(&url.scheme())
		|| !url.username().is_empty()
		|| url.password().is_some()
		|| url.port().is_some()
		|| url.query().is_some()
		|| url.fragment().is_some()
	{
		return None;
	}
	let path = url.path().trim_matches('/');
	match host {
		"home" | "library" | "content" | "accounts" | "skins" | "settings" if path.is_empty() => {
			Some(host.into())
		}
		// The id is random, so a website cannot guess it and start the game.
		"launch" => Some(format!("launch/{}", uuid::Uuid::parse_str(path).ok()?)),
		_ => None,
	}
}
#[tauri::command]
fn initial_route(window: tauri::WebviewWindow, app: tauri::AppHandle) -> Result<Option<String>> {
	use tauri_plugin_deep_link::DeepLinkExt;
	local(&window)?;
	// A reload of the page must not start the game from the same link again.
	static READ: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
	if READ.swap(true, std::sync::atomic::Ordering::SeqCst) {
		return Ok(None);
	}
	let urls = app
		.deep_link()
		.get_current()
		.map_err(|_| "Не удалось прочитать ссылку Urod".to_string())?;
	Ok(urls.and_then(|urls| urls.iter().find_map(launcher_route)))
}
#[tauri::command]
async fn snapshot(
	window: tauri::WebviewWindow,
	state: tauri::State<'_, AppState>,
) -> Result<Snapshot> {
	local(&window)?;
	state.store().await?.snapshot().await
}
#[tauri::command]
fn diagnostic_events(
	window: tauri::WebviewWindow,
	since: u64,
) -> Result<Vec<diagnostics::DiagnosticEvent>> {
	diagnostic_window(&window)?;
	Ok(diagnostics::hub()
		.map(|hub| hub.since(since))
		.unwrap_or_default())
}
#[tauri::command]
fn diagnostic_event(
	window: tauri::WebviewWindow,
	code: String,
	duration_ms: Option<u64>,
	detail: Option<String>,
) -> Result<()> {
	local(&window)?;
	let safe_detail = detail.filter(|value| {
		value.len() <= 80
			&& value
				.bytes()
				.all(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
	});
	let (level, message) = match code.as_str() {
		"frontend_started" => ("INFO", "Frontend started"),
		"frontend_ready" => ("SUCCESS", "Frontend initialized"),
		"frontend_error" => (
			"ERROR",
			"Frontend operation failed; details remain in the interface",
		),
		"network_online" => ("SUCCESS", "Browser network connection is online"),
		"network_offline" => ("WARN", "Browser network connection is offline"),
		"view_changed" => ("DEBUG", "Frontend view changed"),
		"button_clicked" => ("DEBUG", "Button clicked"),
		"ipc_completed" => ("SUCCESS", "IPC call completed"),
		"ipc_failed" => ("ERROR", "IPC call failed"),
		_ => return Err("Unsupported diagnostic event".into()),
	};
	if let Some(hub) = diagnostics::hub() {
		let message = match safe_detail {
			Some(detail) => format!("{message}: {detail}"),
			None => message.to_string(),
		};
		hub.emit(
			level,
			"frontend",
			&code,
			&message,
			duration_ms.filter(|value| *value <= 600_000),
		);
	}
	Ok(())
}
#[tauri::command]
async fn diagnostic_report(window: tauri::WebviewWindow) -> Result<serde_json::Value> {
	diagnostic_window(&window)?;
	Ok(diagnostics::report().await)
}
#[tauri::command]
async fn diagnostic_export(
	window: tauri::WebviewWindow,
	app: tauri::AppHandle,
) -> Result<Option<String>> {
	use tauri_plugin_dialog::DialogExt;
	diagnostic_window(&window)?;
	let report = diagnostics::report().await;
	let name = format!(
		"UrodLauncher-Diagnostic-{}.json",
		chrono::Local::now().format("%Y-%m-%d_%H-%M-%S")
	);
	let destination = tauri::async_runtime::spawn_blocking(move || {
		app.dialog()
			.file()
			.set_file_name(&name)
			.add_filter("JSON", &["json"])
			.blocking_save_file()
	})
	.await
	.map_err(|_| "Не удалось открыть диалог сохранения".to_string())?;
	let Some(path) = destination.and_then(|path| path.into_path().ok()) else {
		return Ok(None);
	};
	let data =
		serde_json::to_vec_pretty(&report).map_err(|_| "Не удалось создать отчёт".to_string())?;
	tokio::fs::write(&path, data)
		.await
		.map_err(|error| format!("Не удалось сохранить отчёт: {error}"))?;
	Ok(Some(format!(
		"Диагностический отчёт сохранён: {}",
		path.display()
	)))
}
#[tauri::command]
async fn diagnostic_export_logs(
	window: tauri::WebviewWindow,
	app: tauri::AppHandle,
) -> Result<Option<String>> {
	use tauri_plugin_dialog::DialogExt;
	diagnostic_window(&window)?;
	let destination = tauri::async_runtime::spawn_blocking(move || {
		app.dialog()
			.file()
			.set_file_name("urodlauncher-events.log")
			.add_filter("Log", &["log"])
			.blocking_save_file()
	})
	.await
	.map_err(|_| "Не удалось открыть диалог сохранения".to_string())?;
	let Some(path) = destination.and_then(|path| path.into_path().ok()) else {
		return Ok(None);
	};
	tokio::fs::write(&path, diagnostics::formatted_logs(1000))
		.await
		.map_err(|_| "Не удалось сохранить журнал".to_string())?;
	Ok(Some("Журнал сохранён".into()))
}
#[tauri::command]
async fn urodgame_status(window: tauri::WebviewWindow) -> Result<bool> {
	local(&window)?;
	let check = async {
		let addresses = tokio::net::lookup_host(("gorodurodov.ru", 25565))
			.await
			.map_err(|_| "Не удалось найти сервер")?;
		for address in addresses {
			if tokio::net::TcpStream::connect(address).await.is_ok() {
				return Ok(true);
			}
		}
		Ok(false)
	};
	tokio::time::timeout(std::time::Duration::from_secs(4), check)
		.await
		.map_err(|_| "Время проверки истекло".to_string())?
}
#[tauri::command]
fn restart_launcher(window: tauri::WebviewWindow, app: tauri::AppHandle) -> Result<()> {
	local(&window)?;
	app.request_restart();
	Ok(())
}
fn main() {
	let _ = diagnostics::initialize();
	if let Err(error) = run() {
		if let Some(hub) = diagnostics::hub() {
			hub.emit(
				"FATAL",
				"launcher",
				"startup_failure",
				&format!("Launcher could not start: {error}"),
				None,
			);
			hub.flush();
		}
		eprintln!(
			"UrodLauncher: {}",
			urod_launcher_core::diagnostics::redact(&error.to_string())
		);
		std::process::exit(1);
	}
}
fn run() -> std::result::Result<(), Box<dyn std::error::Error>> {
	#[cfg(target_os = "linux")]
	linux_display::initialize()?;
	let state = AppState {
		store: OnceCell::new(),
		auth: AuthEngine::new(),
		ely_auth: ElyAuthEngine::new(),
		engine: OnceCell::new(),
		file_grants: Mutex::new(HashMap::new()),
		skins: skins::SkinService::new()?,
		skin_gate: Mutex::new(()),
		login: Mutex::new(()),
		cancellation: AtomicU64::new(0),
		pending_update: Mutex::new(None),
		update_gate: Mutex::new(()),
	};
	let builder = tauri::Builder::default()
		.manage(state)
		.on_window_event(|window, event| {
			#[cfg(windows)]
			if let tauri::WindowEvent::Resized(_) = event {
				set_page_visible(window, !window.is_minimized().unwrap_or(false));
			}
			if let tauri::WindowEvent::DragDrop(event) = event {
				library_commands::handle_drag(window, event);
			}
			if let tauri::WindowEvent::CloseRequested { api, .. } = event {
				if window.label() != "main" {
					return;
				}
				let state = window.state::<AppState>();
				if let Some(engine) = state.engine.get()
					&& tauri::async_runtime::block_on(engine.has_running_games())
				{
					// Keep the process observer alive while the game runs, without keeping the UI open.
					api.prevent_close();
					let _ = window.hide();
					#[cfg(windows)]
					set_page_visible(window, false);
					let window = window.clone();
					let engine = engine.clone();
					tauri::async_runtime::spawn(async move {
						loop {
							tokio::time::sleep(std::time::Duration::from_secs(1)).await;
							if window.is_visible().unwrap_or(true) {
								break;
							}
							if !engine.has_running_games().await {
								window.app_handle().exit(0);
								break;
							}
						}
					});
				}
			}
		})
		.plugin(tauri_plugin_single_instance::init(|app, _, _| {
			if let Some(window) = app.get_webview_window("main") {
				#[cfg(windows)]
				set_page_visible(&window.as_ref().window(), true);
				let _ = window.show();
				let _ = window.unminimize();
				let _ = window.set_focus();
			}
		}))
		.plugin(tauri_plugin_deep_link::init())
		.plugin(tauri_plugin_dialog::init())
		.plugin(tauri_plugin_clipboard_manager::init())
		.plugin(tauri_plugin_opener::init())
		.plugin(tauri_plugin_updater::Builder::new().build())
		.plugin(
			tauri_plugin_window_state::Builder::default()
				.skip_initial_state("main")
				.with_state_flags(
					tauri_plugin_window_state::StateFlags::SIZE
						| tauri_plugin_window_state::StateFlags::POSITION
						| tauri_plugin_window_state::StateFlags::MAXIMIZED,
				)
				.build(),
		)
		.plugin(
			tauri::plugin::Builder::<tauri::Wry>::new("main-window-state")
				.on_window_ready(|window| {
					if window.label() == "main"
						&& let Err(error) = restore_main_window(&window)
					{
						tracing::warn!("main window state restoration failed: {error}");
					}
				})
				.build(),
		)
		.plugin(
			tauri_plugin_autostart::Builder::new()
				.app_name("UrodLauncher")
				.build(),
		)
		.setup(|app| {
			diagnostics::session_start()?;
			if let Some(hub) = diagnostics::hub() {
				hub.emit(
					"SUCCESS",
					"backend",
					"tauri_ready",
					"Native shell initialized",
					None,
				);
			}
			use tauri_plugin_deep_link::DeepLinkExt;
			#[cfg(target_os = "linux")]
			app.deep_link().register_all()?;
			let handle = app.handle().clone();
			app.deep_link().on_open_url(move |event| {
				for url in event.urls() {
					if let Some(route) = launcher_route(&url) {
						let _ = handle.emit_to("main", "urod-route", route);
					}
				}
			});
			#[cfg(debug_assertions)]
			{
				dev_bridge::start_bridge(app.handle()).map_err(std::io::Error::other)?;
			}
			Ok(())
		});
	#[cfg(debug_assertions)]
	let builder = builder.invoke_handler(tauri::generate_handler![
		gallery::gallery_list,
		gallery::gallery_thumbnail,
		gallery::gallery_read,
		gallery::gallery_save,
		gallery::gallery_export,
		gallery::gallery_copy,
		gallery::gallery_open,
		news::news_feed,
		news::news_open,
		snapshot,
		initial_route,
		account_commands::add_offline,
		account_commands::rename_offline,
		account_commands::set_active,
		account_commands::remove_account,
		account_commands::refresh_account,
		settings_commands::save_settings,
		settings_commands::system_memory_budget,
		settings_commands::save_customization,
		settings_commands::save_looks,
		skin_commands::skin,
		skin_commands::skin_access,
		skin_commands::skin_library_list,
		skin_commands::skin_library_history,
		skin_commands::skin_library_save,
		skin_commands::skin_library_rename,
		skin_commands::skin_library_update,
		skin_commands::skin_library_remove,
		skin_commands::skin_library_apply,
		skin_commands::skin_library_reset,
		skin_commands::skin_import_current,
		skin_commands::skin_profile,
		urodgame_status,
		restart_launcher,
		open_debug_console,
		diagnostic_events,
		diagnostic_event,
		diagnostic_report,
		diagnostic_export,
		diagnostic_export_logs,
		account_commands::microsoft_login,
		core_commands::ely_login,
		core_commands::core_instances,
		core_commands::core_create_instance,
		core_commands::core_edit_instance,
		core_commands::core_delete_instance,
		core_commands::core_duplicate_instance,
		core_commands::core_content,
		core_commands::core_toggle_content,
		core_commands::core_remove_content,
		core_commands::core_check_updates,
		core_commands::core_update_content,
		core_commands::core_rollback,
		core_commands::core_rollback_available,
		core_commands::core_search,
		core_commands::core_project,
		core_commands::core_versions,
		core_commands::core_install_content,
		core_commands::core_install_modpack,
		core_commands::core_install_game,
		core_commands::core_launch,
		core_commands::core_stop,
		core_commands::account_statistics,
		core_commands::core_game_log_tail,
		core_commands::core_jobs,
		core_commands::core_cancel,
		core_commands::core_game_versions,
		core_commands::core_loader_versions,
		core_commands::core_categories,
		core_commands::core_open_folder,
		core_commands::core_worlds,
		core_commands::core_open_world,
		core_commands::core_project_summaries,
		core_commands::core_open_backup_folder,
		core_commands::pick_instance_icon,
		core_commands::core_java_runtimes,
		core_commands::core_detect_instance_java,
		core_commands::core_pick_java,
		core_commands::core_select_java,
		core_commands::core_java_download,
		core_commands::pick_import_pack,
		core_commands::core_import_pack,
		core_commands::pick_export_pack,
		core_commands::core_export_pack,
		core_commands::core_editions,
		core_commands::core_install_edition,
		core_commands::core_check_edition_update,
		core_commands::core_apply_edition_update,
		core_commands::core_resume_edition_install,
		library_commands::core_set_instance_details,
		library_commands::core_servers,
		library_commands::core_add_server,
		library_commands::core_remove_server,
		library_commands::core_ping_server,
		library_commands::core_world_backups,
		library_commands::core_backup_world,
		library_commands::core_restore_world,
		library_commands::core_delete_world,
		library_commands::core_delete_world_backup,
		library_commands::pick_content_files,
		library_commands::core_add_files,
		library_commands::core_find_untracked_content,
		library_commands::core_share_log,
		library_commands::core_storage_usage,
		library_commands::core_empty_trash,
		library_commands::core_clear_logs,
		library_commands::core_create_shortcut,
		launcher_updates::launcher_check_update,
		launcher_updates::launcher_install_update,
		account_commands::cancel_login,
		dev_bridge::__dev_bridge_result
	]);
	#[cfg(not(debug_assertions))]
	let builder = builder.invoke_handler(tauri::generate_handler![
		gallery::gallery_list,
		gallery::gallery_thumbnail,
		gallery::gallery_read,
		gallery::gallery_save,
		gallery::gallery_export,
		gallery::gallery_copy,
		gallery::gallery_open,
		news::news_feed,
		news::news_open,
		snapshot,
		initial_route,
		account_commands::add_offline,
		account_commands::rename_offline,
		account_commands::set_active,
		account_commands::remove_account,
		account_commands::refresh_account,
		settings_commands::save_settings,
		settings_commands::system_memory_budget,
		settings_commands::save_customization,
		settings_commands::save_looks,
		skin_commands::skin,
		skin_commands::skin_access,
		skin_commands::skin_library_list,
		skin_commands::skin_library_history,
		skin_commands::skin_library_save,
		skin_commands::skin_library_rename,
		skin_commands::skin_library_update,
		skin_commands::skin_library_remove,
		skin_commands::skin_library_apply,
		skin_commands::skin_library_reset,
		skin_commands::skin_import_current,
		skin_commands::skin_profile,
		urodgame_status,
		restart_launcher,
		open_debug_console,
		diagnostic_events,
		diagnostic_event,
		diagnostic_report,
		diagnostic_export,
		diagnostic_export_logs,
		account_commands::microsoft_login,
		core_commands::ely_login,
		core_commands::core_instances,
		core_commands::core_create_instance,
		core_commands::core_edit_instance,
		core_commands::core_delete_instance,
		core_commands::core_duplicate_instance,
		core_commands::core_content,
		core_commands::core_toggle_content,
		core_commands::core_remove_content,
		core_commands::core_check_updates,
		core_commands::core_update_content,
		core_commands::core_rollback,
		core_commands::core_rollback_available,
		core_commands::core_search,
		core_commands::core_project,
		core_commands::core_versions,
		core_commands::core_install_content,
		core_commands::core_install_modpack,
		core_commands::core_install_game,
		core_commands::core_launch,
		core_commands::core_stop,
		core_commands::account_statistics,
		core_commands::core_game_log_tail,
		core_commands::core_jobs,
		core_commands::core_cancel,
		core_commands::core_game_versions,
		core_commands::core_loader_versions,
		core_commands::core_categories,
		core_commands::core_open_folder,
		core_commands::core_worlds,
		core_commands::core_open_world,
		core_commands::core_project_summaries,
		core_commands::core_open_backup_folder,
		core_commands::pick_instance_icon,
		core_commands::core_java_runtimes,
		core_commands::core_detect_instance_java,
		core_commands::core_pick_java,
		core_commands::core_select_java,
		core_commands::core_java_download,
		core_commands::pick_import_pack,
		core_commands::core_import_pack,
		core_commands::pick_export_pack,
		core_commands::core_export_pack,
		core_commands::core_editions,
		core_commands::core_install_edition,
		core_commands::core_check_edition_update,
		core_commands::core_apply_edition_update,
		core_commands::core_resume_edition_install,
		library_commands::core_set_instance_details,
		library_commands::core_servers,
		library_commands::core_add_server,
		library_commands::core_remove_server,
		library_commands::core_ping_server,
		library_commands::core_world_backups,
		library_commands::core_backup_world,
		library_commands::core_restore_world,
		library_commands::core_delete_world,
		library_commands::core_delete_world_backup,
		library_commands::pick_content_files,
		library_commands::core_add_files,
		library_commands::core_find_untracked_content,
		library_commands::core_share_log,
		library_commands::core_storage_usage,
		library_commands::core_empty_trash,
		library_commands::core_clear_logs,
		library_commands::core_create_shortcut,
		launcher_updates::launcher_check_update,
		launcher_updates::launcher_install_update,
		account_commands::cancel_login
	]);
	builder.build(tauri::generate_context!())?.run(|_, event| {
		if let tauri::RunEvent::Exit = event {
			diagnostics::shutdown();
		}
	});
	Ok(())
}

#[cfg(test)]
mod boundary_tests {
	use super::*;
	#[cfg(windows)]
	#[test]
	fn windows_startup_window_fits_scaled_monitor() {
		let size = |width, height| tauri::PhysicalSize::new(width, height);
		assert_eq!(
			fitted_inner_size(size(1240, 820), size(1256, 850), size(1920, 1040)),
			None
		);
		assert_eq!(
			fitted_inner_size(size(1550, 1025), size(1570, 1060), size(1600, 860)),
			Some(size(1550, 809))
		);
		assert_eq!(
			fitted_inner_size(size(1860, 1230), size(1880, 1260), size(1920, 1040)),
			Some(size(1860, 994))
		);
	}

	#[test]
	fn deep_links_only_navigate_known_local_routes() {
		for route in [
			"home", "library", "content", "accounts", "skins", "settings",
		] {
			let url = url::Url::parse(&format!("urod://{route}/")).expect("route URL");
			assert_eq!(launcher_route(&url).as_deref(), Some(route));
		}
		let launch = "urodlauncher://launch/12345678-1234-4234-9234-123456789abc";
		assert_eq!(
			launcher_route(&url::Url::parse(launch).expect("launch URL")).as_deref(),
			Some("launch/12345678-1234-4234-9234-123456789abc")
		);
		for value in [
			"modrinth://library",
			"urodlauncher://launch",
			"urodlauncher://launch/../settings",
			"urodlauncher://launch/12345678-1234-4234-9234-123456789abc?x=1",
			"urod://hosting",
			"urod://content/install",
			"urod://accounts?code=secret",
			"urod://content#install",
			"urod://user:secret@home",
			"https://home/",
			"urod://home:443/",
		] {
			assert!(launcher_route(&url::Url::parse(value).expect("test URL")).is_none());
		}
	}
}
