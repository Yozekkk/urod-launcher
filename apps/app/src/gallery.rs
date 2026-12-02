//! Screenshots are addressed by instance and filename, never arbitrary frontend paths.
use crate::{AppState, local, storage::Result};
use base64::Engine as _;
use serde::Serialize;
use std::{
	path::{Path, PathBuf},
	time::UNIX_EPOCH,
};
use tauri_plugin_opener::OpenerExt;

#[derive(Serialize)]
pub(crate) struct Screenshot {
	instance_id: String,
	instance_name: String,
	name: String,
	created: u64,
	modified: u64,
}
fn filename(name: &str) -> bool {
	!name.is_empty()
		&& !name.contains(['/', '\\', ':'])
		&& !name.starts_with('.')
		&& Path::new(name)
			.extension()
			.is_some_and(|e| e.eq_ignore_ascii_case("png"))
}
async fn resolve(state: &AppState, id: &str, name: &str) -> Result<PathBuf> {
	if !filename(name) {
		return Err("Некорректное имя скриншота".into());
	}
	let instance = state
		.engine()
		.await?
		.instance(id)
		.await
		.map_err(|e| e.to_string())?;
	let instance_root = tokio::fs::canonicalize(&instance.directory)
		.await
		.map_err(|e| e.to_string())?;
	let root = tokio::fs::canonicalize(instance_root.join("screenshots"))
		.await
		.map_err(|e| e.to_string())?;
	let path = tokio::fs::canonicalize(root.join(name))
		.await
		.map_err(|e| e.to_string())?;
	if !root.starts_with(&instance_root) || path.parent() != Some(root.as_path()) {
		return Err("Скриншот находится вне сборки".into());
	}
	Ok(path)
}
#[tauri::command]
pub(crate) async fn gallery_list(
	window: tauri::WebviewWindow,
	state: tauri::State<'_, AppState>,
) -> Result<Vec<Screenshot>> {
	local(&window)?;
	let mut result = Vec::new();
	for instance in state
		.engine()
		.await?
		.instances()
		.await
		.map_err(|e| e.to_string())?
	{
		let Ok(mut entries) =
			tokio::fs::read_dir(Path::new(&instance.directory).join("screenshots")).await
		else {
			continue;
		};
		while let Some(entry) = entries.next_entry().await.map_err(|e| e.to_string())? {
			let name = entry.file_name().to_string_lossy().into_owned();
			if !filename(&name) || resolve(&state, &instance.id, &name).await.is_err() {
				continue;
			}
			let Ok(meta) = entry.metadata().await else {
				continue;
			};
			if !meta.is_file() {
				continue;
			}
			let seconds = |t: std::io::Result<std::time::SystemTime>| {
				t.ok()
					.and_then(|t| t.duration_since(UNIX_EPOCH).ok())
					.map_or(0, |d| d.as_secs())
			};
			result.push(Screenshot {
				instance_id: instance.id.clone(),
				instance_name: instance.name.clone(),
				name,
				created: seconds(meta.created().or_else(|_| meta.modified())),
				modified: seconds(meta.modified()),
			});
		}
	}
	result.sort_by_key(|s| std::cmp::Reverse(s.created));
	Ok(result)
}
#[tauri::command]
pub(crate) async fn gallery_image(
	window: tauri::WebviewWindow,
	state: tauri::State<'_, AppState>,
	instance_id: String,
	name: String,
	thumbnail: bool,
) -> Result<String> {
	local(&window)?;
	let path = resolve(&state, &instance_id, &name).await?;
	tokio::task::spawn_blocking(move || {
		if std::fs::metadata(&path).map_err(|e| e.to_string())?.len() > 32 * 1024 * 1024 {
			return Err("Скриншот превышает 32 MiB".into());
		}
		let mut reader = image::ImageReader::open(path).map_err(|e| e.to_string())?;
		let mut limits = image::Limits::default();
		limits.max_image_width = Some(16384);
		limits.max_image_height = Some(16384);
		limits.max_alloc = Some(128 * 1024 * 1024);
		reader.limits(limits);
		let image = reader
			.decode()
			.map_err(|_| "Не удалось прочитать PNG".to_string())?;
		let image = if thumbnail {
			image.thumbnail(360, 220)
		} else {
			image
		};
		let mut png = std::io::Cursor::new(Vec::new());
		image
			.write_to(&mut png, image::ImageFormat::Png)
			.map_err(|e| e.to_string())?;
		Ok(format!(
			"data:image/png;base64,{}",
			base64::engine::general_purpose::STANDARD.encode(png.into_inner())
		))
	})
	.await
	.map_err(|e| e.to_string())?
}
#[tauri::command]
pub(crate) async fn gallery_open(
	window: tauri::WebviewWindow,
	app: tauri::AppHandle,
	state: tauri::State<'_, AppState>,
	instance_id: String,
	name: String,
	folder: bool,
) -> Result<()> {
	local(&window)?;
	let path = resolve(&state, &instance_id, &name).await?;
	if folder {
		app.opener()
			.reveal_item_in_dir(path)
			.map_err(|e| e.to_string())
	} else {
		app.opener()
			.open_path(path.to_string_lossy(), None::<&str>)
			.map_err(|e| e.to_string())
	}
}
#[cfg(test)]
mod tests {
	use super::*;
	#[test]
	fn filename_rejects_traversal() {
		for s in [
			"../x.png", "a/b.png", "a\\b.png", ".x.png", "C:x.png", "x.svg",
		] {
			assert!(!filename(s));
		}
		assert!(filename("2026-11-29_12.00.00.png"));
	}
}
