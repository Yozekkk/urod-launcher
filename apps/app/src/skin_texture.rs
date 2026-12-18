//! Minecraft skin texture normalization.
//!
//! `normalize_skin_pixels`, `convert_legacy_skin`, `apply_notch_transparency_hack`, `set_alpha` and
//! their tests are ported from Modrinth App:
//! packages/modrinth-skin-rendering/src/texture.rs,
//! commit 85152a911e0b7850f758339d1ccd7560364c82a4.
//! Copyright Rinth, Inc. and contributors. Licensed under GPL-3.0-only.
use image::RgbaImage;

type Rgba = [u8; 4];

const SKIN_SIZE: u32 = 64;
const LEGACY_SKIN_HEIGHT: u32 = 32;

/// The 64x64 texture the vanilla client draws. `raw` must already be 64x64 or 64x32.
pub(crate) fn normalized(raw: &RgbaImage) -> RgbaImage {
	let mut texture = RgbaImage::new(SKIN_SIZE, SKIN_SIZE);
	texture.as_flat_samples_mut().samples[..raw.len()].copy_from_slice(raw);
	normalize_skin_pixels(
		texture.as_chunks_mut::<4>().0,
		raw.height() == LEGACY_SKIN_HEIGHT,
	);
	texture
}

/// Normalized pixels in a form that survives PNG re-encoding by Minecraft Services:
/// the color of fully transparent pixels is not significant.
pub(crate) fn comparable(raw: &RgbaImage) -> RgbaImage {
	let mut texture = normalized(raw);
	for pixel in texture.as_chunks_mut::<4>().0 {
		if pixel[3] == 0 {
			*pixel = [0; 4];
		}
	}
	texture
}

/// Converts legacy skins and makes the base layer opaque, as
/// `SkinTextureDownloader#processLegacySkin` does in Minecraft 25w16a.
///
/// `pixels` is a 64x64 buffer. A legacy skin goes in the top half and the bottom half is
/// overwritten.
fn normalize_skin_pixels(pixels: &mut [Rgba], legacy: bool) {
	assert_eq!(pixels.len(), (SKIN_SIZE * SKIN_SIZE) as usize);

	if legacy {
		set_alpha(pixels, 0, 32, 64, 64, 0);
		convert_legacy_skin(pixels);
		apply_notch_transparency_hack(pixels);
	}
	for (x1, y1, x2, y2) in [(0, 0, 32, 16), (0, 16, 64, 32), (16, 48, 48, 64)] {
		set_alpha(pixels, x1, y1, x2, y2, 255);
	}
}

fn convert_legacy_skin(pixels: &mut [Rgba]) {
	const FACE_COPIES: [(usize, usize, isize, isize, usize, usize); 12] = [
		(4, 16, 16, 32, 4, 4),
		(8, 16, 16, 32, 4, 4),
		(0, 20, 24, 32, 4, 12),
		(4, 20, 16, 32, 4, 12),
		(8, 20, 8, 32, 4, 12),
		(12, 20, 16, 32, 4, 12),
		(44, 16, -8, 32, 4, 4),
		(48, 16, -8, 32, 4, 4),
		(40, 20, 0, 32, 4, 12),
		(44, 20, -8, 32, 4, 12),
		(48, 20, -16, 32, 4, 12),
		(52, 20, -8, 32, 4, 12),
	];

	for (x, y, off_x, off_y, width, height) in FACE_COPIES {
		for row in 0..height {
			for col in 0..width {
				let dst_x = (x as isize + off_x) as usize + (width - 1 - col);
				let dst_y = (y as isize + off_y) as usize + row;
				pixels[dst_x + dst_y * SKIN_SIZE as usize] =
					pixels[x + col + (y + row) * SKIN_SIZE as usize];
			}
		}
	}
}

fn apply_notch_transparency_hack(pixels: &mut [Rgba]) {
	let (x1, y1, x2, y2) = (32, 0, 64, 32);
	let has_transparency = (y1..y2)
		.flat_map(|y| (x1..x2).map(move |x| (x, y)))
		.any(|(x, y)| pixels[x + y * SKIN_SIZE as usize][3] < 128);
	if !has_transparency {
		set_alpha(pixels, x1, y1, x2, y2, 0);
	}
}

fn set_alpha(pixels: &mut [Rgba], x1: usize, y1: usize, x2: usize, y2: usize, alpha: u8) {
	for y in y1..y2 {
		for x in x1..x2 {
			pixels[x + y * SKIN_SIZE as usize][3] = alpha;
		}
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	fn filled(width: u32, height: u32, pixel: Rgba) -> RgbaImage {
		RgbaImage::from_pixel(width, height, image::Rgba(pixel))
	}

	#[test]
	fn normalizing_makes_the_base_layer_opaque_and_keeps_overlays() {
		let normalized = normalized(&filled(64, 64, [10, 20, 30, 40]));
		assert_eq!(normalized.get_pixel(8, 8).0, [10, 20, 30, 255]);
		assert_eq!(normalized.get_pixel(20, 50).0, [10, 20, 30, 255]);
		assert_eq!(normalized.get_pixel(40, 8).0, [10, 20, 30, 40]);
		assert_eq!(normalized.get_pixel(0, 40).0, [10, 20, 30, 40]);
	}

	#[test]
	fn legacy_skins_gain_mirrored_left_limbs_and_lose_an_opaque_hat() {
		let mut raw = filled(64, 32, [0, 0, 0, 255]);
		raw.put_pixel(4, 20, image::Rgba([200, 0, 0, 255]));

		let normalized = normalized(&raw);
		assert_eq!(normalized.dimensions(), (64, 64));
		assert_eq!(normalized.get_pixel(23, 52).0, [200, 0, 0, 255]);
		assert_eq!(normalized.get_pixel(40, 8).0[3], 0);
		assert_eq!(normalized.get_pixel(0, 40).0[3], 0);
	}

	#[test]
	fn a_legacy_hat_with_transparency_is_kept() {
		let mut raw = filled(64, 32, [5, 5, 5, 255]);
		raw.put_pixel(33, 1, image::Rgba([0, 0, 0, 0]));
		assert_eq!(normalized(&raw).get_pixel(40, 8).0, [5, 5, 5, 255]);
	}

	#[test]
	fn comparison_ignores_the_color_of_transparent_pixels() {
		let mut first = filled(64, 64, [9, 9, 9, 255]);
		let mut second = first.clone();
		first.put_pixel(40, 8, image::Rgba([1, 2, 3, 0]));
		second.put_pixel(40, 8, image::Rgba([7, 8, 9, 0]));
		assert_eq!(comparable(&first), comparable(&second));
		second.put_pixel(40, 8, image::Rgba([7, 8, 9, 255]));
		assert_ne!(comparable(&first), comparable(&second));
	}
}
