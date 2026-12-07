//! Performans optimizasyonu ve profil yönetimi.

use crate::hardware::models::*;

/// Performans profili yöneticisi.
pub struct ProfileManager {
    current: PerformanceProfile,
    custom_power_limit: Option<f32>,
    custom_gpu_clock: Option<u32>,
    custom_memory_clock: Option<u32>,
}

impl ProfileManager {
    pub fn new() -> Self {
        Self {
            current: PerformanceProfile::Balanced,
            custom_power_limit: None,
            custom_gpu_clock: None,
            custom_memory_clock: None,
        }
    }

    pub fn profile(&self) -> PerformanceProfile {
        self.current.clone()
    }

    pub fn set_profile(&mut self, profile: PerformanceProfile) {
        self.current = profile;
    }

    /// Seçili profile göre önerilen güç sınırını döndürür (W).
    pub fn recommended_power_limit(&self, max_w: f32) -> f32 {
        match self.current {
            PerformanceProfile::Balanced => max_w * 0.75,
            PerformanceProfile::Performance => max_w * 0.95,
            PerformanceProfile::Custom => self.custom_power_limit.unwrap_or(max_w * 0.75),
            PerformanceProfile::Auto => max_w * 0.80,
        }
    }

    /// Seçili profile göre önerilen GPU saatini döndürür (MHz).
    pub fn recommended_gpu_clock(&self, max_mhz: u32) -> u32 {
        match self.current {
            PerformanceProfile::Balanced => (max_mhz as f32 * 0.85) as u32,
            PerformanceProfile::Performance => max_mhz,
            PerformanceProfile::Custom => self.custom_gpu_clock.unwrap_or(max_mhz),
            PerformanceProfile::Auto => (max_mhz as f32 * 0.90) as u32,
        }
    }

    /// Özel profil ayarlarını günceller.
    pub fn set_custom(&mut self, power_w: Option<f32>, gpu_clock: Option<u32>, mem_clock: Option<u32>) {
        self.custom_power_limit = power_w;
        self.custom_gpu_clock = gpu_clock;
        self.custom_memory_clock = mem_clock;
    }

    pub fn custom_power_limit(&self) -> Option<f32> {
        self.custom_power_limit
    }

    pub fn custom_gpu_clock(&self) -> Option<u32> {
        self.custom_gpu_clock
    }

    pub fn custom_memory_clock(&self) -> Option<u32> {
        self.custom_memory_clock
    }
}
