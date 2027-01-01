//! Native adapters for library organisation, worlds, servers, own files and disk space.
use crate::{
	AppState,
	core_commands::{FileGrant, core_error, engine, grant, job},
	local,
	storage::Result,
};
use std::path::{Path, PathBuf};
use tauri::{Emitter, Manager};
use tauri_plugin_dialog::DialogExt;
use urod_launcher_core::{
	Instance, InstanceDetails, Server, ServerStatus, StorageUsage, WorldBackup,
};

/// Files from the desktop are usable only after a real drop, so the page cannot name any path.
pub(crate) fn handle_drag(window: &tauri::Window, event: &tauri::DragDropEvent) {
	if window.label() != "main" {
		return;
	}
	let accepted = |paths: &[PathBuf]| -> Vec<PathBuf> {
		paths
			.iter()
			.filter(|path| {
				path.extension().is_some_and(|extension| {
					["jar", "zip", "mrpack"]
						.iter()
						.any(|allowed| extension.eq_ignore_ascii_case(allowed))
				})
			})
			.filter_map(|path| std::fs::canonicalize(path).ok())
			.filter(|path| path.is_file())
			.take(200)
			.collect()
	};
	let _ = match event {
		tauri::DragDropEvent::Enter { paths, .. } => {
			window.emit_to("main", "files-dragged", !accepted(paths).is_empty())
		}
		tauri::DragDropEvent::Leave => window.emit_to("main", "files-dragged", false),
		tauri::DragDropEvent::Drop { paths, .. } => {
			let paths = accepted(paths);
			let state = window.state::<AppState>();
			let mut grants = tauri::async_runtime::block_on(state.file_grants.lock());
			grants.extend(paths.iter().cloned().map(|path| (path, FileGrant::Import)));
			drop(grants);
			let _ = window.emit_to("main", "files-dragged", false);
			let paths: Vec<_> = paths.iter().map(|path| path.to_string_lossy()).collect();
			if paths.is_empty() {
				return;
			}
			window.emit_to("main", "files-dropped", paths)
		}
		_ => Ok(()),
	};
}

#[tauri::command]
pub async fn core_set_instance_details(
	window: tauri::WebviewWindow,
	state: tauri::State<'_, AppState>,
	instance_id: String,
	details: InstanceDetails,
) -> Result<Instance> {
	engine(&window, &state)
		.await?
		.set_instance_details(&instance_id, details)
		.await
		.map_err(core_error)
}
#[tauri::command]
pub async fn core_servers(
	window: tauri::WebviewWindow,
	state: tauri::State<'_, AppState>,
	instance_id: String,
) -> Result<Vec<Server>> {
	engine(&window, &state)
		.await?
		.servers(&instance_id)
		.await
		.map_err(core_error)
}
#[tauri::command]
pub async fn core_add_server(
	window: tauri::WebviewWindow,
	state: tauri::State<'_, AppState>,
	instance_id: String,
	name: String,
	address: String,
) -> Result<Vec<Server>> {
	engine(&window, &state)
		.await?
		.add_server(&instance_id, &name, &address)
		.await
		.map_err(core_error)
}
#[tauri::command]
pub async fn core_remove_server(
	window: tauri::WebviewWindow,
	state: tauri::State<'_, AppState>,
	instance_id: String,
	index: usize,
	address: String,
) -> Result<Vec<Server>> {
	engine(&window, &state)
		.await?
		.remove_server(&instance_id, index, &address)
		.await
		.map_err(core_error)
}
#[tauri::command]
pub async fn core_ping_server(
	window: tauri::WebviewWindow,
	address: String,
) -> Result<ServerStatus> {
	local(&window)?;
	urod_launcher_core::ping_server(&address)
		.await
		.map_err(core_error)
}
#[tauri::command]
pub async fn core_world_backups(
	window: tauri::WebviewWindow,
	state: tauri::State<'_, AppState>,
	instance_id: String,
) -> Result<Vec<WorldBackup>> {
	engine(&window, &state)
		.await?
		.world_backups(&instance_id)
		.await
		.map_err(core_error)
}
#[tauri::command]
pub async fn core_backup_world(
	window: tauri::WebviewWindow,
	state: tauri::State<'_, AppState>,
	instance_id: String,
	folder: String,
) -> Result<Vec<WorldBackup>> {
	engine(&window, &state)
		.await?
		.backup_world(&instance_id, &folder)
		.await
		.map_err(core_error)
}
#[tauri::command]
pub async fn core_restore_world(
	window: tauri::WebviewWindow,
	state: tauri::State<'_, AppState>,
	instance_id: String,
	file: String,
) -> Result<String> {
	engine(&window, &state)
		.await?
		.restore_world(&instance_id, &file)
		.await
		.map_err(core_error)
}
#[tauri::command]
pub async fn core_delete_world(
	window: tauri::WebviewWindow,
	state: tauri::State<'_, AppState>,
	instance_id: String,
	folder: String,
) -> Result<()> {
	engine(&window, &state)
		.await?
		.delete_world(&instance_id, &folder)
		.await
		.map_err(core_error)
}
#[tauri::command]
pub async fn core_delete_world_backup(
	window: tauri::WebviewWindow,
	state: tauri::State<'_, AppState>,
	instance_id: String,
	file: String,
) -> Result<Vec<WorldBackup>> {
	engine(&window, &state)
		.await?
		.delete_world_backup(&instance_id, &file)
		.await
		.map_err(core_error)
}
#[tauri::command]
pub async fn pick_content_files(
	window: tauri::WebviewWindow,
	app: tauri::AppHandle,
	state: tauri::State<'_, AppState>,
) -> Result<Vec<String>> {
	local(&window)?;
	let selected = tokio::task::spawn_blocking(move || {
		app.dialog()
			.file()
			.set_title("Выберите моды, ресурспаки или шейдеры")
			.add_filter("Моды, ресурспаки, шейдеры", &["jar", "zip"])
			.blocking_pick_files()
	})
	.await
	.map_err(|_| "Не удалось открыть диалог выбора файла".to_string())?
	.unwrap_or_default();
	let mut paths = Vec::new();
	for file in selected {
		let path = file
			.into_path()
			.map_err(|_| "Поддерживаются только локальные файлы".to_string())?;
		let path = tokio::fs::canonicalize(path)
			.await
			.map_err(|_| "Выбранный файл недоступен".to_string())?;
		state
			.file_grants
			.lock()
			.await
			.insert(path.clone(), FileGrant::Import);
		paths.push(path.to_string_lossy().into_owned());
	}
	Ok(paths)
}
#[tauri::command]
pub async fn core_add_files(
	window: tauri::WebviewWindow,
	app: tauri::AppHandle,
	state: tauri::State<'_, AppState>,
	instance_id: String,
	paths: Vec<String>,
) -> Result<String> {
	let e = engine(&window, &state).await?;
	let mut files = Vec::new();
	for path in &paths {
		files.push(grant(&state, path, FileGrant::Import).await?);
	}
	let id = instance_id.clone();
	Ok(job(
		app,
		e,
		"add_files",
		Some(&id),
		move |e, op| async move {
			e.add_local_files(&instance_id, &files, &op)
				.await
				.map(|_| ())
		},
	))
}
#[tauri::command]
pub async fn core_find_untracked_content(
	window: tauri::WebviewWindow,
	state: tauri::State<'_, AppState>,
	instance_id: String,
) -> Result<usize> {
	engine(&window, &state)
		.await?
		.find_untracked_content(&instance_id)
		.await
		.map_err(core_error)
}
#[tauri::command]
pub async fn core_share_log(
	window: tauri::WebviewWindow,
	state: tauri::State<'_, AppState>,
	instance_id: String,
) -> Result<String> {
	let e = engine(&window, &state).await?;
	let names: Vec<_> = state
		.store()
		.await?
		.snapshot()
		.await?
		.accounts
		.into_iter()
		.map(|account| account.nickname)
		.collect();
	e.share_game_log(&instance_id, &names)
		.await
		.map_err(core_error)
}
#[tauri::command]
pub async fn core_storage_usage(
	window: tauri::WebviewWindow,
	state: tauri::State<'_, AppState>,
) -> Result<StorageUsage> {
	engine(&window, &state)
		.await?
		.storage_usage()
		.await
		.map_err(core_error)
}
#[tauri::command]
pub async fn core_empty_trash(
	window: tauri::WebviewWindow,
	state: tauri::State<'_, AppState>,
) -> Result<()> {
	engine(&window, &state)
		.await?
		.empty_trash()
		.await
		.map_err(core_error)
}
#[tauri::command]
pub async fn core_clear_logs(
	window: tauri::WebviewWindow,
	state: tauri::State<'_, AppState>,
) -> Result<()> {
	engine(&window, &state)
		.await?
		.clear_old_logs()
		.await
		.map_err(core_error)
}

/// A shortcut opens the launcher by its own link, so it keeps working after an update.
#[cfg_attr(not(any(windows, test)), allow(dead_code))]
fn windows_shortcut(id: &str, executable: &Path) -> String {
	let mut text = format!("[InternetShortcut]\r\nURL=urodlauncher://launch/{id}\r\n");
	// Windows reads this file in the system code page, so only an ASCII path is safe.
	if let Some(path) = executable.to_str().filter(|path| path.is_ascii()) {
		text.push_str(&format!("IconFile={path}\r\nIconIndex=0\r\n"));
	}
	text
}
#[cfg_attr(windows, allow(dead_code))]
fn linux_shortcut(id: &str, name: &str) -> String {
	format!(
		"[Desktop Entry]\nType=Application\nName={name}\nComment=Minecraft\nExec=xdg-open urodlauncher://launch/{id}\nTerminal=false\nCategories=Game;\n"
	)
}
#[tauri::command]
pub async fn core_create_shortcut(
	window: tauri::WebviewWindow,
	state: tauri::State<'_, AppState>,
	instance_id: String,
) -> Result<String> {
	let instance = engine(&window, &state)
		.await?
		.instance(&instance_id)
		.await
		.map_err(core_error)?;
	let desktop = dirs::desktop_dir()
		.filter(|path| path.is_dir())
		.ok_or("Папка рабочего стола не найдена")?;
	#[cfg(windows)]
	let (extension, text) = (
		"url",
		windows_shortcut(
			&instance.id,
			&std::env::current_exe().map_err(|_| "Не удалось найти файл лаунчера")?,
		),
	);
	#[cfg(not(windows))]
	let (extension, text) = ("desktop", linux_shortcut(&instance.id, &instance.name));
	let path = write_shortcut(&desktop, &instance.name, extension, &text)
		.map_err(|_| "Не удалось сохранить ярлык на рабочем столе".to_string())?;
	Ok(path
		.file_stem()
		.map(|name| name.to_string_lossy().into_owned())
		.unwrap_or_default())
}
/// Another file with the same name is never replaced.
fn write_shortcut(
	desktop: &Path,
	name: &str,
	extension: &str,
	text: &str,
) -> std::io::Result<PathBuf> {
	use std::io::Write;
	for number in 1..100 {
		let path = desktop.join(if number == 1 {
			format!("{name}.{extension}")
		} else {
			format!("{name} ({number}).{extension}")
		});
		if std::fs::read_to_string(&path).is_ok_and(|current| current == text) {
			return Ok(path);
		}
		match std::fs::File::create_new(&path) {
			Ok(mut file) => {
				file.write_all(text.as_bytes())?;
				#[cfg(unix)]
				{
					use std::os::unix::fs::PermissionsExt;
					file.set_permissions(std::fs::Permissions::from_mode(0o755))?;
				}
				return Ok(path);
			}
			Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {}
			Err(error) => return Err(error),
		}
	}
	Err(std::io::ErrorKind::AlreadyExists.into())
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn shortcuts_open_the_link_and_never_replace_files() {
		let text = windows_shortcut("id", Path::new(r"C:\Urod\App.exe"));
		assert!(text.contains("URL=urodlauncher://launch/id\r\nIconFile=C:\\Urod\\App.exe"));
		assert!(
			!windows_shortcut("id", Path::new(r"C:\Пользователь\App.exe")).contains("IconFile")
		);
		assert!(linux_shortcut("id", "Сборка").contains("Name=Сборка\n"));

		let desktop = std::env::temp_dir().join(format!("urod-shortcut-{}", uuid::Uuid::new_v4()));
		std::fs::create_dir(&desktop).unwrap();
		std::fs::write(desktop.join("Pack.url"), "foreign").unwrap();
		let first = write_shortcut(&desktop, "Pack", "url", &text).unwrap();
		assert_eq!(first, desktop.join("Pack (2).url"));
		assert_eq!(
			write_shortcut(&desktop, "Pack", "url", &text).unwrap(),
			first
		);
		assert_eq!(std::fs::read(desktop.join("Pack.url")).unwrap(), b"foreign");
		std::fs::remove_dir_all(desktop).unwrap();
	}
}
