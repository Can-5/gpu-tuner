//! Ana egui/eframe uygulaması.

use crate::gui::pages::{AppState, Page};
use crate::hardware::HardwareController;
use crate::i18n::I18n;
use crate::hardware::models::{AppConfig, PerformanceProfile};

pub struct GpuTunerApp {
    hardware: HardwareController,
    state: AppState,
    auto_refresh: bool,
    last_tick: std::time::Instant,
}

impl GpuTunerApp {
    pub fn new(
        _cc: &eframe::CreationContext<'_>,
        hardware: HardwareController,
        i18n: I18n,
        config: AppConfig,
    ) -> Self {
        let auto_refresh = config.auto_refresh;
        let mut state = AppState::new(config, i18n);

        state.gpu = hardware.read_gpu_snapshot();
        state.system = hardware.read_system_snapshot();

        Self {
            hardware,
            state,
            auto_refresh,
            last_tick: std::time::Instant::now(),
        }
    }

    fn refresh_data(&mut self) {
        self.state.gpu = self.hardware.read_gpu_snapshot();
        self.state.system = self.hardware.read_system_snapshot();

        let engine = crate::diagnosis::DiagnosisEngine::new();
        self.state.diagnosis = engine.diagnose(&self.state.gpu, &self.state.system);
    }

    fn ui_top_bar(&mut self, ui: &mut egui::Ui) {
        let title = self.state.t("app_title");
        ui.horizontal(|ui| {
            ui.heading(egui::RichText::new(title).color(egui::Color32::from_rgb(102, 166, 255)));

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.button("🔄 Yenile").clicked() {
                    self.refresh_data();
                }
                if ui.button("⚙ Ayarlar").clicked() {
                    self.state.page = Page::Settings;
                }
            });
        });
        ui.separator();
    }

    fn ui_nav(&mut self, ui: &mut egui::Ui) {
        let pages = Page::all();
        let titles: Vec<String> = pages.iter().map(|p| self.state.t(p.title(&self.state.i18n))).collect();
        let active = self.state.page;

        ui.horizontal(|ui| {
            for (i, page) in pages.iter().enumerate() {
                let is_active = active == *page;
                if ui.selectable_label(is_active, &titles[i]).clicked() {
                    self.state.page = *page;
                }
            }
        });
        ui.separator();
    }

    fn ui_dashboard(&mut self, ui: &mut egui::Ui) {
        let g = self.state.gpu.clone();
        let s = self.state.system.clone();
        let d = self.state.diagnosis.clone();

        ui.heading(self.state.t("dashboard"));

        if d.thermal_throttling {
            ui.colored_label(egui::Color32::from_rgb(255, 100, 100), self.state.t("msg_thermal"));
        } else if d.power_limit_throttling {
            ui.colored_label(egui::Color32::from_rgb(255, 180, 80), self.state.t("msg_power_limit"));
        } else {
            ui.colored_label(egui::Color32::from_rgb(100, 220, 120), self.state.t("msg_no_bottleneck"));
        }

        ui.separator();

        egui::Grid::new("dashboard_grid").num_columns(3).spacing(egui::vec2(20.0, 20.0)).show(ui, |ui| {
            self.metric_card(ui, self.state.t("gpu_temp"), format!("{} °C", g.temperature_c.unwrap_or(0)));
            self.metric_card(ui, self.state.t("gpu_power"), format!("{:.1} W", g.power_draw_w.unwrap_or(0.0)));
            self.metric_card(ui, self.state.t("gpu_power_limit"), format!("{:.1} / {:.1} W", g.power_limit_w.unwrap_or(0.0), g.power_limit_max_w.unwrap_or(130.0)));
            ui.end_row();

            self.metric_card(ui, self.state.t("gpu_clock"), format!("{} MHz", g.clock_graphics_mhz.unwrap_or(0)));
            self.metric_card(ui, self.state.t("vram"), format!("{} / {} MB", g.vram_used_mb.unwrap_or(0), g.vram_total_mb.unwrap_or(0)));
            self.metric_card(ui, self.state.t("usage"), format!("{} %", g.utilization_gpu_percent.unwrap_or(0)));
            ui.end_row();

            self.metric_card(ui, self.state.t("fan"), g.fan_speed_percent.map_or("N/A".to_string(), |s| format!("{} %", s)));
            self.metric_card(ui, self.state.t("cpu_temp"), format!("{:.1} °C", s.cpu_temperature_c.unwrap_or(0.0)));
            self.metric_card(ui, self.state.t("ram_used"), format!("{} / {} MB", s.ram_used_mb, s.ram_total_mb));
            ui.end_row();
        });
    }

    fn metric_card(&mut self, ui: &mut egui::Ui, title: String, value: String) {
        egui::Frame::none()
            .fill(egui::Color32::from_rgb(30, 30, 35))
            .rounding(8.0)
            .inner_margin(12.0)
            .stroke(egui::Stroke::new(1.0, egui::Color32::from_rgb(60, 60, 70)))
            .show(ui, |ui| {
                ui.vertical(|ui| {
                    ui.label(egui::RichText::new(title).size(12.0).color(egui::Color32::from_rgb(160, 160, 170)));
                    ui.label(egui::RichText::new(value).size(20.0).color(egui::Color32::from_rgb(240, 240, 240)));
                });
            });
    }

    fn ui_gpu_monitor(&mut self, ui: &mut egui::Ui) {
        let g = self.state.gpu.clone();

        ui.heading(self.state.t("gpu_monitor"));

        egui::Grid::new("gpu_monitor_grid").num_columns(2).spacing(egui::vec2(15.0, 15.0)).show(ui, |ui| {
            ui.label(self.state.t("gpu_name"));
            ui.label(&g.name);
            ui.end_row();

            ui.label(self.state.t("gpu_temp"));
            ui.label(format!("{} °C", g.temperature_c.unwrap_or(0)));
            ui.end_row();

            ui.label(self.state.t("gpu_hotspot"));
            ui.label(g.temperature_hotspot_c.map_or("N/A".to_string(), |t| format!("{} °C", t)));
            ui.end_row();

            ui.label(self.state.t("gpu_power"));
            ui.label(format!("{:.1} W", g.power_draw_w.unwrap_or(0.0)));
            ui.end_row();

            ui.label(self.state.t("gpu_power_limit"));
            ui.label(format!("{:.1} W", g.power_limit_w.unwrap_or(0.0)));
            ui.end_row();

            ui.label(self.state.t("gpu_clock"));
            ui.label(format!("{} MHz", g.clock_graphics_mhz.unwrap_or(0)));
            ui.end_row();

            ui.label(self.state.t("gpu_mem_clock"));
            ui.label(format!("{} MHz", g.clock_memory_mhz.unwrap_or(0)));
            ui.end_row();

            ui.label(self.state.t("vram"));
            ui.label(format!("{} / {} MB", g.vram_used_mb.unwrap_or(0), g.vram_total_mb.unwrap_or(0)));
            ui.end_row();

            ui.label(self.state.t("fan"));
            ui.label(g.fan_speed_percent.map_or("N/A".to_string(), |s| format!("{} %", s)));
            ui.end_row();

            ui.label(self.state.t("usage"));
            ui.label(format!("{} %", g.utilization_gpu_percent.unwrap_or(0)));
            ui.end_row();

            ui.label(self.state.t("persistence"));
            ui.label(g.persistence_mode.map_or("N/A".to_string(), |b| if b { "Açık".to_string() } else { "Kapalı".to_string() }));
            ui.end_row();
        });

        ui.separator();
        if ui.button(self.state.t("reset_defaults")).clicked() {
            let _ = self.hardware.reset_gpu_clocks();
            let _ = self.hardware.set_power_limit(130.0);
        }
    }

    fn ui_cpu_monitor(&mut self, ui: &mut egui::Ui) {
        let s = self.state.system.clone();

        ui.heading(self.state.t("cpu_monitor"));

        egui::Grid::new("cpu_monitor_grid").num_columns(2).spacing(egui::vec2(15.0, 15.0)).show(ui, |ui| {
            ui.label(self.state.t("cpu_temp"));
            ui.label(format!("{:.1} °C", s.cpu_temperature_c.unwrap_or(0.0)));
            ui.end_row();

            ui.label(self.state.t("cpu_usage"));
            ui.label(format!("{:.1} %", s.cpu_usage_percent.unwrap_or(0.0)));
            ui.end_row();

            ui.label(self.state.t("cpu_power"));
            ui.label(format!("{:.1} W", s.cpu_power_w.unwrap_or(0.0)));
            ui.end_row();

            ui.label(self.state.t("ram_used"));
            ui.label(format!("{} / {} MB", s.ram_used_mb, s.ram_total_mb));
            ui.end_row();

            ui.label(self.state.t("thermal_throttle"));
            ui.label(if s.thermal_throttling { "Evet" } else { "Hayır" });
            ui.end_row();

            ui.label(self.state.t("power_throttle"));
            ui.label(if s.power_limit_throttling { "Evet" } else { "Hayır" });
            ui.end_row();
        });

        ui.separator();
        if ui.button(self.state.t("reset_defaults")).clicked() {
            // No CPU reset needed
        }
    }

    fn ui_profiles(&mut self, ui: &mut egui::Ui) {
        let balanced = self.state.t("profile_balanced");
        let performance = self.state.t("profile_performance");
        let custom = self.state.t("profile_custom");
        let auto = self.state.t("profile_auto");
        let apply_btn = "Profil Uygula".to_string();

        ui.heading(self.state.t("profiles"));

        ui.radio_value(
            &mut self.state.config.profile,
            PerformanceProfile::Balanced,
            balanced,
        );
        ui.radio_value(
            &mut self.state.config.profile,
            PerformanceProfile::Performance,
            performance,
        );
        ui.radio_value(
            &mut self.state.config.profile,
            PerformanceProfile::Custom,
            custom,
        );
        ui.radio_value(
            &mut self.state.config.profile,
            PerformanceProfile::Auto,
            auto,
        );

        ui.separator();

        if matches!(self.state.config.profile, PerformanceProfile::Custom) {
            ui.label("Özel Güç Limiti (W):");
            let power_w = self.state.config.power_limit_w.unwrap_or(0.0);
            let mut power_str = power_w.to_string();
            ui.text_edit_singleline(&mut power_str);
            if let Ok(w) = power_str.parse::<f32>() {
                self.state.config.power_limit_w = Some(w);
            }
        }

        if matches!(self.state.config.profile, PerformanceProfile::Auto) {
            ui.separator();
            ui.label(self.state.t("auto_mode_desc"));
            ui.label("Hedef Sıcaklık (°C):");
            let mut target_str = self.state.config.auto_target_temp_c.to_string();
            ui.text_edit_singleline(&mut target_str);
            if let Ok(t) = target_str.parse::<i32>() {
                self.state.config.auto_target_temp_c = t;
            }
            ui.separator();
            let clock_lbl = self.state.t("auto_adjust_clock");
            ui.checkbox(&mut self.state.config.auto_adjust_clock, clock_lbl);
            ui.label(self.state.t("auto_target_clock"));
            let mut clock_str = self.state.config.auto_target_clock_mhz.to_string();
            ui.text_edit_singleline(&mut clock_str);
            if let Ok(m) = clock_str.parse::<u32>() {
                self.state.config.auto_target_clock_mhz = m;
            }
            ui.separator();
            ui.label(format!("{} %", self.state.gpu.fan_speed_percent.unwrap_or(0)));
            ui.label(self.state.t("fan_auto_note"));
            ui.separator();
            ui.colored_label(
                egui::Color32::from_rgb(100, 220, 120),
                self.state.t("auto_status_active"),
            );
        }

        ui.separator();
        if ui.button(apply_btn).clicked() {
            match self.state.config.profile {
                PerformanceProfile::Balanced => {
                    let _ = self.hardware.set_power_limit(97.5);
                }
                PerformanceProfile::Performance => {
                    let _ = self.hardware.set_power_limit(123.5);
                }
                PerformanceProfile::Custom => {
                    if let Some(w) = self.state.config.power_limit_w {
                        let _ = self.hardware.set_power_limit(w);
                    }
                }
                PerformanceProfile::Auto => {
                    if let Err(e) = self.hardware.auto_adjust(
                        self.state.config.auto_target_temp_c,
                        self.state.config.auto_adjust_clock,
                        self.state.config.auto_target_clock_mhz,
                    ) {
                        eprintln!("Otomatik mod hatası: {}", e);
                    }
                }
            }
        }
    }

    fn ui_gpu_settings(&mut self, ui: &mut egui::Ui) {
        let g = self.state.gpu.clone();
        let (min_w, max_w) = (g.power_limit_min_w.unwrap_or(1.0), g.power_limit_max_w.unwrap_or(130.0));
        let power_boost = self.state.t("power_boost");
        let overclock = self.state.t("overclock");
        let reset = self.state.t("reset_defaults");
        let auto_mode = self.state.t("auto_mode");
        let security_warn = "⚠ Güvenlik: Overclock ve power boost işlemleri donanıma zarar verebilir.".to_string();

        ui.heading(self.state.t("gpu_settings"));

        ui.label(format!("Güç Sınırı Aralığı: {:.1} W – {:.1} W", min_w, max_w));

        let is_auto = self.state.config.auto_mode || matches!(self.state.config.profile, PerformanceProfile::Auto);

        ui.horizontal(|ui| {
            ui.checkbox(&mut self.state.config.auto_mode, auto_mode);
            if is_auto {
                ui.colored_label(
                    egui::Color32::from_rgb(100, 220, 120),
                    self.state.t("auto_status_active"),
                );
            } else {
                ui.colored_label(
                    egui::Color32::from_rgb(160, 160, 170),
                    self.state.t("auto_status_inactive"),
                );
            }
        });

        if is_auto {
            ui.label(self.state.t("auto_mode_desc"));
            ui.separator();
            let clock_lbl = self.state.t("auto_adjust_clock");
            ui.checkbox(&mut self.state.config.auto_adjust_clock, clock_lbl);
            ui.label(self.state.t("auto_target_clock"));
            let mut clock_str = self.state.config.auto_target_clock_mhz.to_string();
            ui.text_edit_singleline(&mut clock_str);
            if let Ok(m) = clock_str.parse::<u32>() {
                self.state.config.auto_target_clock_mhz = m;
            }
            ui.separator();
            ui.label(format!("{} %", self.state.gpu.fan_speed_percent.unwrap_or(0)));
            ui.label(self.state.t("fan_auto_note"));
        }

        let power_w = self.state.config.power_limit_w.unwrap_or(0.0);
        let mut power_str = power_w.to_string();
        ui.label("Güç Limiti (W):");
        ui.text_edit_singleline(&mut power_str);
        if let Ok(w) = power_str.parse::<f32>() {
            self.state.config.power_limit_w = Some(w);
        }

        ui.separator();

        if ui.button(power_boost).clicked() {
            if let Ok((_, mx)) = self.hardware.power_limit_constraints() {
                let _ = self.hardware.set_power_limit(mx);
                self.state.config.power_limit_w = Some(mx);
            }
        }

        if ui.button(overclock).clicked() {
            if let Err(e) = self.hardware.set_gpu_clocks(1900, 1900) {
                eprintln!("Overclock hatası: {}", e);
            }
        }

        if ui.button(reset).clicked() {
            let _ = self.hardware.reset_gpu_clocks();
            let _ = self.hardware.set_power_limit(130.0);
            self.state.config.power_limit_w = Some(130.0);
        }

        ui.separator();
        ui.colored_label(
            egui::Color32::from_rgb(255, 100, 100),
            security_warn,
        );
    }

    fn ui_diagnosis(&mut self, ui: &mut egui::Ui) {
        let d = self.state.diagnosis.clone();

        ui.heading(self.state.t("diagnosis"));

        for msg in &d.messages {
            ui.label(format!("• {}", msg));
        }

        ui.separator();
        ui.label("Öneriler:");
        for rec in &d.recommendations {
            ui.label(format!("– {}", rec));
        }

        ui.separator();
        ui.label(format!("GPU darboğazı: {}", d.gpu_bottleneck));
        ui.label(format!("CPU darboğazı: {}", d.cpu_bottleneck));
        ui.label(format!("Termal kısıtlama: {}", d.thermal_throttling));
        ui.label(format!("Güç kısıtlama: {}", d.power_limit_throttling));
    }

    fn ui_hardware(&mut self, ui: &mut egui::Ui) {
        let g = self.state.gpu.clone();
        let s = self.state.system.clone();

        ui.heading(self.state.t("hardware"));

        egui::Grid::new("hardware_grid").num_columns(2).spacing(egui::vec2(15.0, 15.0)).show(ui, |ui| {
            ui.label(self.state.t("gpu_name"));
            ui.label(&g.name);
            ui.end_row();

            ui.label(self.state.t("gpu_temp"));
            ui.label(format!("{} °C", g.temperature_c.unwrap_or(0)));
            ui.end_row();

            ui.label(self.state.t("gpu_power"));
            ui.label(format!("{:.1} W", g.power_draw_w.unwrap_or(0.0)));
            ui.end_row();

            ui.label(self.state.t("gpu_power_limit"));
            ui.label(format!("{:.1} / {:.1} W", g.power_limit_w.unwrap_or(0.0), g.power_limit_max_w.unwrap_or(130.0)));
            ui.end_row();

            ui.label(self.state.t("gpu_clock"));
            ui.label(format!("{} MHz", g.clock_graphics_mhz.unwrap_or(0)));
            ui.end_row();

            ui.label(self.state.t("vram"));
            ui.label(format!("{} / {} MB", g.vram_used_mb.unwrap_or(0), g.vram_total_mb.unwrap_or(0)));
            ui.end_row();

            ui.label(self.state.t("fan"));
            ui.label(g.fan_speed_percent.map_or("Desteklenmiyor".to_string(), |s| format!("{} %", s)));
            ui.end_row();

            ui.label(self.state.t("cpu_temp"));
            ui.label(format!("{:.1} °C", s.cpu_temperature_c.unwrap_or(0.0)));
            ui.end_row();

            ui.label(self.state.t("ram_used"));
            ui.label(format!("{} / {} MB", s.ram_used_mb, s.ram_total_mb));
            ui.end_row();
        });
    }

    fn ui_settings(&mut self, ui: &mut egui::Ui) {
        let language_lbl = self.state.t("language");
        let theme_lbl = self.state.t("theme");
        let temp_alert_lbl = self.state.t("temp_alert");
        let export_csv = self.state.t("export_csv");
        let reset = self.state.t("reset_defaults");

        ui.heading(self.state.t("settings"));

        ui.label(language_lbl);
        egui::ComboBox::from_label("")
            .selected_text(&self.state.config.language)
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut self.state.config.language, "tr".to_string(), "Türkçe");
                ui.selectable_value(&mut self.state.config.language, "en".to_string(), "English");
            });

        ui.separator();

        ui.label(theme_lbl);
        egui::ComboBox::from_label("")
            .selected_text(&self.state.config.theme)
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut self.state.config.theme, "dark".to_string(), "Karanlık");
                ui.selectable_value(&mut self.state.config.theme, "light".to_string(), "Açık");
            });

        ui.separator();

        ui.label(temp_alert_lbl);
        let alert_c = self.state.config.temp_alert_c.unwrap_or(80);
        let mut alert_str = alert_c.to_string();
        ui.text_edit_singleline(&mut alert_str);
        if let Ok(t) = alert_str.parse::<i32>() {
            self.state.config.temp_alert_c = Some(t);
            self.state.security.temp_alert_c = t;
        }

        ui.separator();

        ui.collapsing(self.state.t("auto_mode"), |ui| {
            ui.label(self.state.t("auto_mode_desc"));
            ui.separator();
            ui.horizontal(|ui| {
                let auto_enable_lbl = self.state.t("auto_mode_enable");
                ui.checkbox(&mut self.state.config.auto_mode, auto_enable_lbl);
            });
            ui.label(self.state.t("auto_target_temp"));
            let mut target_str = self.state.config.auto_target_temp_c.to_string();
            ui.text_edit_singleline(&mut target_str);
            if let Ok(t) = target_str.parse::<i32>() {
                self.state.config.auto_target_temp_c = t;
            }
            ui.separator();
            let clock_lbl = self.state.t("auto_adjust_clock");
            ui.checkbox(&mut self.state.config.auto_adjust_clock, clock_lbl);
            ui.label(self.state.t("auto_target_clock"));
            let mut clock_str = self.state.config.auto_target_clock_mhz.to_string();
            ui.text_edit_singleline(&mut clock_str);
            if let Ok(m) = clock_str.parse::<u32>() {
                self.state.config.auto_target_clock_mhz = m;
            }
            ui.separator();
            ui.label(format!("{} %", self.state.gpu.fan_speed_percent.unwrap_or(0)));
            ui.label(self.state.t("fan_auto_note"));
            ui.separator();
            let is_auto_active = self.state.config.auto_mode || matches!(self.state.config.profile, PerformanceProfile::Auto);
            if is_auto_active {
                ui.colored_label(
                    egui::Color32::from_rgb(100, 220, 120),
                    self.state.t("auto_status_active"),
                );
            } else {
                ui.colored_label(
                    egui::Color32::from_rgb(160, 160, 170),
                    self.state.t("auto_status_inactive"),
                );
            }
        });

        ui.separator();

        if ui.button(export_csv).clicked() {
            eprintln!("CSV dışa aktarım");
        }

        if ui.button(reset).clicked() {
            let _ = self.hardware.reset_gpu_clocks();
            let _ = self.hardware.set_power_limit(130.0);
        }
    }
}

impl eframe::App for GpuTunerApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if self.auto_refresh && self.last_tick.elapsed() >= std::time::Duration::from_millis(self.state.config.refresh_ms) {
            self.refresh_data();
            self.last_tick = std::time::Instant::now();
            ctx.request_repaint();

            // Otomatik mod: sıcaklığa göre güç ve GPU saati ayarla
            let is_auto_active = self.state.config.auto_mode
                || matches!(self.state.config.profile, PerformanceProfile::Auto);
            if is_auto_active {
                if let Ok(res) = self.hardware.auto_adjust(
                    self.state.config.auto_target_temp_c,
                    self.state.config.auto_adjust_clock,
                    self.state.config.auto_target_clock_mhz,
                ) {
                    if res.power_changed {
                        if let Some(w) = res.new_power_w {
                            let _ = self.hardware.set_power_limit(w);
                            self.state.config.power_limit_w = Some(w);
                        }
                    }
                    if res.clock_changed {
                        if let Some(mhz) = res.new_clock_mhz {
                            self.state.config.gpu_clock_mhz = Some(mhz);
                        }
                    }
                }
            }
        }

        egui::CentralPanel::default().show(ctx, |ui| {
            self.ui_top_bar(ui);
            self.ui_nav(ui);

            egui::ScrollArea::vertical().show(ui, |ui| {
                match self.state.page {
                    Page::Dashboard => self.ui_dashboard(ui),
                    Page::GpuMonitor => self.ui_gpu_monitor(ui),
                    Page::CpuMonitor => self.ui_cpu_monitor(ui),
                    Page::Profiles => self.ui_profiles(ui),
                    Page::GpuSettings => self.ui_gpu_settings(ui),
                    Page::Diagnosis => self.ui_diagnosis(ui),
                    Page::Hardware => self.ui_hardware(ui),
                    Page::Settings => self.ui_settings(ui),
                }
            });
        });
    }
}
