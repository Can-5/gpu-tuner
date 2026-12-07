Name:           gpu-tuner
Version:        0.1.0
Release:        1%{?dist}
Summary:        GPU Tuner - Fedora Sürümü: NVIDIA dizüstü GPU izleme, teşhis ve güvenli optimizasyon

License:        MIT
URL:            https://github.com/ilkaycan/gpu-tuner
Source0:        %{name}-%{version}.tar.gz

BuildRequires:  rust cargo
BuildRequires:  gcc
BuildRequires:  libnvidia-ml-devel
BuildRequires:  desktop-file-utils

Requires:       libnvidia-ml.so.1()(64bit)
Requires:       nvidia-driver

%description
GPU Tuner, NVIDIA dizüstü bilgisayar GPU'larını (özellikle RTX 3060 Laptop)
izlemek, teşhis etmek ve güvenli şekilde optimize etmek için yerel bir Linux
masaüstü uygulamasıdır.

Rust ve egui/eframe ile yazılmış, NVIDIA NVML aracılığıyla GPU sensör verilerini
okur. CPU/sistem izleme için Linux sysfs kullanır. Karanlık tema, gerçek zamanlı
gösterge paneli, darboğaz teşhisi, performans profilleri ve güvenli optimizasyon
özellikleri sunar.

%prep
%autosetup

%build
cargo build --release

%install
install -m 0755 -d %{buildroot}%{_bindir}
install -m 0755 target/release/gpu-tuner %{buildroot}%{_bindir}/

install -m 0755 -d %{buildroot}%{_datadir}/applications
install -m 0644 gpu-tuner.desktop %{buildroot}%{_datadir}/applications/

install -m 0755 -d %{buildroot}%{_sysconfdir}/gpu-tuner
install -m 0644 %{_defaultdocdir}/%{name}/settings.toml %{buildroot}%{_sysconfdir}/gpu-tuner/ 2>/dev/null || :

%check
desktop-file-validate %{buildroot}%{_datadir}/applications/gpu-tuner.desktop

%files
%{_bindir}/gpu-tuner
%{_datadir}/applications/gpu-tuner.desktop

%changelog
* Mon Dec 07 2026 ilkaycan <ilkaycan@example.com> - 0.1.0-1
- İlk sürüm
