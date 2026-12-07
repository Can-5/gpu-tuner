//! GPU Tuner – Fedora Sürümü
//! Kütüphane kök modülü.

pub mod config;
pub mod diagnosis;
pub mod gui;
pub mod hardware;
pub mod i18n;
pub mod optimization;
pub mod security;

use crate::hardware::models::AppConfig;

pub fn run() -> Result<(), Box<dyn std::error::Error>> {
    env_logger::init();
    log::info!("GPU Tuner başlatılıyor...");

    let _config = AppConfig::default();
    log::info!("Yapılandırma yüklendi.");

    // GUI'yi başlat
    crate::gui::run_gui()
}
