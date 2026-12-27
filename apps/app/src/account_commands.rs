//! Native IPC adapters for account operations.
use crate::{
	AppState, local,
	storage::{Result, Snapshot},
};
use std::sync::atomic::Ordering;
use tauri::{Emitter, Manager};

#[tauri::command]
pub(crate) async fn add_offline(
	window: tauri::WebviewWindow,
	state: tauri::State<'_, AppState>,
	nickname: String,
) -> Result<Snapshot> {
	local(&window)?;
	state.store().await?.add_offline(&nickname).await
}
#[tauri::command]
pub(crate) async fn rename_offline(
	window: tauri::WebviewWindow,
	state: tauri::State<'_, AppState>,
	uuid: String,
	nickname: String,
) -> Result<Snapshot> {
	local(&window)?;
	let store = state.store().await?;
	store.rename(&uuid, &nickname).await
}
#[tauri::command]
pub(crate) async fn set_active(
	window: tauri::WebviewWindow,
	state: tauri::State<'_, AppState>,
	uuid: String,
) -> Result<Snapshot> {
	local(&window)?;
	state.store().await?.activate(&uuid).await
}
#[tauri::command]
pub(crate) async fn remove_account(
	window: tauri::WebviewWindow,
	state: tauri::State<'_, AppState>,
	uuid: String,
) -> Result<Snapshot> {
	local(&window)?;
	let store = state.store().await?;
	let account = store.account(&uuid).await?;
	let _auth_gate = if account.kind != "offline" {
		Some(
			state
				.login
				.try_lock()
				.map_err(|_| "Дождитесь завершения операции с аккаунтом".to_string())?,
		)
	} else {
		None
	};
	if account.kind == "microsoft" {
		state
			.auth
			.remove(uuid::Uuid::parse_str(&uuid).map_err(|_| "Некорректный UUID".to_string())?)
			.await
			.map_err(auth_error)?;
	}
	if account.kind == "ely_by" {
		state
			.ely_auth
			.remove(uuid::Uuid::parse_str(&uuid).map_err(|_| "Некорректный UUID".to_string())?)
			.await
			.map_err(|_| "Не удалось завершить сеанс Ely.by".to_string())?;
	}
	let result = store.remove(&uuid).await?;
	let _ = tokio::fs::remove_file(store.directory.join("skins").join(format!("{uuid}.png"))).await;
	Ok(result)
}
#[tauri::command]
pub(crate) async fn refresh_account(
	window: tauri::WebviewWindow,
	state: tauri::State<'_, AppState>,
	uuid: String,
) -> Result<Snapshot> {
	local(&window)?;
	let store = state.store().await?;
	let account = store.account(&uuid).await?;
	if account.kind == "offline" {
		return Err("Локальный профиль не требует обновления сеанса".into());
	}
	let _auth_gate = state
		.login
		.try_lock()
		.map_err(|_| "Дождитесь завершения операции с аккаунтом".to_string())?;
	let id = uuid::Uuid::parse_str(&uuid).map_err(|_| "Некорректный UUID".to_string())?;
	if account.kind == "ely_by" {
		let profile = state
			.ely_auth
			.refresh(id)
			.await
			.map_err(|_| "Не удалось обновить профиль Ely.by. Повторите вход.".to_string())?;
		return store.ely_by(profile, false).await;
	}
	let profile = state.auth.refresh(id).await.map_err(auth_error)?;
	let _ = tokio::fs::remove_file(store.directory.join("skins").join(format!("{uuid}.png"))).await;
	store.microsoft(profile, false).await
}
#[tauri::command]
pub(crate) async fn cancel_login(
	window: tauri::WebviewWindow,
	app: tauri::AppHandle,
	state: tauri::State<'_, AppState>,
) -> Result<()> {
	local(&window)?;
	state.cancellation.fetch_add(1, Ordering::SeqCst);
	if let Some(signin) = app.get_webview_window("signin") {
		let _ = signin.close();
	}
	Ok(())
}
pub(crate) fn auth_error(error: urod_app_lib::Error) -> String {
	use urod_app_lib::{AuthStep, AuthenticationError as Auth, Error};
	tracing::warn!(%error, "Microsoft account operation failed");
	match error {
		Error::Vault(_) => "Не удалось сохранить токены в системном хранилище. Разблокируйте хранилище ключей и повторите вход.".into(),
		Error::Authentication(Auth::MissingEntitlement) => {
			"На этом аккаунте Microsoft нет лицензии Minecraft Java Edition.".into()
		}
		Error::Authentication(Auth::HttpStatus {
			step: AuthStep::MinecraftProfile,
			status_code,
		}) if status_code.as_u16() == 404 => {
			"У аккаунта нет профиля Minecraft Java Edition. Создайте никнейм на minecraft.net и повторите вход.".into()
		}
		Error::Authentication(Auth::HttpStatus {
			step: AuthStep::XstsAuthorize | AuthStep::SisuAuthorize,
			status_code,
		}) => format!(
			"Xbox Live отклонил вход (HTTP {}). Проверьте, что у аккаунта есть профиль Xbox и нет возрастных ограничений.",
			status_code.as_u16()
		),
		Error::Authentication(Auth::Request { .. }) => {
			"Нет связи с серверами Microsoft. Проверьте подключение и повторите вход.".into()
		}
		Error::Authentication(Auth::HttpStatus { status_code, .. }) => format!(
			"Сервер авторизации отклонил запрос (HTTP {}). Повторите вход позже.",
			status_code.as_u16()
		),
		_ => "Не удалось войти через Microsoft. Проверьте подключение, наличие Minecraft Java Edition и повторите вход.".into(),
	}
}
/// Reuses the upstream external WebView OAuth/SISU flow and exact Microsoft callback.
#[tauri::command]
pub(crate) async fn microsoft_login(
	window: tauri::WebviewWindow,
	app: tauri::AppHandle,
	state: tauri::State<'_, AppState>,
) -> Result<Option<Snapshot>> {
	local(&window)?;
	let _gate = state
		.login
		.try_lock()
		.map_err(|_| "Вход через Microsoft уже открыт".to_string())?;
	let generation = state.cancellation.load(Ordering::SeqCst);
	let flow = state.auth.begin().await.map_err(auth_error)?;
	if state.cancellation.load(Ordering::SeqCst) != generation {
		return Ok(None);
	}
	let url = url::Url::parse(&flow.auth_request_uri)
		.map_err(|_| "Некорректный адрес Microsoft".to_string())?;
	if url.scheme() != "https" || url.host_str() != Some("login.live.com") {
		return Err("Некорректный адрес Microsoft".into());
	}
	let signin = tauri::WebviewWindowBuilder::new(&app, "signin", tauri::WebviewUrl::External(url))
		.title("Вход через Microsoft — UrodLauncher")
		.inner_size(960.0, 720.0)
		.min_inner_size(540.0, 560.0)
		.center()
		.focused(true)
		.on_navigation(|url| {
			url.scheme() == "https"
				&& url.host_str().is_some_and(|host| {
					host == "login.live.com"
						|| host.ends_with(".live.com")
						|| host == "login.microsoftonline.com"
						|| host.ends_with(".microsoft.com")
						|| host.ends_with(".msauth.net")
						|| host.ends_with(".msftauth.net")
				})
		})
		.build()
		.map_err(|_| "Не удалось открыть окно Microsoft".to_string())?;
	let _cleanup = scopeguard::guard(signin.clone(), |window| {
		let _ = window.close();
	});
	let _ = app.emit_to("main", "auth-progress", "browser");
	let deadline = tokio::time::Instant::now() + std::time::Duration::from_secs(600);
	while tokio::time::Instant::now() < deadline {
		if state.cancellation.load(Ordering::SeqCst) != generation || signin.title().is_err() {
			return Ok(None);
		}
		let current = signin
			.url()
			.map_err(|_| "Не удалось прочитать ответ Microsoft".to_string())?;
		if let Some(code) = flow.code_from_redirect(&current).map_err(auth_error)? {
			let _ = signin.close();
			let _ = app.emit_to("main", "auth-progress", "minecraft");
			let profile = state.auth.finish(&code, flow).await.map_err(auth_error)?;
			let store = state.store().await?;
			let existed = store.account(&profile.uuid.to_string()).await.is_ok();
			if state.cancellation.load(Ordering::SeqCst) != generation {
				if !existed {
					state.auth.remove(profile.uuid).await.map_err(auth_error)?;
				}
				return Ok(None);
			}
			let id = profile.uuid;
			let stored = store.microsoft(profile, true).await;
			if stored.is_err() && !existed {
				state.auth.remove(id).await.map_err(auth_error)?;
			}
			return stored.map(Some);
		}
		tokio::time::sleep(std::time::Duration::from_millis(150)).await;
	}
	Err("Время ожидания входа истекло. Попробуйте снова.".into())
}
