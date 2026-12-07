//! Uluslararasılaştırma (TR / EN).

use std::collections::HashMap;

pub struct I18n {
    strings: HashMap<&'static str, HashMap<&'static str, &'static str>>,
    current_lang: String,
}

impl I18n {
    pub fn new(lang: &str) -> Self {
        let mut strings: HashMap<&'static str, HashMap<&'static str, &'static str>> =
            HashMap::new();

        // Turkish
        strings.insert(
            "tr",
            HashMap::from([
                ("app_title", "GPU Tuner – Fedora"),
                ("dashboard", "Ana Gösterge Paneli"),
                ("gpu_monitor", "GPU İzleme"),
                ("cpu_monitor", "CPU İzleme"),
                ("profiles", "Performans Profilleri"),
                ("gpu_settings", "GPU Ayarları"),
                ("diagnosis", "Darboğaz Teşhisi"),
                ("hardware", "Donanım Bilgileri"),
                ("settings", "Ayarlar"),
                ("language", "Dil"),
                ("theme", "Tema"),
                ("temp", "Sıcaklık"),
                ("power", "Güç"),
                ("usage", "Kullanım"),
                ("clock", "Saat Hızı"),
                ("vram", "VRAM"),
                ("fan", "Fan"),
                ("status", "Durum"),
                ("auto_refresh", "Otomatik Yenileme"),
                ("export_csv", "CSV Dışa Aktar"),
                ("reset_defaults", "Fabrika Ayarı"),
                ("power_boost", "Power Boost (Maksimum W)"),
                ("overclock", "Overclock Uygula"),
                ("profile_balanced", "Dengeli"),
                ("profile_performance", "Performans"),
                ("profile_custom", "Özel"),
                ("profile_auto", "Otomatik"),
                ("temp_alert", "Sıcaklık Uyarısı (°C)"),
                ("auto_mode", "Otomatik Mod"),
                ("auto_mode_enable", "Otomatik güç ayarını etkinleştir"),
                ("auto_target_temp", "Hedef sıcaklık (°C)"),
                ("auto_mode_desc", "GPU sıcaklığı hedef değerde tutulmak üzere güç limiti otomatik ayarlanır."),
                ("auto_status_active", "Otomatik mod aktif"),
                ("auto_status_inactive", "Otomatik mod kapalı"),
                ("auto_adjust_clock", "GPU saatini otomatik ayarla"),
                ("auto_target_clock", "Hedef GPU saati (MHz)"),
                ("fan_speed", "Fan Hızı"),
                ("fan_auto_note", "Fan hızı NVML üzerinden salt-okunurdur (tüketici GPU'larında ayarlanamaz)."),
                ("confirm_title", "Onay"),
                ("confirm_msg", "Bu işlem donanım ayarlarını değiştirecektir. Devam etmek istiyor musunuz?"),
                ("error_root", "Bu işlem için root yetkisi gereklidir."),
                ("error_nvidia", "NVIDIA sürücüsü veya NVML erişilemiyor."),
                ("msg_no_bottleneck", "Herhangi bir önemli darboğaz tespit edilmedi."),
                ("msg_thermal", "Termal kısıtlama tespit edildi."),
                ("msg_power_limit", "Güç limiti kısıtlaması tespit edildi."),
                ("msg_cpu_bottleneck", "CPU darboğazı tespit edildi."),
                ("msg_gpu_bottleneck", "GPU darboğazı tespit edildi."),
                ("hardware_info", "Donanım Bilgileri"),
                ("gpu_name", "GPU Adı"),
                ("gpu_temp", "GPU Sıcaklığı"),
                ("gpu_hotspot", "GPU Hotspot Sıcaklığı"),
                ("gpu_power", "GPU Güç Tüketimi"),
                ("gpu_power_limit", "GPU Güç Sınırı"),
                ("gpu_clock", "GPU Çekirdek Frekansı"),
                ("gpu_mem_clock", "GPU Bellek Frekansı"),
                ("vram_used", "VRAM Kullanımı"),
                ("fan_speed", "Fan Hızı"),
                ("cpu_temp", "CPU Sıcaklığı"),
                ("cpu_usage", "CPU Kullanımı"),
                ("cpu_power", "CPU Güç Tüketimi"),
                ("ram_used", "Sistem RAM Kullanımı"),
                ("thermal_throttle", "Termal Kısıtlama"),
                ("power_throttle", "Güç Kısıtlama"),
                ("persistence", "Persistence Modu"),
                ("memory_usage", "Bellek Kullanımı"),
            ]),
        );

        // English
        strings.insert(
            "en",
            HashMap::from([
                ("app_title", "GPU Tuner – Fedora Edition"),
                ("dashboard", "Dashboard"),
                ("gpu_monitor", "GPU Monitor"),
                ("cpu_monitor", "CPU Monitor"),
                ("profiles", "Performance Profiles"),
                ("gpu_settings", "GPU Settings"),
                ("diagnosis", "Bottleneck Diagnosis"),
                ("hardware", "Hardware Info"),
                ("settings", "Settings"),
                ("language", "Language"),
                ("theme", "Theme"),
                ("temp", "Temperature"),
                ("power", "Power"),
                ("usage", "Usage"),
                ("clock", "Clock Speed"),
                ("vram", "VRAM"),
                ("fan", "Fan"),
                ("status", "Status"),
                ("auto_refresh", "Auto Refresh"),
                ("export_csv", "Export CSV"),
                ("reset_defaults", "Reset to Defaults"),
                ("power_boost", "Power Boost (Max W)"),
                ("overclock", "Apply Overclock"),
                ("profile_balanced", "Balanced"),
                ("profile_performance", "Performance"),
                ("profile_custom", "Custom"),
                ("profile_auto", "Auto"),
                ("temp_alert", "Temperature Alert (°C)"),
                ("auto_mode", "Auto Mode"),
                ("auto_mode_enable", "Enable automatic power adjustment"),
                ("auto_target_temp", "Target temperature (°C)"),
                ("auto_mode_desc", "GPU temperature is kept at target by automatically adjusting power limit."),
                ("auto_status_active", "Auto mode active"),
                ("auto_status_inactive", "Auto mode inactive"),
                ("auto_adjust_clock", "Auto-adjust GPU clock"),
                ("auto_target_clock", "Target GPU clock (MHz)"),
                ("fan_speed", "Fan Speed"),
                ("fan_auto_note", "Fan speed is read-only via NVML (not adjustable on consumer GPUs)."),
                ("confirm_title", "Confirmation"),
                ("confirm_msg", "This operation will change hardware settings. Do you want to continue?"),
                ("error_root", "Root privileges required for this operation."),
                ("error_nvidia", "NVIDIA driver or NVML not accessible."),
                ("msg_no_bottleneck", "No significant bottleneck detected."),
                ("msg_thermal", "Thermal throttling detected."),
                ("msg_power_limit", "Power limit throttling detected."),
                ("msg_cpu_bottleneck", "CPU bottleneck detected."),
                ("msg_gpu_bottleneck", "GPU bottleneck detected."),
                ("hardware_info", "Hardware Information"),
                ("gpu_name", "GPU Name"),
                ("gpu_temp", "GPU Temperature"),
                ("gpu_hotspot", "GPU Hotspot Temperature"),
                ("gpu_power", "GPU Power Consumption"),
                ("gpu_power_limit", "GPU Power Limit"),
                ("gpu_clock", "GPU Core Clock"),
                ("gpu_mem_clock", "GPU Memory Clock"),
                ("vram_used", "VRAM Usage"),
                ("fan_speed", "Fan Speed"),
                ("cpu_temp", "CPU Temperature"),
                ("cpu_usage", "CPU Usage"),
                ("cpu_power", "CPU Power Consumption"),
                ("ram_used", "System RAM Usage"),
                ("thermal_throttle", "Thermal Throttling"),
                ("power_throttle", "Power Throttling"),
                ("persistence", "Persistence Mode"),
                ("memory_usage", "Memory Usage"),
            ]),
        );

        Self {
            strings,
            current_lang: lang.to_string(),
        }
    }

    pub fn t(&self, key: &'static str) -> String {
        self.strings
            .get(self.current_lang.as_str())
            .and_then(|m| m.get(key))
            .copied()
            .unwrap_or(key)
            .to_string()
    }

    pub fn set_lang(&mut self, lang: &str) {
        self.current_lang = lang.to_string();
    }
}
