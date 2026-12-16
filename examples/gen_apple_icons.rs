//! Renders the macOS icon assets into `apple/icon/`.
//!
//! Run from `app/`:
//!     cargo run --release --example gen_apple_icons
//!
//! Writes the PNG sizes Apple expects plus a ready-to-use `Lernstudio.icns`,
//! so the bundle script does not need `sips`/`iconutil`.

#[path = "../src/icon.rs"]
mod icon;

use std::path::PathBuf;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let out = PathBuf::from("apple/icon");
    std::fs::create_dir_all(&out)?;

    // ICNS chunk type and the pixel size it stands for:
    // ic11 = 16pt@2x, ic12 = 32pt@2x, ic07 = 128px, ic13 = 128pt@2x,
    // ic08 = 256px, ic14 = 256pt@2x, ic09 = 512px, ic10 = 512pt@2x.
    let slices: [(&str, u32); 8] = [
        ("ic11", 32),
        ("ic12", 64),
        ("ic07", 128),
        ("ic13", 256),
        ("ic08", 256),
        ("ic14", 512),
        ("ic09", 512),
        ("ic10", 1024),
    ];

    let mut icns = Vec::new();
    for (kind, size) in slices {
        let png = icon::png(size, icon::MACOS)?;
        std::fs::write(out.join(format!("icon_{size}.png")), &png)?;
        icns.extend_from_slice(kind.as_bytes());
        icns.extend_from_slice(&(png.len() as u32 + 8).to_be_bytes());
        icns.extend_from_slice(&png);
        println!("icon_{size}.png ({kind}, {} KiB)", png.len() / 1024);
    }

    let mut file = Vec::with_capacity(icns.len() + 8);
    file.extend_from_slice(b"icns");
    file.extend_from_slice(&(icns.len() as u32 + 8).to_be_bytes());
    file.extend_from_slice(&icns);
    let icns_path = out.join("Lernstudio.icns");
    std::fs::write(&icns_path, &file)?;
    println!("{} ({} KiB)", icns_path.display(), file.len() / 1024);
    Ok(())
}
