//! WebKitGTK 2.54 must not receive GDK's -1 (unset) font DPI sentinel.
use gtk::prelude::*;
fn fallback_dpi(current: f64, configured: i32, scale: f64) -> Option<f64> {
	if current.is_finite() && current > 0.0 {
		return None;
	}
	let base = if configured > 0 {
		f64::from(configured) / 1024.0
	} else {
		96.0
	};
	Some(
		base * if scale.is_finite() && scale > 0.0 {
			scale
		} else {
			1.0
		},
	)
}
pub(crate) fn initialize() -> Result<(), gtk::glib::BoolError> {
	gtk::init()?;
	if let Some(screen) = gtk::gdk::Screen::default() {
		let configured = gtk::Settings::default().map_or(-1, |s| s.property::<i32>("gtk-xft-dpi"));
		let scale = std::env::var("GDK_DPI_SCALE")
			.ok()
			.and_then(|s| s.parse().ok())
			.unwrap_or(1.0);
		if let Some(dpi) = fallback_dpi(screen.resolution(), configured, scale) {
			screen.set_resolution(dpi);
		}
	}
	Ok(())
}
#[cfg(test)]
mod tests {
	use super::*;
	#[test]
	fn preserves_valid_dpi_and_handles_unset() {
		assert_eq!(fallback_dpi(144.0, 98304, 1.0), None);
		assert_eq!(fallback_dpi(-1.0, 98304, 1.0), Some(96.0));
		assert_eq!(fallback_dpi(-1.0, -1, 0.5), Some(48.0));
		assert_eq!(fallback_dpi(f64::NAN, -1, f64::NAN), Some(96.0));
	}
}
