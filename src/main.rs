#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use eframe::egui;

fn main() -> eframe::Result {
    magic_pizza_cats::platform::on_startup();

    let mut viewport = egui::ViewportBuilder::default()
        .with_title("Magic Pizza Cats")
        .with_inner_size([1280.0, 800.0])
        .with_min_inner_size([360.0, 520.0]);
    if let Some(icon) = magic_pizza_cats::art::load_app_icon() {
        viewport = viewport.with_icon(std::sync::Arc::new(icon));
    }

    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    eframe::run_native(
        "Magic Pizza Cats",
        options,
        Box::new(|cc| Ok(Box::new(magic_pizza_cats::MpcApp::new(cc)))),
    )
}
