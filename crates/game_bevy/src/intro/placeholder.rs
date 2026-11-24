//! Code-drawn stand-ins for the story artwork (until the real PNGs land).

use crate::menu::font_data::{SANS_SMALL, SERIF};
use crate::menu::pixel_font::Bitmap;

/// Placeholder size (half of the ≈1672×941 artwork, same aspect).
pub const PLACEHOLDER_W: u32 = 836;
pub const PLACEHOLDER_H: u32 = 470;

/// Two-tone gradient with the shot number, title and a PLACEHOLDER tag.
pub fn placeholder_bitmap(index: usize, title: &str) -> Bitmap {
    let (w, h) = (PLACEHOLDER_W, PLACEHOLDER_H);
    // Warm autumn tones drifting cooler towards the later, darker shots.
    let k = index as f32 / 8.0;
    let top = [0.55 - 0.30 * k, 0.32 - 0.12 * k, 0.20 + 0.15 * k];
    let bottom = [0.20 - 0.10 * k, 0.10, 0.12 + 0.10 * k];
    let mut rgba = Vec::with_capacity((w * h * 4) as usize);
    for y in 0..h {
        for x in 0..w {
            let t = (y as f32 / h as f32) * 0.8 + (x as f32 / w as f32) * 0.2;
            for c in 0..3 {
                rgba.push(((top[c] + (bottom[c] - top[c]) * t) * 255.0) as u8);
            }
            rgba.push(255);
        }
    }
    let mut out = Bitmap {
        width: w,
        height: h,
        rgba,
    };
    let lines = [
        (format!("SAHNE {}", index + 1), &SERIF, 4, h / 2 - 70),
        (title.to_string(), &SERIF, 3, h / 2 - 2),
        ("PLACEHOLDER".to_string(), &SANS_SMALL, 2, h / 2 + 60),
    ];
    for (text, font, scale, top) in lines {
        let glyphs = font.render(&text);
        let left = w.saturating_sub(glyphs.width * scale) / 2;
        blit_scaled(&mut out, &glyphs, left, top, scale);
    }
    out
}

/// Nearest-neighbour `scale`× copy of `src` onto `dst` (alpha-blended).
fn blit_scaled(dst: &mut Bitmap, src: &Bitmap, left: u32, top: u32, scale: u32) {
    for y in 0..src.height * scale {
        for x in 0..src.width * scale {
            let (dx, dy) = (left + x, top + y);
            if dx >= dst.width || dy >= dst.height {
                continue;
            }
            let p = src.pixel(x / scale, y / scale);
            let a = p[3] as u32;
            if a == 0 {
                continue;
            }
            let i = ((dy * dst.width + dx) * 4) as usize;
            for c in 0..3 {
                let d = dst.rgba[i + c] as u32;
                dst.rgba[i + c] = ((p[c] as u32 * a + d * (255 - a)) / 255) as u8;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn placeholder_is_sized_and_not_flat() {
        let b = placeholder_bitmap(2, "Sıradan bir gün");
        assert_eq!((b.width, b.height), (PLACEHOLDER_W, PLACEHOLDER_H));
        assert_ne!(b.pixel(0, 0), b.pixel(835, 469));
        // Text is drawn in the middle band.
        let bright = (PLACEHOLDER_H / 2 - 80..PLACEHOLDER_H / 2 + 80)
            .flat_map(|y| (0..PLACEHOLDER_W).map(move |x| (x, y)))
            .filter(|&(x, y)| b.pixel(x, y)[0] > 240)
            .count();
        assert!(bright > 200, "bright {bright}");
        assert_ne!(placeholder_bitmap(0, "A").pixel(0, 0), b.pixel(0, 0));
    }
}
