# HAXE

Windows 11 için **%100 çevrimdışı (offline)**, düşük gecikmeli, anti-cheat uyumlu özel görev çubuğu ve masaüstü kabuğu.

## Özellikler

- **%100 Çevrimdışı & Sıfır Ağ İsteği:** `WinHTTP` derleme aşamasında tamamen çıkarılmıştır (`dumpbin /imports` ile sıfır ağ DLL'si doğrulanmıştır). Otomatik güncelleyici, telemetri, hava durumu, bulut/GitHub/AI bağlantıları devre dışıdır.
- **Anti-Cheat Güvenli:** Sıfır DLL enjeksiyonu, sıfır kernel sürücüsü, varsayılan olarak kapalı klavye kancaları (`win_key`, `alt_tab`, `media_keys`, `clips_key`).
- **Windows 11 Hibrit Tasarım:** Tam genişlikte 48px tek parça yarı saydam görev çubuğu (ayarlanabilir şeffaflık), sol köşede sabit 4 parçalı mavi Başlat simgesi, hızlı araçlar, sola yaslı açık/sabit uygulamalar, piksel keskinliğinde 16×16 sistem tepsisi, 2 satırlı saat/tarih ve en sağda Masaüstünü Göster köşesi.
- **Gerçek Donanım Telemetrisi:** RAM kullanımı, CPU kullanımı + canlı frekans/sıcaklık (ACPI / HWiNFO64 Shared Memory & Gadget) ve GPU kullanımı + sistem geneli VRAM/sıcaklık (DXGI / ADL2 / PDH).
- **Anında Açılış:** Gecikmesiz Windows Görev Zamanlayıcı (`\HAXE` LogonTrigger) entegrasyonu.
- **Opt-Out Sistem Tepsisi:** Yeni açılan arka plan uygulamaları çubukta otomatik görünür ve Hızlı Ayarlar → Çubukta göster panelinden tek tıkla gizlenebilir.

## Derleme ve Çalıştırma

```powershell
cargo build --release --bin haxe
.\target\release\haxe.exe
```

### Komut Satırı Seçenekleri

- `haxe.exe` — HAXE'yi başlatır (zaten çalışıyorsa Ayarlar penceresini açar)
- `haxe.exe --try` — Windows görev çubuğunu gizlemeden yan yana test modunda başlatır
- `haxe.exe --quit` — Çalışan HAXE kopyasını kapatır ve Windows görev çubuğunu geri getirir
- `haxe.exe --restore` — Windows görev çubuğunu geri yükler
- `haxe.exe --install` — `%LOCALAPPDATA%\Programs\HAXE\haxe.exe` konumuna kurar ve Başlat menüsü kısayolu oluşturur
- `haxe.exe --uninstall` — Kurulu kopyayı ve başlangıç kaydını temizler
- `haxe.exe --version` — Sürüm bilgisini yazar

## Ayarlar ve Veri Konumu

Tüm yapılandırma ve yerel veriler yalnızca `%LOCALAPPDATA%\HAXE` klasöründe tutulur (`HAXE_HOME` ortam değişkeni ile taşınabilir klasör belirtilebilir).

## Lisans

GPL-3.0-only (bkz. [LICENSE](LICENSE)).
