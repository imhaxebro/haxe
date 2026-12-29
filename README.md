# HAXE

**100% offline, low-latency, anti-cheat friendly custom Windows 11 taskbar and desktop shell.**

[English](#english) · [Türkçe](#türkçe)

---

<a id="english"></a>
## English

HAXE is a native Rust desktop shell and taskbar for Windows 11 designed to combine the familiar Windows 11 layout with crisp, flush hardware telemetry, instant logon startup, and strict zero-network privacy.

### Features

- **100% Offline & Zero Network Footprint:** `WinHTTP` is removed at compile time (verified with `dumpbin /imports` — zero network DLL imports, zero open TCP/UDP sockets). Auto-updater, telemetry, weather, cloud calendars, GitHub API checks, and AI probing are completely removed.
- **Anti-Cheat Friendly:** Zero DLL injection, zero kernel drivers, and keyboard hooks (`win_key`, `alt_tab`, `media_keys`, `clips_key`) disabled by default.
- **Windows 11 Hybrid Flush Bar:** Full-width 48px translucent single bar with an adjustable background opacity slider, permanently pinned 4-pane blue Start button in the left corner, quick tools (Terminal / Task Manager / File Explorer), left-aligned running & pinned apps, pixel-sharp 16×16 system tray icons, 2-line clock & date, and a far-right Show Desktop corner sliver.
- **Real System-Wide Hardware Telemetry:**
  - **RAM:** Live percentage and GB used.
  - **CPU:** Live usage, real clock frequency (GHz), and temperature (ACPI, HWiNFO64 Shared Memory, or HWiNFO64 Gadget registry).
  - **GPU:** Live usage, system-wide VRAM usage, and temperature via DXGI / ADL2 / PDH.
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
  - **RAM:** Anlık kullanım yüzdesi ve kullanılan GB miktarı.
  - **CPU:** Anlık kullanım, çalışma frekansı (GHz) ve sıcaklık (ACPI, HWiNFO64 Shared Memory veya HWiNFO64 Gadget kayıt defteri desteği).
  - **GPU:** DXGI / ADL2 / PDH üzerinden anlık GPU kullanımı, sistem geneli VRAM kullanımı ve sıcaklık.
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
