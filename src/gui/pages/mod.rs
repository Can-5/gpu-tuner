//! Arayüz sayfaları (tanımlamalar app.rs içinde).

use crate::hardware::models::{AppConfig, GpuSnapshot, PerformanceProfile, SystemSnapshot};

/// Sayfa numaraları.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Page {
    Dashboard,
    GpuMonitor,
    CpuMonitor,
    Profiles,
    GpuSettings,
    Diagnosis,
    Hardware,
    Settings,
}

impl Default for Page {
    fn default() -> Self {
        Page::Dashboard
    }
}

impl Page {
    pub fn title(&self, i18n: &crate::i18n::I18n) -> &'static str {
        match self {
            Page::Dashboard => "dashboard",
            Page::GpuMonitor => "gpu_monitor",
            Page::CpuMonitor => "cpu_monitor",
            Page::Profiles => "profiles",
            Page::GpuSettings => "gpu_settings",
            Page::Diagnosis => "diagnosis",
            Page::Hardware => "hardware",
            Page::Settings => "settings",
        }
    }

    pub fn all() -> Vec<Self> {
        vec![
            Page::Dashboard,
            Page::GpuMonitor,
            Page::CpuMonitor,
            Page::Profiles,
            Page::GpuSettings,
            Page::Diagnosis,
            Page::Hardware,
            Page::Settings,
        ]
    }
}

/// Uygulama durumu — sayfa navigasyonu ve veri.
pub struct AppState {
    pub page: Page,
    pub config: AppConfig,
    pub i18n: crate::i18n::I18n,
    pub gpu: GpuSnapshot,
    pub system: SystemSnapshot,
    pub diagnosis: crate::hardware::models::DiagnosisResult,
    pub profile_manager: crate::optimization::ProfileManager,
    pub security: crate::security::SecurityGuard,
}

impl AppState {
    pub fn new(config: AppConfig, i18n: crate::i18n::I18n) -> Self {
        Self {
            page: Page::Dashboard,
            config,
            i18n,
            gpu: GpuSnapshot::default(),
            system: SystemSnapshot::default(),
            diagnosis: crate::diagnosis::DiagnosisEngine::new()
                .diagnose(&GpuSnapshot::default(), &SystemSnapshot::default()),
            profile_manager: crate::optimization::ProfileManager::new(),
            security: crate::security::SecurityGuard::new(),
        }
    }

    pub fn t(&self, key: &'static str) -> String {
        self.i18n.t(key)
    }
}
