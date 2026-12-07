# GPU Tuner – Fedora Sürümü

NVIDIA dizüstü bilgisayar GPU'larını izlemek, teşhis etmek ve güvenli şekilde optimize etmek için yerel bir Linux masaüstü uygulaması.

## Donanım Hedefi

| Özellik | Değer |
|---------|-------|
| Dizüstü bilgisayar | Monster Tulpar T7 V20.3 |
| GPU | NVIDIA GeForce RTX 3060 Laptop GPU |
| Maksimum GPU güç limiti | 130 W |
| İşlemci | Intel Core i7-10750H |
| RAM | 16 GB |
| Güç adaptörü | FSP Group FSP180-AJBN3, 180 W |
| İşletim sistemi | Fedora Linux KDE (Wayland/X11) |
| Grafik sürücüsü | NVIDIA özel sürücüsü |

## Teknoloji Yığını

- **Dil:** Rust 1.100+
- **Arayüz:** egui / eframe (yerel Linux masaüstü GUI)
- **GPU izleme:** NVIDIA NVML (libnvidia-ml.so üzerinden FFI)
- **Sistem izleme:** Linux sysfs (/sys/class/thermal, /proc/stat, /proc/meminfo)
- **Yapılandırma:** TOML
- **Derleme:** Cargo

## Özellikler

### 1. Ana Gösterge Paneli
- GPU sıcaklığı, hotspot sıcaklığı
- GPU kullanım yüzdesi, güç tüketimi, izin verilen maksimum güç
- GPU çekirdek ve bellek frekansı
- VRAM kullanımı, fan hızı (destekleniyorsa)
- CPU sıcaklığı, kullanımı, güç tüketimi
- Sistem RAM kullanımı
- Termal ve güç kısıtlama durumu
- Gerçek zamanlı güncelleme (1 saniye)

### 2. GPU Teşhis Motoru
- GPU kullanım darboğazları
- CPU darboğazları
- Termal kısıtlama
- Güç limiti kısıtlaması
- NVIDIA performans durumları
- AC adaptörü ve güç yönetimi durumu
- GPU'nun neden maksimum güce ulaşmadığının açıklaması

### 3. Performans Profilleri
- **Dengeli:** Güvenli varsayılan ayarlar (%75 güç)
- **Performans:** Üretici sınırları içinde maksimum kararlı performans (%95 güç)
- **Özel:** Kullanıcı tanımlı güç limiti

### 4. Güvenlik Sistemi
- Üretici destekli güç limitleri aşılmaz
- Belgelenmemiş BIOS değişikliği yapılmaz
- GPU voltajı otomatik olarak değiştirilmez
- Kullanıcı onayı gerekli
- Tek tuşla fabrika ayarına dönme
- Kararsız ayar algılanırsa önceki profile geri dön

### 5. Fedora Entegrasyonu
- Fedora KDE desteği
- Wayland ve X11 uyumlu
- RPM paketleme
- Masaüstü başlatıcısı (.desktop)
- Sistem tepsisi entegrasyonu

## Kurulum

### Kaynak ile derleme

```bash
# Bağımlılıkları yükle (Fedora)
sudo dnf install rust cargo gcc libnvidia-ml-devel

# Klasöre gir
cd gpu-tuner

# Derle
cargo build --release

# Çalıştır
./target/release/gpu-tuner
```

### RPM paketi

```bash
# Spec dosyasından RPM oluştur
rpmbuild -ba packaging/gpu-tuner.spec

# Kur
sudo dnf install ./rpmbuild/RPMS/x86_64/gpu-tuner-0.1.0-1.fc45.x86_64.rpm
```

## Kullanım

```bash
# Uygulamayı başlat
gpu-tuner

# Root ile (power boost / overclock için gerekli)
sudo gpu-tuner
```

## Arayüz Sayfaları

1. **Ana Gösterge Paneli** – Tüm metriklerin özeti
2. **GPU İzleme** – Detaylı GPU sensör verileri
3. **CPU İzleme** – CPU sıcaklığı, kullanımı, RAM
4. **Performans Profilleri** – Dengeli / Performans / Özel
5. **GPU Ayarları** – Güç limiti, power boost, overclock
6. **Darboğaz Teşhisi** – Tespit edilen sorunlar ve öneriler
7. **Donanım Bilgileri** – Tam donanım özeti
8. **Ayarlar** – Dil, tema, sıcaklık uyarısı

## Güvenlik Uyarısı

Overclock ve power boost işlemleri donanıma zarar verebilir:
- Yüksek güç ve saat hızı sıcaklığı artırır
- Dizüstü GPU'ların termal sınırları daha dimiktir
- 80°C üzeri sıcaklık tehlikelidir
- Garanti dışına çıkabilir
- Her zaman sıcaklığı izleyin

## Lisans

MIT
