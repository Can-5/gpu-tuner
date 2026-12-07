//! TOML yapılandırma yönetimi.

use crate::hardware::models::AppConfig;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

const CONFIG_PATH: &str = "/etc/gpu-tuner/settings.toml";

/// Yapılandırmayı dosyadan yükler veya varsayılan döndürür.
pub fn load_config() -> AppConfig {
    let home_dir = std::env::var("HOME").unwrap_or_else(|_| ".".to_string());
    let user_config_path = format!("{}/.config/gpu-tuner/settings.toml", home_dir);
    let paths = [user_config_path, CONFIG_PATH.to_string()];
    for p in &paths {
        if Path::new(p).exists() {
            if let Ok(content) = fs::read_to_string(p) {
                if let Ok(cfg) = toml::from_str::<AppConfig>(&content) {
                    return cfg;
                }
            }
        }
    }
    AppConfig::default()
}

/// Yapılandırmayı dosyaya kaydeder (kullanıcı dizini).
pub fn save_config(cfg: &AppConfig) -> Result<(), String> {
    let dir = std::env::var("HOME").unwrap_or_else(|_| ".".to_string());
    let path = format!("{}/.config/gpu-tuner/settings.toml", dir);
    if let Some(parent) = Path::new(&path).parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let content = toml::to_string_pretty(cfg).map_err(|e| e.to_string())?;
    fs::write(&path, content).map_err(|e| e.to_string())?;
    Ok(())
}

/// Örnek ayar dosyası içeriği.
pub fn example_config() -> String {
    r#"# GPU Tuner Yapılandırma Dosyası
# Konum: ~/.config/gpu-tuner/settings.toml

[profile]
# "Balanced", "Performance", "Custom"
name = "Balanced"

[limits]
# Güç sınırı (W) - None ise otomatik
power_limit_w = null
# GPU saati (MHz)
gpu_clock_mhz = null
# Bellek saati (MHz)
memory_clock_mhz = null

[alerts]
# Sıcaklık uyarısı (°C)
temp_alert_c = 80

[gui]
auto_refresh = true
refresh_ms = 1000
language = "tr"
theme = "dark"
"#
    .to_string()
}
