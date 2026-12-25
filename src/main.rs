#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod audio;
mod icon;
mod model;
mod storage;
mod ui;
mod updater;

use app::TypewriterApp;
use eframe::egui;

fn main() -> eframe::Result<()> {
    updater::cleanup_old_binary();

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Nevermore — Adler Typewriter & Notes")
            .with_icon(icon::build_window_icon())
            .with_inner_size([1240.0, 860.0])
            .with_min_inner_size([940.0, 680.0]),
        ..Default::default()
    };

    eframe::run_native(
        "Nevermore Typewriter",
        options,
        Box::new(|cc| Ok(Box::new(TypewriterApp::new(cc)))),
    )
}
