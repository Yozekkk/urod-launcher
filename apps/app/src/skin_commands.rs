//! Native IPC adapters for skin operations.
use crate::{
	AppState, auth_error, local, skin_library,
	skin_profile::{self, ProfileApi, SkinProfile},
	skins,
	storage::Result,
};

async fn licensed_account(state: &AppState, account: &str) -> Result<urod_app_lib::GameSession> {
	let profile = state.store().await?.account(account).await?;
	if profile.kind != "microsoft" {
		return Err("Управление скинами доступно только лицензионному аккаунту Microsoft".into());
	}
	state
		.auth
		.licensed_session(uuid::Uuid::parse_str(account).map_err(|_| "Некорректный UUID")?)
		.await
		.map_err(auth_error)
}
#[tauri::command]
pub(crate) async fn skin_access(
	window: tauri::WebviewWindow,
	state: tauri::State<'_, AppState>,
	account: String,
) -> Result<()> {
	local(&window)?;
	licensed_account(&state, &account).await?;
	Ok(())
}

#[tauri::command]
pub(crate) async fn skin(
	window: tauri::WebviewWindow,
	state: tauri::State<'_, AppState>,
	uuid: String,
	force: Option<bool>,
) -> Result<skins::Skin> {
	local(&window)?;
	let store = state.store().await?;
	{
		let account = store.account(&uuid).await?;
		if account.kind == "offline"
			&& let Some(local_skin) = skin_library::local_skin(store, &uuid).await?
		{
			return Ok(local_skin);
		}
		state
			.skins
			.load(&account, store, force.unwrap_or(false))
			.await
	}
}
#[tauri::command]
pub(crate) async fn skin_library_list(
	window: tauri::WebviewWindow,
	state: tauri::State<'_, AppState>,
	account: String,
) -> Result<Vec<skin_library::SavedSkin>> {
	local(&window)?;
	let _verified_session = licensed_account(&state, &account).await?;
	skin_library::list(state.store().await?).await
}
#[tauri::command]
pub(crate) async fn skin_library_history(
	window: tauri::WebviewWindow,
	state: tauri::State<'_, AppState>,
	account: String,
) -> Result<Vec<skin_library::SkinHistoryEntry>> {
	local(&window)?;
	let _verified_session = licensed_account(&state, &account).await?;
	skin_library::history(state.store().await?, &account).await
}
#[tauri::command]
pub(crate) async fn skin_library_save(
	window: tauri::WebviewWindow,
	state: tauri::State<'_, AppState>,
	name: String,
	slim: bool,
	data: String,
	account: String,
	cape_id: Option<String>,
) -> Result<Vec<skin_library::SavedSkin>> {
	local(&window)?;
	let _verified_session = licensed_account(&state, &account).await?;
	let _gate = state.skin_gate.lock().await;
	skin_library::save(state.store().await?, &name, slim, &data, cape_id.as_deref()).await
}
#[tauri::command]
pub(crate) async fn skin_library_rename(
	window: tauri::WebviewWindow,
	state: tauri::State<'_, AppState>,
	id: String,
	name: String,
	slim: Option<bool>,
	account: String,
) -> Result<Vec<skin_library::SavedSkin>> {
	local(&window)?;
	let _verified_session = licensed_account(&state, &account).await?;
	let _gate = state.skin_gate.lock().await;
	skin_library::rename(state.store().await?, &id, &name, slim).await
}
#[tauri::command]
#[allow(clippy::too_many_arguments)] // Flat IPC arguments keep the existing frontend contract.
pub(crate) async fn skin_library_update(
	window: tauri::WebviewWindow,
	state: tauri::State<'_, AppState>,
	id: String,
	name: String,
	slim: bool,
	data: Option<String>,
	account: String,
	cape_id: Option<String>,
) -> Result<Vec<skin_library::SavedSkin>> {
	local(&window)?;
	let _verified_session = licensed_account(&state, &account).await?;
	let _gate = state.skin_gate.lock().await;
	skin_library::update(
		state.store().await?,
		&id,
		&name,
		slim,
		data.as_deref(),
		cape_id.as_deref(),
	)
	.await
}
#[tauri::command]
pub(crate) async fn skin_library_remove(
	window: tauri::WebviewWindow,
	state: tauri::State<'_, AppState>,
	id: String,
	account: String,
) -> Result<Vec<skin_library::SavedSkin>> {
	local(&window)?;
	let _verified_session = licensed_account(&state, &account).await?;
	let _gate = state.skin_gate.lock().await;
	skin_library::remove(state.store().await?, &id).await
}
#[tauri::command]
pub(crate) async fn skin_library_apply(
	window: tauri::WebviewWindow,
	state: tauri::State<'_, AppState>,
	id: String,
	account: String,
) -> Result<Vec<skin_library::SavedSkin>> {
	local(&window)?;
	let verified_session = licensed_account(&state, &account).await?;
	let _gate = state.skin_gate.lock().await;
	let store = state.store().await?;
	let api = ProfileApi::new(&account, verified_session.token())?;
	skin_profile::apply(&state.skins, store, &api, &id).await
}
#[tauri::command]
pub(crate) async fn skin_library_reset(
	window: tauri::WebviewWindow,
	state: tauri::State<'_, AppState>,
	account: String,
) -> Result<Vec<skin_library::SavedSkin>> {
	local(&window)?;
	let verified_session = licensed_account(&state, &account).await?;
	let _gate = state.skin_gate.lock().await;
	let store = state.store().await?;
	let api = ProfileApi::new(&account, verified_session.token())?;
	skin_profile::reset(&state.skins, store, &api).await
}
#[tauri::command]
pub(crate) async fn skin_import_current(
	window: tauri::WebviewWindow,
	state: tauri::State<'_, AppState>,
	account: String,
) -> Result<Vec<skin_library::SavedSkin>> {
	local(&window)?;
	let verified_session = licensed_account(&state, &account).await?;
	let _gate = state.skin_gate.lock().await;
	let store = state.store().await?;
	let api = ProfileApi::new(&account, verified_session.token())?;
	skin_profile::import_current(&state.skins, store, &api).await
}
#[tauri::command]
pub(crate) async fn skin_profile(
	window: tauri::WebviewWindow,
	state: tauri::State<'_, AppState>,
	account: String,
	force: Option<bool>,
) -> Result<SkinProfile> {
	local(&window)?;
	let verified_session = licensed_account(&state, &account).await?;
	let store = state.store().await?;
	let api = ProfileApi::new(&account, verified_session.token())?;
	let (current, capes) = {
		// Synchronization rewrites the library index.
		let _gate = state.skin_gate.lock().await;
		skin_profile::load_current(&state.skins, store, &api, force.unwrap_or(false)).await?
	};
	let capes = skin_profile::load_capes(&state.skins, store, &capes).await;
	Ok(SkinProfile { current, capes })
}
