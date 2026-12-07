//! Donanım erişim katmanı.
//! Bu modül GUI'den ayrı tutulur. Tüm donanım okuma/yazma işlemleri burada yapılır.

pub mod models;
pub mod nvml;
pub mod sysfs;

use crate::hardware::models::*;
use crate::hardware::nvml::NvmlController;
use crate::hardware::sysfs::SysfsController;

/// Donanım denetleyicisi — NVML ve sysfs'i birleştirir.
pub struct HardwareController {
    pub nvml: NvmlController,
    pub sysfs: SysfsController,
}

impl HardwareController {
    pub fn new() -> Result<Self, String> {
        let nvml = NvmlController::new()?;
        let sysfs = SysfsController::new();
        Ok(Self { nvml, sysfs })
    }

    /// Tüm GPU verilerini okur.
    pub fn read_gpu_snapshot(&self) -> GpuSnapshot {
        self.nvml.read_snapshot()
    }

    /// Tüm CPU / sistem verilerini okur.
    pub fn read_system_snapshot(&self) -> SystemSnapshot {
        self.sysfs.read_snapshot()
    }

    /// Güç limitini ayarlar (W).
    pub fn set_power_limit(&self, watts: f32) -> Result<(), String> {
        self.nvml.set_power_limit(watts)
    }

    /// Güç sınırı aralığını döndürür (min_w, max_w).
    pub fn power_limit_constraints(&self) -> Result<(f32, f32), String> {
        self.nvml.power_limit_constraints()
    }

    /// GPU saati kilidi (overclock).
    pub fn set_gpu_clocks(&self, min_mhz: u32, max_mhz: u32) -> Result<(), String> {
        self.nvml.set_gpu_clocks(min_mhz, max_mhz)
    }

    /// GPU saati kilidini sıfırlar.
    pub fn reset_gpu_clocks(&self) -> Result<(), String> {
        self.nvml.reset_gpu_clocks()
    }

    /// Persistence modunu açar/kapatır.
    pub fn set_persistence_mode(&self, enabled: bool) -> Result<(), String> {
        self.nvml.set_persistence_mode(enabled)
    }

    /// Desteklenen grafik saatlerinin listesini döndürür.
    pub fn supported_graphics_clocks(&self) -> Result<Vec<u32>, String> {
        self.nvml.supported_graphics_clocks()
    }

    /// Otomatik mod: sıcaklığa göre güç ve GPU saati ayarlar, fan hızını raporlar.
    pub fn auto_adjust(
        &self,
        target_temp_c: i32,
        adjust_clock: bool,
        target_clock_mhz: u32,
    ) -> Result<AutoAdjustResult, String> {
        let snapshot = self.nvml.read_snapshot();
        let temp = match snapshot.temperature_c {
            Some(t) if t > 0 => t,
            _ => {
                return Ok(AutoAdjustResult {
                    temperature_c: 0,
                    fan_speed_percent: snapshot.fan_speed_percent,
                    power_changed: false,
                    new_power_w: None,
                    clock_changed: false,
                    new_clock_mhz: None,
                })
            }
        };

        let (min_w, max_w) = self.power_limit_constraints()?;
        let current_w = snapshot.power_limit_w.unwrap_or(130.0);
        let current_clock = snapshot.clock_graphics_mhz.unwrap_or(target_clock_mhz);

        let mut result = AutoAdjustResult {
            temperature_c: temp,
            fan_speed_percent: snapshot.fan_speed_percent,
            power_changed: false,
            new_power_w: None,
            clock_changed: false,
            new_clock_mhz: None,
        };

        let hysteresis = 5i32;
        let power_step = 5.0;
        let clock_step = 100u32;

        // --- Güç ayarlaması ---
        if temp > target_temp_c + 10 {
            // Kritik: agresif düşürme
            let new_w = (current_w - 10.0).max(min_w);
            if (new_w - current_w).abs() > 0.5 {
                let _ = self.nvml.set_power_limit(new_w);
                result.power_changed = true;
                result.new_power_w = Some(new_w);
            }
        } else if temp > target_temp_c + hysteresis {
            let new_w = (current_w - power_step).max(min_w);
            if (new_w - current_w).abs() > 0.5 {
                let _ = self.nvml.set_power_limit(new_w);
                result.power_changed = true;
                result.new_power_w = Some(new_w);
            }
        } else if temp < target_temp_c - hysteresis {
            let new_w = (current_w + power_step).min(max_w);
            if (new_w - current_w).abs() > 0.5 {
                let _ = self.nvml.set_power_limit(new_w);
                result.power_changed = true;
                result.new_power_w = Some(new_w);
            }
        }

        // --- GPU saati ayarlaması ---
        if adjust_clock {
            let supported = self.supported_graphics_clocks().unwrap_or_else(|_| {
                vec![300, 600, 900, 1200, 1500, 1700, 1800]
            });
            let max_clock = supported.iter().max().copied().unwrap_or(1800);
            let min_clock = supported.iter().min().copied().unwrap_or(300);

            let new_clock = if temp > target_temp_c + hysteresis {
                (current_clock.saturating_sub(clock_step)).max(min_clock)
            } else if temp < target_temp_c - hysteresis {
                (current_clock + clock_step).min(max_clock)
            } else {
                current_clock
            };

            if new_clock != current_clock {
                let _ = self.nvml.set_gpu_clocks(new_clock, new_clock);
                result.clock_changed = true;
                result.new_clock_mhz = Some(new_clock);
            }
        }

        Ok(result)
    }
}

impl Default for HardwareController {
    fn default() -> Self {
        Self::new().unwrap_or_else(|e| {
            eprintln!("HardwareController başlatılamadı: {}", e);
            // Boş / devre dışı durum
            Self {
                nvml: NvmlController::disabled(),
                sysfs: SysfsController::new(),
            }
        })
    }
}
