//! Donanım veri modelleri.

use serde::{Deserialize, Serialize};
use std::time::SystemTime;

/// GPU anlık görüntüsü.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct GpuSnapshot {
    pub timestamp: u64,
    pub name: String,
    pub temperature_c: Option<i32>,
    pub temperature_hotspot_c: Option<i32>,
    pub utilization_gpu_percent: Option<u32>,
    pub utilization_memory_percent: Option<u32>,
    pub power_draw_w: Option<f32>,
    pub power_limit_w: Option<f32>,
    pub power_limit_min_w: Option<f32>,
    pub power_limit_max_w: Option<f32>,
    pub clock_graphics_mhz: Option<u32>,
    pub clock_memory_mhz: Option<u32>,
    pub vram_used_mb: Option<u64>,
    pub vram_total_mb: Option<u64>,
    pub fan_speed_percent: Option<u32>,
    pub persistence_mode: Option<bool>,
    pub throttling_reasons: Vec<String>,
}

/// CPU / sistem anlık görüntüsü.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemSnapshot {
    pub timestamp: u64,
    pub cpu_temperature_c: Option<f32>,
    pub cpu_usage_percent: Option<f32>,
    pub cpu_power_w: Option<f32>,
    pub ram_used_mb: u64,
    pub ram_total_mb: u64,
    pub ac_adapter_online: Option<bool>,
    pub thermal_throttling: bool,
    pub power_limit_throttling: bool,
}

impl Default for SystemSnapshot {
    fn default() -> Self {
        Self {
            timestamp: SystemTime::now()
                .duration_since(SystemTime::UNIX_EPOCH)
                .map(|d| d.as_secs())
                .unwrap_or(0),
            cpu_temperature_c: None,
            cpu_usage_percent: None,
            cpu_power_w: None,
            ram_used_mb: 0,
            ram_total_mb: 0,
            ac_adapter_online: None,
            thermal_throttling: false,
            power_limit_throttling: false,
        }
    }
}

/// Teşhis sonucu.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiagnosisResult {
    pub gpu_bottleneck: bool,
    pub cpu_bottleneck: bool,
    pub thermal_throttling: bool,
    pub power_limit_throttling: bool,
    pub voltage_limited: bool,
    pub hybrid_graphics_detected: bool,
    pub ac_adapter_online: Option<bool>,
    pub messages: Vec<String>,
    pub recommendations: Vec<String>,
}

/// Performans profili.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum PerformanceProfile {
    Balanced,
    Performance,
    Custom,
    Auto,
}

impl Default for PerformanceProfile {
    fn default() -> Self {
        PerformanceProfile::Balanced
    }
}

impl std::fmt::Display for PerformanceProfile {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PerformanceProfile::Balanced => write!(f, "Dengeli"),
            PerformanceProfile::Performance => write!(f, "Performans"),
            PerformanceProfile::Custom => write!(f, "Özel"),
            PerformanceProfile::Auto => write!(f, "Otomatik"),
        }
    }
}

/// Uygulama yapılandırması.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub profile: PerformanceProfile,
    pub power_limit_w: Option<f32>,
    pub gpu_clock_mhz: Option<u32>,
    pub memory_clock_mhz: Option<u32>,
    pub temp_alert_c: Option<i32>,
    pub auto_refresh: bool,
    pub refresh_ms: u64,
    pub language: String,
    pub theme: String,
    pub auto_mode: bool,
    pub auto_target_temp_c: i32,
    pub auto_adjust_clock: bool,
    pub auto_target_clock_mhz: u32,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            profile: PerformanceProfile::Balanced,
            power_limit_w: None,
            gpu_clock_mhz: None,
            memory_clock_mhz: None,
            temp_alert_c: Some(80),
            auto_refresh: true,
            refresh_ms: 1000,
            language: "tr".to_string(),
            theme: "dark".to_string(),
            auto_mode: false,
            auto_target_temp_c: 75,
            auto_adjust_clock: true,
            auto_target_clock_mhz: 1500,
        }
    }
}

/// Otomatik ayarlama sonucu.
#[derive(Debug, Clone)]
pub struct AutoAdjustResult {
    pub temperature_c: i32,
    pub fan_speed_percent: Option<u32>,
    pub power_changed: bool,
    pub new_power_w: Option<f32>,
    pub clock_changed: bool,
    pub new_clock_mhz: Option<u32>,
}
