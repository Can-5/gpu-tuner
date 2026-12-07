//! Masaüstü GUI (egui/eframe).

pub mod app;
pub mod pages;

use crate::hardware::HardwareController;
use crate::i18n::I18n;

/// GUI'yi başlatır.
pub fn run_gui() -> Result<(), Box<dyn std::error::Error>> {
    let config = crate::config::load_config();
    let i18n = I18n::new(config.language.as_str());
    let hardware = HardwareController::new().unwrap_or_default();

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1000.0, 700.0])
            .with_title("GPU Tuner – Fedora"),
        ..Default::default()
    };

    eframe::run_native(
        "GPU Tuner",
        options,
        Box::new(|cc| {
            Ok(Box::new(app::GpuTunerApp::new(cc, hardware, i18n, config)))
        }),
    )
    .map_err(|e| format!("eframe hatası: {}", e).into())
}
