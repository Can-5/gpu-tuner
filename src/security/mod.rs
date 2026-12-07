//! Güvenlik sistemi.
//! Kullanıcı onayı, sınırlı yetkili işlemler ve sıfırlama mekanizması.

use crate::hardware::models::*;

/// Güvenlik koruması ve onay yöneticisi.
pub struct SecurityGuard {
    pub require_confirmation: bool,
    pub last_applied_settings: Option<AppliedSettings>,
    pub temp_alert_c: i32,
}

#[derive(Debug, Clone)]
pub struct AppliedSettings {
    pub power_limit_w: f32,
    pub gpu_clock_mhz: u32,
    pub memory_clock_mhz: u32,
    pub timestamp: u64,
}

impl Default for SecurityGuard {
    fn default() -> Self {
        Self::new()
    }
}

impl SecurityGuard {
    pub fn new() -> Self {
        Self {
            require_confirmation: true,
            last_applied_settings: None,
            temp_alert_c: 80,
        }
    }

    /// Güç sınırı değişikliği için onay ister.
    pub fn confirm_power_change(&mut self, watts: f32, max_w: f32) -> Result<(), String> {
        if watts > max_w {
            return Err(format!(
                "Güç sınırı maksimum desteklenen değeri ({:.1} W) aşamaz.",
                max_w
            ));
        }
        if self.require_confirmation {
            // GUI'de onay diyalogu gösterilecek; burada sadece işareti koyar
            // Gerçek onay GUI katmanında yapılır
        }
        Ok(())
    }

    /// Ayarları uygular ve kaydeder.
    pub fn apply_settings(
        &mut self,
        power_w: f32,
        gpu_clock: u32,
        mem_clock: u32,
    ) -> Result<AppliedSettings, String> {
        let settings = AppliedSettings {
            power_limit_w: power_w,
            gpu_clock_mhz: gpu_clock,
            memory_clock_mhz: mem_clock,
            timestamp: std::time::SystemTime::now()
                .duration_since(std::time::SystemTime::UNIX_EPOCH)
                .map(|d| d.as_secs())
                .unwrap_or(0),
        };
        self.last_applied_settings = Some(settings.clone());
        Ok(settings)
    }

    /// Son uygulanan ayarlara geri döner (tek tuşlu sıfırlama).
    pub fn reset_to_defaults(&mut self) -> Option<AppliedSettings> {
        self.last_applied_settings.take()
    }

    /// Sıcaklık uyarı eşiğini kontrol eder.
    pub fn check_temperature(&self, temp_c: i32) -> bool {
        temp_c >= self.temp_alert_c
    }

    /// Voltaj değişikliği engellenir (güvenlik kuralı).
    pub fn voltage_change_blocked() -> &'static str {
        "GPU voltajı otomatik olarak değiştirilemez (güvenlik kuralı)."
    }

    /// BIOS değişikliği engellenir.
    pub fn bios_change_blocked() -> &'static str {
        "Belgelenmemiş BIOS değişiklikleri yapılmaz."
    }
}
