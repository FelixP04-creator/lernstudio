//! The Lernstudio icon, drawn in code.
//!
//! Drawing it instead of shipping a bitmap keeps one definition for the window
//! icon, the Windows executable and the macOS `.icns`, and lets the macOS build
//! render it at any size Apple asks for.

use eframe::egui;

/// How the rounded tile sits on its canvas.
#[derive(Clone, Copy, Debug)]
pub struct Style {
    /// Share of the canvas the tile fills.
    pub fill: f32,
    /// Corner radius as a share of the tile's side.
    pub radius: f32,
}

/// Window and taskbar icon: the tile fills the whole canvas.
pub const APP: Style = Style {
    fill: 1.0,
    radius: 14.0 / 64.0,
};

/// macOS app icon: Apple's grid leaves a margin around the tile
/// (824 px of 1024 px, corner radius 185 px). Rendered by
/// `examples/gen_apple_icons.rs`, not by the app itself.
#[allow(dead_code)]
pub const MACOS: Style = Style {
    fill: 824.0 / 1024.0,
    radius: 185.0 / 824.0,
};

const TOP: [f32; 3] = [83.0, 102.0, 244.0];
const BOTTOM: [f32; 3] = [122.0, 88.0, 248.0];
const PAPER: [f32; 3] = [255.0, 255.0, 255.0];

/// Signed distance to a rounded box centred on the origin.
fn sd_round_box(px: f32, py: f32, half_w: f32, half_h: f32, radius: f32) -> f32 {
    let qx = px.abs() - (half_w - radius);
    let qy = py.abs() - (half_h - radius);
    let outside = (qx.max(0.0).powi(2) + qy.max(0.0).powi(2)).sqrt();
    outside + qx.max(qy).min(0.0) - radius
}

/// Pixel coverage from a distance in pixels, antialiased over one pixel.
fn coverage(distance: f32) -> f32 {
    (0.5 - distance).clamp(0.0, 1.0)
}

fn mix(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

fn blend(base: [f32; 3], top: [f32; 3], alpha: f32) -> [f32; 3] {
    [
        mix(base[0], top[0], alpha),
        mix(base[1], top[1], alpha),
        mix(base[2], top[2], alpha),
    ]
}

/// The icon as straight (not premultiplied) RGBA, `size` x `size` pixels.
pub fn rgba(size: u32, style: Style) -> Vec<u8> {
    let n = size as f32;
    let side = (n * style.fill).clamp(1.0, n);
    let scale = side / 64.0;
    let half = side * 0.5;
    let radius = (style.radius * side).clamp(0.0, half);

    let mut out = vec![0u8; (size as usize) * (size as usize) * 4];
    for y in 0..size {
        for x in 0..size {
            let px = x as f32 + 0.5 - n * 0.5;
            let py = y as f32 + 0.5 - n * 0.5;
            let tile = coverage(sd_round_box(px, py, half, half, radius));
            if tile <= 0.0 {
                continue;
            }

            let t = (y as f32 + 0.5) / n;
            let mut col = [
                mix(TOP[0], BOTTOM[0], t),
                mix(TOP[1], BOTTOM[1], t),
                mix(TOP[2], BOTTOM[2], t),
            ];

            // The mark is designed on a 64 x 64 grid, shifted to the canvas
            // centre and scaled to whatever the caller asked for.
            let dx = px / scale + 32.0;
            let dy = py / scale + 32.0;
            let card = |cx: f32, cy: f32, w: f32, h: f32| {
                coverage(sd_round_box(dx - cx, dy - cy, w * 0.5, h * 0.5, 3.2) * scale)
            };

            // Two stacked, rounded white cards.
            let paper = card(30.0, 34.0, 30.0, 22.0).max(card(36.0, 44.0, 30.0, 22.0));
            col = blend(col, PAPER, paper);
            // A coloured text line across each card.
            let line = card(30.0, 34.0, 22.0, 3.0).max(card(36.0, 44.0, 22.0, 3.0)) * paper;
            col = blend(col, TOP, line);

            let i = ((y as usize) * (size as usize) + x as usize) * 4;
            out[i] = col[0].round().clamp(0.0, 255.0) as u8;
            out[i + 1] = col[1].round().clamp(0.0, 255.0) as u8;
            out[i + 2] = col[2].round().clamp(0.0, 255.0) as u8;
            out[i + 3] = (tile * 255.0).round() as u8;
        }
    }
    out
}

/// The icon in the form `eframe` wants for the window chrome.
pub fn egui_icon(size: u32) -> egui::IconData {
    egui::IconData {
        rgba: rgba(size, APP),
        width: size,
        height: size,
    }
}

/// A PNG of the icon, for the macOS bundle and any store listing.
/// Used by `examples/gen_apple_icons.rs`.
#[allow(dead_code)]
pub fn png(size: u32, style: Style) -> Result<Vec<u8>, String> {
    use image::ImageEncoder;
    let pixels = rgba(size, style);
    let mut out = Vec::new();
    image::codecs::png::PngEncoder::new(&mut out)
        .write_image(
            &pixels,
            size,
            size,
            image::ExtendedColorType::Rgba8,
        )
        .map_err(|e| e.to_string())?;
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pixel(rgba: &[u8], size: u32, x: u32, y: u32) -> [u8; 4] {
        let i = ((y * size + x) * 4) as usize;
        [rgba[i], rgba[i + 1], rgba[i + 2], rgba[i + 3]]
    }

    #[test]
    fn corners_are_transparent_and_edges_opaque() {
        let size = 128;
        let px = rgba(size, APP);
        assert_eq!(pixel(&px, size, 0, 0)[3], 0, "top-left corner is round");
        assert_eq!(pixel(&px, size, size - 1, 0)[3], 0, "top-right corner is round");
        assert_eq!(pixel(&px, size, size / 2, 0)[3], 255, "top edge is filled");
        assert_eq!(pixel(&px, size, 0, size / 2)[3], 255, "left edge is filled");
    }

    #[test]
    fn macos_style_keeps_apples_margin() {
        let size = 1024;
        let px = rgba(size, MACOS);
        // Apple's grid: an 824 px tile on a 1024 px canvas, so ~100 px of air.
        assert_eq!(pixel(&px, size, 40, 512)[3], 0);
        assert_eq!(pixel(&px, size, 512, 40)[3], 0);
        let centre = pixel(&px, size, 512, 512);
        assert_eq!(centre[3], 255);
        assert!(
            centre[0] > 250 && centre[1] > 250 && centre[2] > 250,
            "centre sits on a white card, got {centre:?}"
        );
    }

    #[test]
    fn the_gradient_runs_from_indigo_to_violet() {
        let size = 256;
        let px = rgba(size, APP);
        let top = pixel(&px, size, size / 2, 40);
        let bottom = pixel(&px, size, size / 2, size - 40);
        assert!(top[2] > 200, "top is blue: {top:?}");
        assert!(top[0] < top[2], "top is indigo: {top:?}");
        assert!(bottom[0] > top[0], "bottom has more red: {top:?} -> {bottom:?}");
    }

    #[test]
    fn every_apple_size_renders() {
        for size in [16u32, 32, 64, 128, 256, 512, 1024] {
            let px = rgba(size, MACOS);
            assert_eq!(px.len(), (size * size * 4) as usize);
            assert!(px.chunks(4).any(|p| p[3] > 0), "size {size} is empty");
        }
    }

    #[test]
    fn png_encoding_works() {
        let bytes = png(64, APP).expect("encode icon");
        assert_eq!(&bytes[0..8], &[0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a]);
    }
}
