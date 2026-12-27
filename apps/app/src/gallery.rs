//! Screenshots are addressed by instance and filename, never arbitrary frontend paths.
use crate::{AppState, local, storage::Result};
use base64::Engine as _;
use serde::Serialize;
use std::{
	collections::HashMap,
	hash::{DefaultHasher, Hash, Hasher},
	io::Write,
	path::{Path, PathBuf},
	time::{SystemTime, UNIX_EPOCH},
};
use tauri::ipc::{InvokeBody, Request, Response};
use tauri_plugin_clipboard_manager::ClipboardExt;
use tauri_plugin_dialog::DialogExt;
use tauri_plugin_opener::OpenerExt;

const MAX_FILE: u64 = 256 * 1024 * 1024;
const MAX_SIDE: u32 = 16384;
const MAX_PIXELS: u64 = 64_000_000;
const PNG_SIGNATURE: &[u8] = b"\x89PNG\r\n\x1a\n";
/// Edited screenshots are Full HD at most: 1920 on the long side, 1080 on the short one.
const LIMIT_LONG: u32 = 1920;
const LIMIT_SHORT: u32 = 1080;

#[derive(Serialize, Hash)]
pub(crate) struct Screenshot {
	instance_id: String,
	instance_name: String,
	name: String,
	/// Milliseconds since the Unix epoch.
	created: u64,
	modified: u64,
	size: u64,
}
#[derive(Serialize)]
pub(crate) struct GalleryList {
	revision: String,
	/// `None` when nothing changed since the revision the window already has.
	screenshots: Option<Vec<Screenshot>>,
}
fn filename(name: &str) -> bool {
	!name.is_empty()
		&& !name.contains(['/', '\\', ':'])
		&& !name.starts_with('.')
		&& Path::new(name)
			.extension()
			.is_some_and(|e| e.eq_ignore_ascii_case("png"))
}
fn text(error: impl std::fmt::Display) -> String {
	error.to_string()
}
async fn blocking<T: Send + 'static>(
	work: impl FnOnce() -> Result<T> + Send + 'static,
) -> Result<T> {
	tokio::task::spawn_blocking(work).await.map_err(text)?
}
async fn resolve(state: &AppState, id: &str, name: &str) -> Result<PathBuf> {
	if !filename(name) {
		return Err("Некорректное имя скриншота".into());
	}
	let instance = state.engine().await?.instance(id).await.map_err(text)?;
	let instance_root = tokio::fs::canonicalize(&instance.directory)
		.await
		.map_err(text)?;
	let root = tokio::fs::canonicalize(instance_root.join("screenshots"))
		.await
		.map_err(text)?;
	let path = tokio::fs::canonicalize(root.join(name))
		.await
		.map_err(|_| "Скриншот не найден: возможно, файл удалён".to_string())?;
	if !root.starts_with(&instance_root) || path.parent() != Some(root.as_path()) {
		return Err("Скриншот находится вне сборки".into());
	}
	Ok(path)
}
fn millis(time: SystemTime) -> u64 {
	time.duration_since(UNIX_EPOCH)
		.map_or(0, |d| u64::try_from(d.as_millis()).unwrap_or(0))
}
/// Minecraft names files `2026-12-17_20.06.39.png` (plus `_1`, `_2`… within one second) in local
/// time. The name survives copying an instance, while the file creation date does not.
fn named_date(name: &str) -> Option<u64> {
	let stem = Path::new(name).file_stem()?.to_str()?;
	let (date, rest) = stem.split_at_checked(19)?;
	let counter = rest.is_empty()
		|| rest
			.strip_prefix('_')
			.is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()));
	if !counter {
		return None;
	}
	let local = chrono::NaiveDateTime::parse_from_str(date, "%Y-%m-%d_%H.%M.%S")
		.ok()?
		.and_local_timezone(chrono::Local)
		.earliest()?;
	u64::try_from(local.timestamp_millis()).ok()
}
/// Unreadable folders and entries are skipped, so one broken instance never hides the others.
fn scan(id: &str, instance_name: &str, directory: &Path, result: &mut Vec<Screenshot>) {
	let Ok(instance_root) = std::fs::canonicalize(directory) else {
		return;
	};
	let Ok(root) = std::fs::canonicalize(instance_root.join("screenshots")) else {
		return;
	};
	if !root.starts_with(&instance_root) {
		return;
	}
	let Ok(entries) = std::fs::read_dir(&root) else {
		return;
	};
	for entry in entries.flatten() {
		let Ok(name) = entry.file_name().into_string() else {
			continue;
		};
		// `DirEntry::metadata` does not follow links, so a link is never a file here.
		let Some(meta) = entry.metadata().ok().filter(|meta| meta.is_file()) else {
			continue;
		};
		// Minecraft creates the file first and fills it afterwards.
		if !filename(&name) || meta.len() == 0 {
			continue;
		}
		let modified = meta.modified().map_or(0, millis);
		result.push(Screenshot {
			instance_id: id.into(),
			instance_name: instance_name.into(),
			created: named_date(&name).unwrap_or_else(|| meta.created().map_or(modified, millis)),
			name,
			modified,
			size: meta.len(),
		});
	}
}
#[tauri::command]
pub(crate) async fn gallery_list(
	window: tauri::WebviewWindow,
	state: tauri::State<'_, AppState>,
	known: Option<String>,
) -> Result<GalleryList> {
	local(&window)?;
	let instances = state
		.engine()
		.await?
		.instances()
		.await
		.map_err(text)?
		.into_iter()
		.map(|instance| (instance.id, instance.name, instance.directory))
		.collect::<Vec<_>>();
	blocking(move || {
		let mut screenshots = Vec::new();
		for (id, name, directory) in &instances {
			scan(id, name, Path::new(directory), &mut screenshots);
		}
		screenshots.sort_by(|a, b| {
			(b.created, &b.name, &b.instance_id).cmp(&(a.created, &a.name, &a.instance_id))
		});
		let mut hasher = DefaultHasher::new();
		screenshots.hash(&mut hasher);
		let revision = format!("{:016x}", hasher.finish());
		let changed = known.as_deref() != Some(&revision);
		Ok(GalleryList {
			revision,
			screenshots: changed.then_some(screenshots),
		})
	})
	.await
}
fn limits() -> image::Limits {
	let mut limits = image::Limits::default();
	limits.max_image_width = Some(MAX_SIDE);
	limits.max_image_height = Some(MAX_SIDE);
	limits.max_alloc = Some(MAX_PIXELS * 8);
	limits
}
fn check_size(path: &Path) -> Result<()> {
	if std::fs::metadata(path).map_err(text)?.len() > MAX_FILE {
		return Err("Скриншот превышает 256 МиБ".into());
	}
	Ok(())
}
fn decode(bytes: &[u8]) -> Result<image::DynamicImage> {
	let mut reader =
		image::ImageReader::with_format(std::io::Cursor::new(bytes), image::ImageFormat::Png);
	reader.limits(limits());
	reader
		.decode()
		.map_err(|_| "Не удалось прочитать PNG".to_string())
}
/// The size of a screenshot after the Full HD limit: proportions kept, never enlarged.
/// The window calculates the same in `limitSize`.
fn limited(width: u32, height: u32) -> (u32, u32) {
	let scale = (f64::from(LIMIT_LONG) / f64::from(width.max(height)))
		.min(f64::from(LIMIT_SHORT) / f64::from(width.min(height).max(1)));
	if scale >= 1.0 {
		return (width, height);
	}
	// Both sides are at most the limit, so the conversion cannot overflow.
	#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
	let side = |value: u32| ((f64::from(value) * scale).round() as u32).max(1);
	(side(width), side(height))
}
/// Reduces a picture above Full HD. Lanczos keeps fine details without ringing on flat areas.
fn reduced(image: image::DynamicImage) -> image::DynamicImage {
	let (width, height) = limited(image.width(), image.height());
	if (width, height) == (image.width(), image.height()) {
		image
	} else {
		image.resize_exact(width, height, image::imageops::FilterType::Lanczos3)
	}
}
/// The window already sends Full HD; this holds the limit for any other sender too.
fn within_limit(png: Vec<u8>) -> Result<Vec<u8>> {
	let (width, height) = dimensions(&png)?;
	if limited(width, height) == (width, height) {
		return Ok(png);
	}
	let mut result = std::io::Cursor::new(Vec::new());
	reduced(decode(&png)?)
		.write_to(&mut result, image::ImageFormat::Png)
		.map_err(text)?;
	Ok(result.into_inner())
}
fn dimensions(bytes: &[u8]) -> Result<(u32, u32)> {
	image::ImageReader::with_format(std::io::Cursor::new(bytes), image::ImageFormat::Png)
		.into_dimensions()
		.map_err(|_| "Не удалось прочитать PNG".to_string())
}
/// The window keeps up to 200 previews in memory. JPEG without chroma subsampling takes a fraction
/// of the PNG size and looks the same at the size of a card.
fn thumbnail(image: image::DynamicImage) -> Result<Vec<u8>> {
	// Twice the minimum card width keeps previews sharp on scaled displays.
	let image = if image.width() > 480 || image.height() > 300 {
		image.thumbnail(480, 300)
	} else {
		image
	};
	let mut jpeg = Vec::new();
	image::codecs::jpeg::JpegEncoder::new_with_quality(&mut jpeg, 92)
		.encode_image(&image.to_rgb8())
		.map_err(text)?;
	Ok(jpeg)
}
#[tauri::command]
pub(crate) async fn gallery_thumbnail(
	window: tauri::WebviewWindow,
	state: tauri::State<'_, AppState>,
	instance_id: String,
	name: String,
) -> Result<String> {
	local(&window)?;
	let path = resolve(&state, &instance_id, &name).await?;
	blocking(move || {
		check_size(&path)?;
		let image = decode(&std::fs::read(&path).map_err(text)?)?;
		Ok(format!(
			"data:image/jpeg;base64,{}",
			base64::engine::general_purpose::STANDARD.encode(thumbnail(image)?)
		))
	})
	.await
}
/// The untouched file: the window decodes it itself, without base64 or a second encoding.
#[tauri::command]
pub(crate) async fn gallery_read(
	window: tauri::WebviewWindow,
	state: tauri::State<'_, AppState>,
	instance_id: String,
	name: String,
) -> Result<Response> {
	local(&window)?;
	let path = resolve(&state, &instance_id, &name).await?;
	blocking(move || {
		check_size(&path)?;
		let bytes = std::fs::read(&path).map_err(text)?;
		let (width, height) = dimensions(&bytes)?;
		if width > MAX_SIDE
			|| height > MAX_SIDE
			|| u64::from(width) * u64::from(height) > MAX_PIXELS
		{
			return Err(format!("Изображение {width}×{height} слишком большое"));
		}
		Ok(Response::new(bytes))
	})
	.await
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
		app.opener().reveal_item_in_dir(path).map_err(text)
	} else {
		app.opener()
			.open_path(path.to_string_lossy(), None::<&str>)
			.map_err(text)
	}
}

/// An edited picture: raw PNG in the body, its source in the `x-screenshot` query string.
struct Edited {
	fields: HashMap<String, String>,
	png: Vec<u8>,
}
impl Edited {
	fn parse(request: &Request<'_>) -> Result<Self> {
		let fields = request
			.headers()
			.get("x-screenshot")
			.map(|value| {
				url::form_urlencoded::parse(value.as_bytes())
					.into_owned()
					.collect()
			})
			.unwrap_or_default();
		let png = match request.body() {
			InvokeBody::Raw(bytes) => bytes.clone(),
			// WebKitGTK without custom-protocol bodies delivers the bytes as a JSON array.
			InvokeBody::Json(value) => serde_json::from_value(value.clone())
				.map_err(|_| "Изображение не передано".to_string())?,
		};
		if !png.starts_with(PNG_SIGNATURE) || png.len() as u64 > MAX_FILE {
			return Err("Некорректное изображение".into());
		}
		Ok(Self { fields, png })
	}
	fn field(&self, key: &str) -> &str {
		self.fields.get(key).map_or("", String::as_str)
	}
}
fn edited_name(name: &str, attempt: u32) -> String {
	let stem = Path::new(name)
		.file_stem()
		.map_or_else(|| "screenshot".into(), |stem| stem.to_string_lossy());
	if attempt < 2 {
		format!("{stem}-edited.png")
	} else {
		format!("{stem}-edited-{attempt}.png")
	}
}
/// Writes next to the original under the first free name; existing files are never touched.
fn write_copy(original: &Path, png: &[u8]) -> Result<String> {
	let folder = original.parent().ok_or("Папка скриншота не найдена")?;
	let source = original.file_name().unwrap_or_default().to_string_lossy();
	for attempt in 1..1000 {
		let name = edited_name(&source, attempt);
		let path = folder.join(&name);
		let mut file = match std::fs::File::create_new(&path) {
			Ok(file) => file,
			Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
			Err(error) => return Err(format!("Не удалось создать файл: {error}")),
		};
		if let Err(error) = file.write_all(png).and_then(|()| file.sync_all()) {
			drop(file);
			let _ = std::fs::remove_file(&path);
			return Err(format!("Не удалось сохранить файл: {error}"));
		}
		return Ok(name);
	}
	Err("Не удалось подобрать свободное имя файла".into())
}
/// The destination holds either its old content or the complete new one, also after a crash.
fn write_atomic(destination: &Path, png: &[u8]) -> Result<()> {
	let folder = destination.parent().ok_or("Папка не найдена")?;
	let temporary = folder.join(format!(".urod-{}.tmp", uuid::Uuid::new_v4()));
	let write = || -> std::io::Result<()> {
		let mut file = std::fs::File::create_new(&temporary)?;
		file.write_all(png)?;
		#[cfg(windows)]
		if let Ok(created) = std::fs::metadata(destination).and_then(|meta| meta.created()) {
			use std::os::windows::fs::FileTimesExt;
			let _ = file.set_times(std::fs::FileTimes::new().set_created(created));
		}
		file.sync_all()?;
		drop(file);
		std::fs::rename(&temporary, destination)
	};
	write().map_err(|error| {
		let _ = std::fs::remove_file(&temporary);
		format!("Не удалось сохранить файл: {error}")
	})
}
fn replace(original: &Path, png: Vec<u8>) -> Result<()> {
	// The original is gone afterwards, so the new picture must be whole and of its size,
	// reduced to Full HD when the original is larger.
	let png = within_limit(png)?;
	let edited = decode(&png)?;
	let source = std::fs::read(original).map_err(text)?;
	let (width, height) = dimensions(&source)?;
	if limited(width, height) != (edited.width(), edited.height()) {
		return Err("Размер изображения изменился, оригинал не заменён".into());
	}
	write_atomic(original, &png)
}
#[tauri::command]
pub(crate) async fn gallery_save(
	window: tauri::WebviewWindow,
	state: tauri::State<'_, AppState>,
	request: Request<'_>,
) -> Result<String> {
	local(&window)?;
	let edited = Edited::parse(&request)?;
	let name = edited.field("name").to_string();
	let path = resolve(&state, edited.field("instance"), &name).await?;
	match edited.field("mode") {
		"copy" => blocking(move || write_copy(&path, &within_limit(edited.png)?)).await,
		"replace" => {
			blocking(move || replace(&path, edited.png)).await?;
			Ok(name)
		}
		_ => Err("Неизвестный способ сохранения".into()),
	}
}
#[tauri::command]
pub(crate) async fn gallery_export(
	window: tauri::WebviewWindow,
	app: tauri::AppHandle,
	request: Request<'_>,
) -> Result<Option<String>> {
	local(&window)?;
	let edited = Edited::parse(&request)?;
	if !filename(edited.field("name")) {
		return Err("Некорректное имя скриншота".into());
	}
	blocking(move || {
		let destination = app
			.dialog()
			.file()
			.set_parent(&window)
			.set_title("Экспорт скриншота")
			.set_file_name(edited_name(edited.field("name"), 1))
			.add_filter("PNG", &["png"])
			.blocking_save_file();
		let Some(mut path) = destination.and_then(|path| path.into_path().ok()) else {
			return Ok(None);
		};
		if !path
			.extension()
			.is_some_and(|e| e.eq_ignore_ascii_case("png"))
		{
			// The dialog confirmed overwriting only the name it returned.
			path.as_mut_os_string().push(".png");
			if path.exists() {
				return Err("Файл с таким именем уже существует".into());
			}
		}
		write_atomic(&path, &within_limit(edited.png)?)?;
		Ok(Some(path.display().to_string()))
	})
	.await
}
#[tauri::command]
pub(crate) async fn gallery_copy(
	window: tauri::WebviewWindow,
	app: tauri::AppHandle,
	request: Request<'_>,
) -> Result<()> {
	local(&window)?;
	let edited = Edited::parse(&request)?;
	blocking(move || {
		let image = reduced(decode(&edited.png)?).into_rgba8();
		let (width, height) = image.dimensions();
		app.clipboard()
			.write_image(&tauri::image::Image::new_owned(
				image.into_raw(),
				width,
				height,
			))
			.map_err(|error| format!("Не удалось скопировать изображение: {error}"))
	})
	.await
}
#[cfg(test)]
mod tests {
	use super::*;

	fn png(width: u32, height: u32, shade: u8) -> Vec<u8> {
		let mut bytes = std::io::Cursor::new(Vec::new());
		image::RgbImage::from_pixel(width, height, image::Rgb([shade; 3]))
			.write_to(&mut bytes, image::ImageFormat::Png)
			.unwrap();
		bytes.into_inner()
	}
	struct Folder(PathBuf);
	impl Folder {
		fn new() -> Self {
			let path = std::env::temp_dir().join(format!("urod-gallery-{}", uuid::Uuid::new_v4()));
			std::fs::create_dir_all(path.join("screenshots")).unwrap();
			Self(path)
		}
		fn shot(&self, name: &str) -> PathBuf {
			self.0.join("screenshots").join(name)
		}
		fn files(&self) -> usize {
			std::fs::read_dir(self.0.join("screenshots"))
				.unwrap()
				.count()
		}
	}
	impl Drop for Folder {
		fn drop(&mut self) {
			let _ = std::fs::remove_dir_all(&self.0);
		}
	}

	#[test]
	fn previews_are_small_and_visually_unchanged() {
		let source = image::RgbImage::from_fn(1920, 1080, |x, y| {
			// Uneven like a rendered frame: a regular pattern would flatter PNG.
			let grain = (x.wrapping_mul(2_654_435_761) ^ y.wrapping_mul(2_246_822_519)) >> 16;
			let grain = (grain.wrapping_mul(3_266_489_917) >> 26) as u8;
			image::Rgb([
				(x / 11) as u8 + grain,
				(y / 7) as u8 + grain,
				(x / 24 + y / 24) as u8 + grain,
			])
		});
		let expected = image::DynamicImage::ImageRgb8(source.clone())
			.thumbnail(480, 300)
			.to_rgb8();
		let jpeg = thumbnail(image::DynamicImage::ImageRgb8(source)).expect("preview");
		let actual = image::load_from_memory(&jpeg).expect("JPEG").to_rgb8();
		assert_eq!(actual.dimensions(), (480, 270));
		let error = expected
			.iter()
			.zip(actual.iter())
			.map(|(a, b)| f64::from(a.abs_diff(*b)).powi(2))
			.sum::<f64>()
			/ expected.len() as f64;
		let psnr = 10.0 * (255.0_f64.powi(2) / error).log10();
		assert!(psnr > 34.0, "PSNR {psnr:.1} dB");
		let mut png = std::io::Cursor::new(Vec::new());
		expected
			.write_to(&mut png, image::ImageFormat::Png)
			.expect("PNG");
		assert!(jpeg.len() * 2 < png.get_ref().len());
	}
	#[test]
	fn filename_rejects_traversal() {
		for s in [
			"../x.png", "a/b.png", "a\\b.png", ".x.png", "C:x.png", "x.svg",
		] {
			assert!(!filename(s));
		}
		assert!(filename("2026-11-29_12.00.00.png"));
	}
	#[test]
	fn minecraft_names_carry_the_date() {
		let first = named_date("2026-12-12_15.09.23.png").unwrap();
		let expected = chrono::NaiveDate::from_ymd_opt(2026, 12, 12)
			.unwrap()
			.and_hms_opt(15, 9, 23)
			.unwrap()
			.and_local_timezone(chrono::Local)
			.unwrap();
		assert_eq!(first, expected.timestamp_millis() as u64);
		assert_eq!(named_date("2026-12-12_15.09.23_2.png"), Some(first));
		for name in [
			"2026-12-12_15.09.23-edited.png",
			"2026-13-40_15.09.23.png",
			"снимок экрана из игры.png",
			"a.png",
		] {
			assert_eq!(named_date(name), None, "{name}");
		}
	}
	#[test]
	fn scan_lists_only_finished_png_files() {
		let folder = Folder::new();
		std::fs::write(folder.shot("2026-12-12_15.09.23.png"), png(2, 2, 1)).unwrap();
		std::fs::write(folder.shot("empty.png"), b"").unwrap();
		std::fs::write(folder.shot("notes.txt"), b"x").unwrap();
		std::fs::write(folder.shot(".urod-1.tmp"), b"x").unwrap();
		std::fs::create_dir(folder.shot("folder.png")).unwrap();
		let mut shots = Vec::new();
		scan("id", "Сборка", &folder.0, &mut shots);
		scan("gone", "Удалена", &folder.0.join("missing"), &mut shots);
		assert_eq!(shots.len(), 1);
		assert_eq!(shots[0].name, "2026-12-12_15.09.23.png");
		assert_eq!(shots[0].instance_name, "Сборка");
	}
	#[test]
	fn copies_never_touch_existing_files() {
		let folder = Folder::new();
		let original = folder.shot("shot.png");
		std::fs::write(&original, png(2, 2, 1)).unwrap();
		assert_eq!(
			write_copy(&original, &png(2, 2, 2)).unwrap(),
			"shot-edited.png"
		);
		assert_eq!(
			write_copy(&original, &png(2, 2, 3)).unwrap(),
			"shot-edited-2.png"
		);
		assert_eq!(std::fs::read(&original).unwrap(), png(2, 2, 1));
		assert_eq!(
			std::fs::read(folder.shot("shot-edited.png")).unwrap(),
			png(2, 2, 2)
		);
	}
	#[test]
	fn replacing_is_complete_or_not_done() {
		let folder = Folder::new();
		let original = folder.shot("shot.png");
		std::fs::write(&original, png(2, 2, 1)).unwrap();
		let mut broken = png(2, 2, 2);
		broken.truncate(broken.len() / 2);
		assert!(replace(&original, broken).is_err());
		assert!(replace(&original, png(3, 2, 2)).is_err());
		assert_eq!(std::fs::read(&original).unwrap(), png(2, 2, 1));
		replace(&original, png(2, 2, 2)).unwrap();
		assert_eq!(std::fs::read(&original).unwrap(), png(2, 2, 2));
		assert_eq!(folder.files(), 1);
	}
	#[test]
	fn pictures_are_reduced_to_full_hd_only() {
		assert_eq!(limited(1920, 1080), (1920, 1080));
		assert_eq!(limited(854, 480), (854, 480));
		assert_eq!(limited(3840, 2160), (1920, 1080));
		assert_eq!(limited(7680, 4320), (1920, 1080));
		assert_eq!(limited(2560, 1440), (1920, 1080));
		// Wider or taller pictures keep their proportions inside the limit.
		assert_eq!(limited(3440, 1440), (1920, 804));
		assert_eq!(limited(1600, 1200), (1440, 1080));
		assert_eq!(limited(1080, 1920), (1080, 1920));
		assert_eq!(limited(2160, 3840), (1080, 1920));
		assert_eq!(limited(1, 5000), (1, 1920));
		let small = png(300, 200, 7);
		assert_eq!(within_limit(small.clone()).unwrap(), small);
		let large = within_limit(png(2400, 1350, 7)).unwrap();
		assert_eq!(dimensions(&large).unwrap(), (1920, 1080));
		assert_eq!(
			decode(&large).unwrap().to_rgb8().get_pixel(960, 540).0,
			[7; 3]
		);
	}
	#[test]
	fn a_large_original_is_replaced_by_its_full_hd_version() {
		let folder = Folder::new();
		let original = folder.shot("large.png");
		std::fs::write(&original, png(2400, 1350, 1)).unwrap();
		assert!(replace(&original, png(1280, 720, 2)).is_err());
		// The full size picture is reduced on the way.
		replace(&original, png(2400, 1350, 2)).unwrap();
		assert_eq!(
			dimensions(&std::fs::read(&original).unwrap()).unwrap(),
			(1920, 1080)
		);
		replace(&original, png(1920, 1080, 3)).unwrap();
		assert_eq!(folder.files(), 1);
	}
}
