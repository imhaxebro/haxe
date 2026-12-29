<div align="center">

# HAXE

**100% offline, low-latency, anti-cheat friendly custom Windows 11 taskbar and desktop shell.**

[![Windows 11](https://img.shields.io/badge/Windows_11-x64-0078D4?style=flat-square&logo=windows11&logoColor=white)](https://github.com/imhaxebro/haxe/releases/latest)
[![Rust](https://img.shields.io/badge/Rust-1.90%2B-orange?style=flat-square&logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![100% Offline](https://img.shields.io/badge/Network-100%25_Offline-2ea44f?style=flat-square)](#english)
[![Anti-Cheat Safe](https://img.shields.io/badge/Anti--Cheat-Safe-6f42c1?style=flat-square)](#english)
[![License: GPL-3.0](https://img.shields.io/badge/License-GPL--3.0-blue?style=flat-square)](LICENSE)
[![Release](https://img.shields.io/github/v/release/imhaxebro/haxe?style=flat-square&color=7aa2f7)](https://github.com/imhaxebro/haxe/releases/latest)

[Screenshots](#screenshots) · [English](#english) · [Türkçe](#türkçe) · [Download `haxe.exe`](https://github.com/imhaxebro/haxe/releases/latest)

</div>

![HAXE Windows 11 Hybrid Taskbar](docs/bar.png)

---

<a id="screenshots"></a>
## Screenshots / Ekran Görüntüleri

### Hardware Telemetry — CPU, GPU & RAM

| Processor (GHz & °C) | GPU (VRAM, Power & Clock) | Memory Breakdown |
| :---: | :---: | :---: |
| ![CPU Telemetry](docs/cpu.png) | ![GPU Telemetry](docs/gpu.png) | ![Memory Telemetry](docs/memory.png) |

### Quick Settings & Opt-Out System Tray

| Quick Settings & Audio Mixer | Show on the Bar (Tray Toggles) |
| :---: | :---: |
| ![Quick Settings](docs/quick.png) | ![Tray Visibility Toggles](docs/tray.png) |

### Customization & 100% Offline Build

| Taskbar Layout & Appearance | Verified 100% Offline Build |
| :---: | :---: |
| ![Bar Settings](docs/settings-bar.png) | ![About HAXE](docs/settings-about.png) |

---

<a id="english"></a>
## English

HAXE is a native Rust desktop shell and taskbar for Windows 11 designed to combine the familiar Windows 11 layout with crisp, flush hardware telemetry, instant logon startup, and strict zero-network privacy.

### Features

- **100% Offline & Zero Network Footprint:** `WinHTTP` is removed at compile time (verified with `dumpbin /imports` — zero network DLL imports, zero open TCP/UDP sockets). Auto-updater, telemetry, weather, cloud calendars, GitHub API checks, and AI probing are completely removed.
- **Anti-Cheat Friendly:** Zero DLL injection, zero kernel drivers, and keyboard hooks (`win_key`, `alt_tab`, `media_keys`, `clips_key`) disabled by default.
- **Windows 11 Hybrid Flush Bar:** Full-width 48px translucent single bar with an adjustable background opacity slider, permanently pinned 4-pane blue Start button in the left corner, quick tools (Terminal / Task Manager / File Explorer), left-aligned running & pinned apps, pixel-sharp 16×16 system tray icons, 2-line clock & date, and a far-right Show Desktop corner sliver.
- **Real System-Wide Hardware Telemetry:**
  - **RAM:** Live percentage, GB used, and top memory consumers.
  - **CPU:** Live usage, real clock frequency (GHz), top processes, and temperature (ACPI, HWiNFO64 Shared Memory, or HWiNFO64 Gadget registry).
  - **GPU:** Live usage, system-wide VRAM usage, temperature, power draw, clock, and fan speed via DXGI / ADL2 / PDH.
- **Opt-Out System Tray Visibility:** Newly launched background tray apps appear directly on the bar by default and can be hidden individually from **Quick Settings → Show on the bar**.
- **Instant Startup:** Zero-delay Windows Task Scheduler (`\HAXE` LogonTrigger) startup instead of the slower `HKCU\...\Run` queue.

### Download & Run

Grab the prebuilt **`haxe.exe`** binary from the [Releases](https://github.com/imhaxebro/haxe/releases/latest) page and run it directly — no runtime or installer required.

### Build from Source

Requires Rust `1.90+` on Windows (MSVC toolchain):

```powershell
git clone https://github.com/imhaxebro/haxe.git
cd haxe
cargo build --release --bin haxe
.\target\release\haxe.exe
```

### Command-Line Options

| Option | Description |
| :--- | :--- |
| *(none)* | Start HAXE, or open Settings if already running |
| `--try` | Run beside the Windows taskbar without hiding it or taking keys |
| `--quit` | Quit the running instance and restore the Windows taskbar |
| `--restore` | Restore the Windows taskbar immediately |
| `--install` | Copy to `%LOCALAPPDATA%\Programs\HAXE\haxe.exe` with a Start Menu shortcut |
| `--uninstall` | Remove the installed copy and startup entry |
| `--version` | Print version information |

### Data & Privacy

All configuration and local data are stored solely in `%LOCALAPPDATA%\HAXE` (or the directory specified by `HAXE_HOME`). Nothing is ever sent over the network.

---

<a id="türkçe"></a>
## Türkçe

HAXE; Windows 11 için Rust ile geliştirilmiş, **%100 çevrimdışı (offline)**, düşük gecikmeli, anti-cheat uyumlu özel görev çubuğu ve masaüstü kabuğudur. Tanıdık Windows 11 düzenini tek parça akıcı donanım göstergeleri, anında açılış ve sıfır ağ erişimiyle birleştirir.

### Özellikler

- **%100 Çevrimdışı & Sıfır Ağ Erişimi:** `WinHTTP` derleme aşamasında tamamen çıkarılmıştır (`dumpbin /imports` ile sıfır ağ DLL'si ve çalışma anında sıfır TCP/UDP bağlantısı doğrulanmıştır). Otomatik güncelleyici, telemetri, hava durumu, bulut takvim, GitHub API ve AI taramaları tamamen kaldırılmıştır.
- **Anti-Cheat Uyumlu:** Sıfır DLL enjeksiyonu, sıfır kernel sürücüsü ve varsayılan olarak kapalı klavye kancaları (`win_key`, `alt_tab`, `media_keys`, `clips_key`).
- **Windows 11 Hibrit Tek Parça Çubuk:** Ayarlanabilir şeffaflığa sahip 48px tam genişlikte tek görev çubuğu, sol köşede sabit 4 parçalı mavi Başlat simgesi, hızlı araçlar (Terminal / Görev Yöneticisi / Dosya Gezgini), sola yaslı açık ve sabit uygulamalar, 1:1 piksel keskinliğinde 16×16 sistem tepsisi, 2 satırlı saat/tarih ve en sağda Masaüstünü Göster köşesi.
- **Gerçek Donanım Telemetrisi:**
  - **RAM:** Anlık kullanım yüzdesi, kullanılan GB miktarı ve en çok RAM kullanan uygulamalar.
  - **CPU:** Anlık kullanım, çalışma frekansı (GHz), en yoğun süreçler ve sıcaklık (ACPI, HWiNFO64 Shared Memory veya HWiNFO64 Gadget kayıt defteri desteği).
  - **GPU:** DXGI / ADL2 / PDH üzerinden anlık GPU kullanımı, sistem geneli VRAM kullanımı, sıcaklık, güç tüketimi, saat hızı ve fan bilgisi.
- **Opt-Out Sistem Tepsisi:** Yeni açılan arka plan uygulamaları çubukta otomatik olarak görünür; **Hızlı Ayarlar → Çubukta göster** panelinden tek tıkla gizlenip tekrar açılabilir.
- **Anında Açılış:** Yavaş çalışan kayıt defteri başlangıç kuyruğu yerine gecikmesiz Windows Görev Zamanlayıcı (`\HAXE` LogonTrigger) kullanır.

### İndirme ve Çalıştırma

Hazır derlenmiş **`haxe.exe`** dosyasını [Releases](https://github.com/imhaxebro/haxe/releases/latest) sayfasından indirip ek bir kurulum gerektirmeden doğrudan çalıştırabilirsiniz.

### Kaynak Koddan Derleme

Windows üzerinde Rust `1.90+` (MSVC araç takımı) gerektirir:

```powershell
git clone https://github.com/imhaxebro/haxe.git
cd haxe
cargo build --release --bin haxe
.\target\release\haxe.exe
```

### Komut Satırı Seçenekleri

| Seçenek | Açıklama |
| :--- | :--- |
| *(boş)* | HAXE'yi başlatır (zaten çalışıyorsa Ayarlar penceresini açar) |
| `--try` | Windows görev çubuğunu gizlemeden yan yana deneme modunda başlatır |
| `--quit` | Çalışan HAXE kopyasını kapatır ve Windows görev çubuğunu geri getirir |
| `--restore` | Windows görev çubuğunu anında geri yükler |
| `--install` | `%LOCALAPPDATA%\Programs\HAXE\haxe.exe` konumuna kurar ve Başlat menüsü kısayolu oluşturur |
| `--uninstall` | Kurulu kopyayı ve başlangıç kaydını temizler |
| `--version` | Sürüm bilgisini yazdırır |

### Veri ve Gizlilik

Tüm ayarlar ve yerel veriler yalnızca `%LOCALAPPDATA%\HAXE` klasöründe (veya `HAXE_HOME` ortam değişkeniyle belirtilen dizinde) saklanır. İnternete hiçbir veri gönderilmez.

---

### Credits & License / Teşekkür ve Lisans

HAXE is a 100% offline fork built upon the open-source foundation of [**fursonek/smooth**](https://github.com/fursonek/smooth) — much respect and gratitude to its original author and contributors.  
HAXE, açık kaynaklı [**fursonek/smooth**](https://github.com/fursonek/smooth) projesinin temeli üzerine %100 çevrimdışı olarak geliştirilmiş ve özelleştirilmiştir — orijinal geliştiricisine ve katkı sağlayanlara teşekkürler.

Licensed under **GPL-3.0-only** — see [LICENSE](LICENSE).
