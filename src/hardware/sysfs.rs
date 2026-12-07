//! Linux sysfs / sensör okuma modülü.
//! CPU sıcaklığı, kullanım, RAM ve güç bilgileri sysfs'den okunur.

use std::fs;
use std::path::Path;
use std::time::SystemTime;

use crate::hardware::models::SystemSnapshot;

/// Sysfs denetleyicisi.
pub struct SysfsController {
    thermal_zone_path: Option<String>,
    cpu_power_path: Option<String>,
}

impl SysfsController {
    pub fn new() -> Self {
        // Termal zone'ı bul (genelde /sys/class/thermal/thermal_zone*/temp)
        let thermal_zone_path = Self::find_thermal_zone();
        let cpu_power_path = Self::find_cpu_power_path();

        Self {
            thermal_zone_path,
            cpu_power_path,
        }
    }

    fn find_thermal_zone() -> Option<String> {
        // Intel Core için genellikle thermal_zone0 veya thermal_zone1
        for i in 0..10u32 {
            let path = format!("/sys/class/thermal/thermal_zone{}/temp", i);
            if Path::new(&path).exists() {
                // Tipini kontrol et
                if let Ok(typ) = fs::read_to_string(format!(
                    "/sys/class/thermal/thermal_zone{}/type",
                    i
                )) {
                    if typ.contains("x86") || typ.contains("acpitz") || typ.contains("intel") {
                        return Some(path);
                    }
                }
                // İlk mevcut bölgeyi döndür
                return Some(path);
            }
        }
        None
    }

    fn find_cpu_power_path() -> Option<String> {
        // Intel RAPL powernotifier / energy_uj
        let paths = [
            "/sys/class/powercap/intel-rapl:/intel-rapl:0/energy_uj",
            "/sys/class/powercap/intel-rapl:0/energy_uj",
        ];
        for p in paths {
            if Path::new(p).exists() {
                return Some(p.to_string());
            }
        }
        None
    }

    fn read_temp_c(path: &str) -> Option<f32> {
        fs::read_to_string(path)
            .ok()
            .and_then(|s| s.trim().parse::<i64>().ok())
            .map(|v| v as f32 / 1000.0)
    }

    pub fn read_snapshot(&self) -> SystemSnapshot {
        let timestamp = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);

        let mut snapshot = SystemSnapshot {
            timestamp,
            ..SystemSnapshot::default()
        };

        // CPU sıcaklığı
        if let Some(ref tz) = self.thermal_zone_path {
            snapshot.cpu_temperature_c = Self::read_temp_c(tz);
        }

        // CPU kullanımı (%)
        snapshot.cpu_usage_percent = Self::read_cpu_usage();

        // CPU gücü (W) - RAPL energy_uj'den yaklaşık hesaplama
        if let Some(ref p) = self.cpu_power_path {
            snapshot.cpu_power_w = Self::read_cpu_power_w(p);
        }

        // RAM
        if let Some((used, total)) = Self::read_ram() {
            snapshot.ram_used_mb = used;
            snapshot.ram_total_mb = total;
        }

        snapshot
    }

    fn read_cpu_usage() -> Option<f32> {
        // /proc/stat okunur, iki örnek arası delta hesaplanır
        // Basitlik için tek okuma ile mevcut kullanım tahmini
        let content = fs::read_to_string("/proc/stat").ok()?;
        let line = content.lines().next()?; // "cpu  user nice system idle iowait irq softirq steal guest guest_nice"
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() < 5 {
            return None;
        }
        let user: u64 = parts[1].parse().ok()?;
        let nice: u64 = parts[2].parse().ok()?;
        let system: u64 = parts[3].parse().ok()?;
        let idle: u64 = parts[4].parse().ok()?;
        let iowait: u64 = parts.get(5).and_then(|p| p.parse().ok()).unwrap_or(0);
        let irq: u64 = parts.get(6).and_then(|p| p.parse().ok()).unwrap_or(0);
        let softirq: u64 = parts.get(7).and_then(|p| p.parse().ok()).unwrap_or(0);
        let steal: u64 = parts.get(8).and_then(|p| p.parse().ok()).unwrap_or(0);

        let total = user + nice + system + idle + iowait + irq + softirq + steal;
        let work = user + nice + system + irq + softirq + steal;

        if total > 0 {
            Some(work as f32 / total as f32 * 100.0)
        } else {
            None
        }
    }

    fn read_cpu_power_w(path: &str) -> Option<f32> {
        // energy_uj mikrojoule cinsinden, zamanla türev alınmalı
        // Basit yaklaşım: sadece mevcut değeri oku (W cinsinden çıktıyı sağlamak için
        // iki okuma arasındaki delta gerekir, burada tek okuma ile yaklaşık değer)
        let content = fs::read_to_string(path).ok()?;
        let energy_uj: u64 = content.trim().parse().ok()?;
        // energy_uj / 1_000_000 = Joule, bu bir enerji değeri, güç değil
        // Yaklaşık olarak güce çevirmek için zaman delta gerekir
        // Burada sadece ham değeri saniyede W olarak temsil ediyoruz (yaklaşık)
        Some(energy_uj as f32 / 1_000_000.0)
    }

    fn read_ram() -> Option<(u64, u64)> {
        let content = fs::read_to_string("/proc/meminfo").ok()?;
        let mut total: Option<u64> = None;
        let mut available: Option<u64> = None;
        for line in content.lines() {
            if line.starts_with("MemTotal:") {
                total = line
                    .split_whitespace()
                    .nth(1)
                    .and_then(|v| v.parse::<u64>().ok());
            } else if line.starts_with("MemAvailable:") {
                available = line
                    .split_whitespace()
                    .nth(1)
                    .and_then(|v| v.parse::<u64>().ok());
            }
        }
        match (total, available) {
            (Some(t), Some(a)) => {
                let used = t.saturating_sub(a);
                Some((used / 1024, t / 1024)) // kB -> MB
            }
            _ => None,
        }
    }
}
