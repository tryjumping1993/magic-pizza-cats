pub mod art;
pub mod audio;
pub mod engine;
pub mod net;
pub mod platform;
pub mod ui;
pub mod updater;

pub use ui::MpcApp;

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
pub fn android_main(app: android_activity::AndroidApp) {
    android_logger::init_once(
        android_logger::Config::default().with_max_level(log::LevelFilter::Info),
    );
    platform::android::init_android(app.clone());
    platform::on_startup();

    let mut options = eframe::NativeOptions::default();
    options.android_app = Some(app);
    let _ = eframe::run_native(
        "Magic Pizza Cats",
        options,
        Box::new(|cc| Ok(Box::new(MpcApp::new(cc)))),
    );
}
