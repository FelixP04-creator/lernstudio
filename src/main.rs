mod icon;
mod model;
mod platform;
mod scheduler;
mod search;
mod stats;
mod theme;
mod ui;

#[cfg(test)]
mod tests;

use eframe::egui;
use std::path::PathBuf;

fn main() -> eframe::Result {
    let mut args = std::env::args().skip(1);
    let mut screenshot: Option<PathBuf> = None;
    while let Some(arg) = args.next() {
        if arg == "--screenshot" {
            screenshot = args.next().map(PathBuf::from);
        }
    }

    let mut viewport = egui::ViewportBuilder::default()
        .with_title("Lernstudio")
        .with_icon(icon::egui_icon(256))
        .with_app_id("Lernstudio")
        .with_inner_size([1240.0, 840.0])
        .with_min_inner_size([380.0, 560.0]);
    if screenshot.is_some() {
        viewport = viewport.with_active(false);
        #[cfg(any(target_os = "windows", target_os = "macos"))]
        {
            viewport = viewport.with_window_level(egui::WindowLevel::AlwaysOnBottom);
        }
    }

    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    eframe::run_native(
        "Lernstudio",
        options,
        Box::new(move |cc| Ok(Box::new(ui::App::new(cc, screenshot)))),
    )
}

