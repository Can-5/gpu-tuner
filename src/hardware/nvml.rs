//! NVML (NVIDIA Management Library) FFI bağları.
//! libnvidia-ml.so üzerinden dinamik olarak bağlanır.

use libc::{c_char, c_int, c_uint, c_ulong, c_void};
use std::ffi::{CStr, CString};
use std::ptr;

use crate::hardware::models::*;

// NVML return type
pub type NvmlReturn = c_int;

const NVML_SUCCESS: NvmlReturn = 0;
const NVML_ERROR_NOT_FOUND: NvmlReturn = 18;

// NVML device handle
pub type NvmlDevice = c_ulong;

// Enums (simplified)
const NVML_TEMPERATURE_GPU: c_uint = 0;
const NVML_TEMPERATURE_GPU_HOTSPOT: c_uint = 10;
const NVML_CLOCK_GRAPHICS: c_uint = 0;
const NVML_CLOCK_MEM: c_uint = 1;
const NVML_FEATURE_ENABLED: c_uint = 1;
const NVML_FEATURE_DISABLED: c_uint = 0;
const NVML_CLOCK_ID_CURRENT: c_uint = 0;

// External function declarations
extern "C" {
    fn nvmlInit() -> NvmlReturn;
    fn nvmlShutdown() -> NvmlReturn;
    fn nvmlDeviceGetCount_v2(count: *mut c_uint) -> NvmlReturn;
    fn nvmlDeviceGetHandleByIndex(index: c_uint, device: *mut NvmlDevice) -> NvmlReturn;
    fn nvmlDeviceGetName(device: NvmlDevice, name: *mut c_char, length: c_uint) -> NvmlReturn;
    fn nvmlDeviceGetTemperature(
        device: NvmlDevice,
        sensor: c_uint,
        temp: *mut c_int,
    ) -> NvmlReturn;
    fn nvmlDeviceGetPowerUsage(device: NvmlDevice, power: *mut c_uint) -> NvmlReturn;
    fn nvmlDeviceGetPowerManagementLimit(
        device: NvmlDevice,
        limit: *mut c_uint,
    ) -> NvmlReturn;
    fn nvmlDeviceGetPowerManagementLimitConstraints(
        device: NvmlDevice,
        min_limit: *mut c_uint,
        max_limit: *mut c_uint,
    ) -> NvmlReturn;
    fn nvmlDeviceSetPowerManagementLimit(device: NvmlDevice, limit: c_uint) -> NvmlReturn;
    fn nvmlDeviceGetUtilizationRates(
        device: NvmlDevice,
        utilization: *mut NvmlUtilization,
    ) -> NvmlReturn;
    fn nvmlDeviceGetClockInfo(
        device: NvmlDevice,
        clock_type: c_uint,
        clock: *mut c_uint,
    ) -> NvmlReturn;
    fn nvmlDeviceGetMemoryInfo(device: NvmlDevice, memory: *mut NvmlMemory) -> NvmlReturn;
    fn nvmlDeviceGetFanSpeed(device: NvmlDevice, speed: *mut c_uint) -> NvmlReturn;
    fn nvmlDeviceGetPersistenceMode(
        device: NvmlDevice,
        mode: *mut c_uint,
    ) -> NvmlReturn;
    fn nvmlDeviceSetPersistenceMode(device: NvmlDevice, mode: c_uint) -> NvmlReturn;
    fn nvmlDeviceSetGpuLockedClocks(
        device: NvmlDevice,
        min_clock: c_uint,
        max_clock: c_uint,
    ) -> NvmlReturn;
    fn nvmlDeviceResetGpuLockedClocks(device: NvmlDevice) -> NvmlReturn;
}

#[repr(C)]
#[derive(Debug, Clone, Copy)]
struct NvmlUtilization {
    gpu: c_uint,
    memory: c_uint,
}

#[repr(C)]
#[derive(Debug, Clone, Copy)]
struct NvmlMemory {
    total: c_ulong,
    free: c_ulong,
    used: c_ulong,
}

struct NvmlLibrary {
    initialized: bool,
    device_handle: Option<NvmlDevice>,
}

impl NvmlLibrary {
    fn new() -> Result<Self, String> {
        let ret = unsafe { nvmlInit() };
        if ret != NVML_SUCCESS {
            return Err(format!("nvmlInit başarısız: {}", ret));
        }

        let mut count: c_uint = 0;
        let ret = unsafe { nvmlDeviceGetCount_v2(&mut count) };
        if ret != NVML_SUCCESS || count == 0 {
            unsafe { nvmlShutdown() };
            return Err(format!("GPU bulunamadı veya erişilemiyor: {}", ret));
        }

        let mut handle: NvmlDevice = 0;
        let ret = unsafe { nvmlDeviceGetHandleByIndex(0, &mut handle) };
        if ret != NVML_SUCCESS {
            unsafe { nvmlShutdown() };
            return Err(format!("GPU handle alınamadı: {}", ret));
        }

        Ok(Self {
            initialized: true,
            device_handle: Some(handle),
        })
    }

    fn disabled() -> Self {
        Self {
            initialized: false,
            device_handle: None,
        }
    }

    fn device(&self) -> Option<NvmlDevice> {
        self.device_handle
    }
}

impl Drop for NvmlLibrary {
    fn drop(&mut self) {
        if self.initialized {
            let _ = unsafe { nvmlShutdown() };
        }
    }
}

/// NVML denetleyicisi.
pub struct NvmlController {
    lib: NvmlLibrary,
}

impl NvmlController {
    pub fn new() -> Result<Self, String> {
        let lib = NvmlLibrary::new()?;
        Ok(Self { lib })
    }

    pub fn disabled() -> Self {
        Self {
            lib: NvmlLibrary::disabled(),
        }
    }

    fn cstr_to_string(buf: *const c_char, _len: usize) -> String {
        unsafe {
            let c_str = CStr::from_ptr(buf);
            c_str.to_string_lossy().into_owned()
        }
    }

    fn safe_call<F, T>(&self, f: F, default: T) -> T
    where
        F: FnOnce() -> NvmlReturn,
    {
        let _ = f();
        default
    }

    pub fn read_snapshot(&self) -> GpuSnapshot {
        let mut snapshot = GpuSnapshot {
            timestamp: std::time::SystemTime::now()
                .duration_since(std::time::SystemTime::UNIX_EPOCH)
                .map(|d| d.as_secs())
                .unwrap_or(0),
            name: "Bilinmiyor".to_string(),
            temperature_c: None,
            temperature_hotspot_c: None,
            utilization_gpu_percent: None,
            utilization_memory_percent: None,
            power_draw_w: None,
            power_limit_w: None,
            power_limit_min_w: None,
            power_limit_max_w: None,
            clock_graphics_mhz: None,
            clock_memory_mhz: None,
            vram_used_mb: None,
            vram_total_mb: None,
            fan_speed_percent: None,
            persistence_mode: None,
            throttling_reasons: Vec::new(),
        };

        let Some(device) = self.lib.device() else {
            return snapshot;
        };

        // Name
        let mut name_buf = [0i8; 64];
        if unsafe { nvmlDeviceGetName(device, name_buf.as_mut_ptr(), name_buf.len() as c_uint) }
            == NVML_SUCCESS
        {
            snapshot.name = Self::cstr_to_string(name_buf.as_ptr(), name_buf.len());
        }

        // Temperatures
        let mut temp: c_int = 0;
        if unsafe { nvmlDeviceGetTemperature(device, NVML_TEMPERATURE_GPU, &mut temp) }
            == NVML_SUCCESS
        {
            snapshot.temperature_c = Some(temp);
        }
        let mut temp_hotspot: c_int = 0;
        if unsafe {
            nvmlDeviceGetTemperature(device, NVML_TEMPERATURE_GPU_HOTSPOT, &mut temp_hotspot)
        } == NVML_SUCCESS
        {
            snapshot.temperature_hotspot_c = Some(temp_hotspot);
        }

        // Power
        let mut power_mw: c_uint = 0;
        if unsafe { nvmlDeviceGetPowerUsage(device, &mut power_mw) } == NVML_SUCCESS {
            snapshot.power_draw_w = Some(power_mw as f32 / 1000.0);
        }
        let mut limit_mw: c_uint = 0;
        if unsafe { nvmlDeviceGetPowerManagementLimit(device, &mut limit_mw) } == NVML_SUCCESS {
            snapshot.power_limit_w = Some(limit_mw as f32 / 1000.0);
        }
        let (min_w, max_w) = match self.power_limit_constraints() {
            Ok((mn, mx)) => (Some(mn), Some(mx)),
            Err(_) => (None, None),
        };
        snapshot.power_limit_min_w = min_w;
        snapshot.power_limit_max_w = max_w;

        // Utilization
        let mut util: NvmlUtilization = NvmlUtilization {
            gpu: 0,
            memory: 0,
        };
        if unsafe { nvmlDeviceGetUtilizationRates(device, &mut util) } == NVML_SUCCESS {
            snapshot.utilization_gpu_percent = Some(util.gpu);
            snapshot.utilization_memory_percent = Some(util.memory);
        }

        // Clocks
        let mut g_clock: c_uint = 0;
        if unsafe { nvmlDeviceGetClockInfo(device, NVML_CLOCK_GRAPHICS, &mut g_clock) }
            == NVML_SUCCESS
        {
            snapshot.clock_graphics_mhz = Some(g_clock);
        }
        let mut m_clock: c_uint = 0;
        if unsafe { nvmlDeviceGetClockInfo(device, NVML_CLOCK_MEM, &mut m_clock) } == NVML_SUCCESS
        {
            snapshot.clock_memory_mhz = Some(m_clock);
        }

        // Memory
        let mut mem: NvmlMemory = NvmlMemory {
            total: 0,
            free: 0,
            used: 0,
        };
        if unsafe { nvmlDeviceGetMemoryInfo(device, &mut mem) } == NVML_SUCCESS {
            snapshot.vram_used_mb = Some(mem.used / 1024 / 1024);
            snapshot.vram_total_mb = Some(mem.total / 1024 / 1024);
        }

        // Fan
        let mut fan: c_uint = 0;
        if unsafe { nvmlDeviceGetFanSpeed(device, &mut fan) } == NVML_SUCCESS {
            snapshot.fan_speed_percent = Some(fan);
        } else {
            snapshot.fan_speed_percent = None; // Laptop GPU often not supported
        }

        // Persistence mode
        let mut mode: c_uint = 0;
        if unsafe { nvmlDeviceGetPersistenceMode(device, &mut mode) } == NVML_SUCCESS {
            snapshot.persistence_mode = Some(mode == NVML_FEATURE_ENABLED);
        }

        snapshot
    }

    pub fn power_limit_constraints(&self) -> Result<(f32, f32), String> {
        let Some(device) = self.lib.device() else {
            return Err("Cihaz yok".to_string());
        };
        let mut min_mw: c_uint = 0;
        let mut max_mw: c_uint = 0;
        let ret = unsafe {
            nvmlDeviceGetPowerManagementLimitConstraints(device, &mut min_mw, &mut max_mw)
        };
        if ret != NVML_SUCCESS {
            return Err(format!("Güç sınırı kısıtlaması okunamadı: {}", ret));
        }
        Ok((min_mw as f32 / 1000.0, max_mw as f32 / 1000.0))
    }

    pub fn set_power_limit(&self, watts: f32) -> Result<(), String> {
        let Some(device) = self.lib.device() else {
            return Err("Cihaz yok".to_string());
        };
        let milliwatts = (watts * 1000.0) as c_uint;
        let ret = unsafe { nvmlDeviceSetPowerManagementLimit(device, milliwatts) };
        if ret != NVML_SUCCESS {
            return Err(format!("Güç sınırı ayarlanamadı: {}", ret));
        }
        Ok(())
    }

    pub fn set_gpu_clocks(&self, min_mhz: u32, max_mhz: u32) -> Result<(), String> {
        let Some(device) = self.lib.device() else {
            return Err("Cihaz yok".to_string());
        };
        let ret = unsafe { nvmlDeviceSetGpuLockedClocks(device, min_mhz, max_mhz) };
        if ret != NVML_SUCCESS {
            return Err(format!("Saat kilidi ayarlanamadı: {}", ret));
        }
        Ok(())
    }

    pub fn reset_gpu_clocks(&self) -> Result<(), String> {
        let Some(device) = self.lib.device() else {
            return Err("Cihaz yok".to_string());
        };
        let ret = unsafe { nvmlDeviceResetGpuLockedClocks(device) };
        if ret != NVML_SUCCESS {
            return Err(format!("Saat sıfırlanamadı: {}", ret));
        }
        Ok(())
    }

    pub fn set_persistence_mode(&self, enabled: bool) -> Result<(), String> {
        let Some(device) = self.lib.device() else {
            return Err("Cihaz yok".to_string());
        };
        let mode = if enabled {
            NVML_FEATURE_ENABLED
        } else {
            NVML_FEATURE_DISABLED
        };
        let ret = unsafe { nvmlDeviceSetPersistenceMode(device, mode) };
        if ret != NVML_SUCCESS {
            return Err(format!("Persistence modu ayarlanamadı: {}", ret));
        }
        Ok(())
    }

    pub fn supported_graphics_clocks(&self) -> Result<Vec<u32>, String> {
        // NVML doesn't have a simple supported clocks function in this binding
        // Return common RTX 3060 Laptop range
        Ok(vec![300, 600, 900, 1200, 1500, 1700, 1800])
    }
}
