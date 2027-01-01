//! Native IPC adapters for settings operations.
use crate::{
	AppState, core_commands, local,
	storage::{Result, Settings, Snapshot},
};

#[tauri::command]
pub(crate) fn system_memory_budget(
	window: tauri::WebviewWindow,
) -> Result<urod_launcher_core::resources::MemoryBudget> {
	local(&window)?;
	Ok(urod_launcher_core::resources::memory_budget())
}

#[tauri::command]
pub(crate) async fn save_settings(
	window: tauri::WebviewWindow,
	state: tauri::State<'_, AppState>,
	mut settings: Settings,
) -> Result<Snapshot> {
	local(&window)?;
	// The settings page edits a copy that may be older than the saved looks.
	settings.looks = state.store().await?.snapshot().await?.settings.looks;
	if !settings.java_path.trim().is_empty() {
		state
			.engine()
			.await?
			.validate_java(&settings.java_path, None)
			.await
			.map_err(core_commands::core_error)?;
	}
	for (major, path) in &settings.java_paths {
		if path.trim().is_empty() {
			continue;
		}
		let runtime = state
			.engine()
			.await?
			.validate_java(path, None)
			.await
			.map_err(core_commands::core_error)?;
		if runtime.major != *major {
			return Err(format!(
				"Выбранная Java {major} имеет версию {}",
				runtime.major
			));
		}
	}
	state.store().await?.settings(settings).await
}
#[tauri::command]
pub(crate) async fn save_customization(
	window: tauri::WebviewWindow,
	state: tauri::State<'_, AppState>,
	customization: serde_json::Value,
) -> Result<Snapshot> {
	local(&window)?;
	if !customization.is_object()
		|| serde_json::to_vec(&customization)
			.map_err(|_| "Некорректная кастомизация")?
			.len() > 2_900_000
	{
		return Err("Некорректная кастомизация".into());
	}
	let store = state.store().await?;
	let mut settings = store.snapshot().await?.settings;
	settings.customization = customization;
	store.settings(settings).await
}
/// Stores the player's named looks. The page checks every look again before applying it.
#[tauri::command]
pub(crate) async fn save_looks(
	window: tauri::WebviewWindow,
	state: tauri::State<'_, AppState>,
	looks: Vec<serde_json::Value>,
) -> Result<Snapshot> {
	local(&window)?;
	let store = state.store().await?;
	let mut settings = store.snapshot().await?.settings;
	settings.looks = looks;
	store.settings(settings).await
}
