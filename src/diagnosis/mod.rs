//! GPU Teşhis Motoru.
//! Donanım verilerini analiz eder ve performans darboğazlarını tespit eder.

use crate::hardware::models::*;

/// Teşhis motoru.
pub struct DiagnosisEngine;

impl DiagnosisEngine {
    pub fn new() -> Self {
        Self
    }

    /// GPU ve sistem anlık görüntülerini analiz eder.
    pub fn diagnose(&self, gpu: &GpuSnapshot, sys: &SystemSnapshot) -> DiagnosisResult {
        let mut messages = Vec::new();
        let mut recommendations = Vec::new();

        let mut gpu_bottleneck = false;
        let mut cpu_bottleneck = false;
        let mut thermal_throttling = false;
        let mut power_limit_throttling = false;
        let mut voltage_limited = false;
        let mut hybrid_graphics_detected = false;

        // --- Termal kısıtlama kontrolü ---
        if let Some(temp) = gpu.temperature_c {
            if temp >= 83 {
                thermal_throttling = true;
                messages.push(format!(
                    "GPU sıcaklığı yüksek: {} °C (eşik: 83 °C). Termal kısıtlama aktif olabilir.",
                    temp
                ));
                recommendations.push(
                    "GPU sıcaklığını düşürmek için fan hızını artırın veya güç sınırını azaltın."
                        .to_string(),
                );
            } else if temp >= 75 {
                messages.push(format!(
                    "GPU sıcaklığı yakın sınır: {} °C. İzleyin.",
                    temp
                ));
            }
        }

        if let Some(hotspot) = gpu.temperature_hotspot_c {
            if hotspot >= 90 {
                thermal_throttling = true;
                messages.push(format!(
                    "GPU hotspot sıcaklığı yüksek: {} °C.", hotspot
                ));
                recommendations.push("Hotspot sıcaklığı yüksek, termal pencereyi kontrol edin.".to_string());
            }
        }

        // --- Güç limiti kısıtlama kontrolü ---
        if let (Some(draw), Some(limit)) = (gpu.power_draw_w, gpu.power_limit_w) {
            if draw >= limit * 0.98 && gpu.utilization_gpu_percent.unwrap_or(0) > 80 {
                power_limit_throttling = true;
                messages.push(format!(
                    "Güç sınırına yaklaşılıyor: {:.1} W / {:.1} W. GPU güclü kısıtlanıyor olabilir.",
                    draw, limit
                ));
                recommendations.push(
                    "Güç sınırını artırmayı düşünün (donanım destekliyorsa).".to_string(),
                );
            } else if draw < limit * 0.5 && gpu.utilization_gpu_percent.unwrap_or(0) > 90 {
                messages.push(format!(
                    "GPU %90 üzeri kullanımda ancak güç düşük: {:.1} W / {:.1} W. Güç bütçesi kullanılmıyor.",
                    draw, limit
                ));
                recommendations.push(
                    "GPU tam güç bütçesini kullanmıyor. Güç sınırını artırın veya प्रदर्शन profilini kontrol edin."
                        .to_string(),
                );
            }
        }

        // --- GPU kullanım darboğazı ---
        if let Some(gpu_util) = gpu.utilization_gpu_percent {
            if gpu_util > 95 {
                gpu_bottleneck = true;
                messages.push(format!(
                    "GPU kullanımı %{} - GPU darboğazı olabilir.",
                    gpu_util
                ));
                recommendations.push("GPU kendi limitine ulaştı. Saat hızını veya güç sınırını artırın.".to_string());
            }
        }

        // --- CPU darboğazı ---
        if let Some(cpu_util) = sys.cpu_usage_percent {
            if cpu_util > 90.0 && gpu.utilization_gpu_percent.unwrap_or(0) < 70 {
                cpu_bottleneck = true;
                messages.push(format!(
                    "CPU kullanımı %{:.1} ancak GPU düşük - CPU darboğazı olabilir.",
                    cpu_util
                ));
                recommendations.push(
                    "CPU darboğazı tespit edildi. İşlemciyi veya çözünürlüğü düşürün.".to_string(),
                );
            }
        }

        // --- Güç adaptörü durumu ---
        if let Some(ac_online) = sys.ac_adapter_online {
            if !ac_online {
                messages.push(
                    "AC adaptörü bağlı değil. Pil modunda performans kısıtlanabilir."
                        .to_string(),
                );
                recommendations.push(
                    "En iyi performans için AC adaptörünü bağlayın.".to_string(),
                );
            }
        }

        // --- VRAM durumu ---
        if let (Some(used), Some(total)) = (gpu.vram_used_mb, gpu.vram_total_mb) {
            let ratio = used as f32 / total as f32;
            if ratio > 0.9 {
                messages.push(format!(
                    "VRAM neredeyse dolu: {} MB / {} MB.", used, total
                ));
                recommendations.push("VRAM dolu, kalite ayarlarını düşürün.".to_string());
            }
        }

        // --- Sistem RAM ---
        if sys.ram_total_mb > 0 {
            let ram_ratio = sys.ram_used_mb as f32 / sys.ram_total_mb as f32;
            if ram_ratio > 0.9 {
                messages.push(format!(
                    "Sistem RAM'i neredeyse dolu: {} MB / {} MB.",
                    sys.ram_used_mb, sys.ram_total_mb
                ));
                recommendations.push("RAM yetersiz, uygulamaları kapatın.".to_string());
            }
        }

        // --- Hotspot / térmal throttling reason ---
        if thermal_throttling || power_limit_throttling {
            recommendations.push(
                "Performans kısıtlaması tespit edildi. Güç limitini artırmak veya soğutmayı iyileştirin."
                    .to_string(),
            );
        }

        // Eğer düşük güç tüketimi ve yüksek kullanım varsa
        if let (Some(draw), Some(limit), Some(util)) =
            (gpu.power_draw_w, gpu.power_limit_w, gpu.utilization_gpu_percent)
        {
            if util > 80 && draw < limit * 0.6 {
                messages.push(
                    "GPU yüksek kullanımda ancak güç sınırının sadece %60'ını kullanıyor."
                        .to_string(),
                );
                recommendations.push(
                    "Güç bütçesi tam kullanılmıyor. Güç sınırını artırabilirsiniz.".to_string(),
                );
            }
        }

        if messages.is_empty() {
            messages.push("Herhangi bir önemli darboğaz tespit edilmedi.".to_string());
            recommendations.push("Sistem-normal çalışıyor.".to_string());
        }

        DiagnosisResult {
            gpu_bottleneck,
            cpu_bottleneck,
            thermal_throttling,
            power_limit_throttling,
            voltage_limited,
            hybrid_graphics_detected,
            ac_adapter_online: sys.ac_adapter_online,
            messages,
            recommendations,
        }
    }
}
