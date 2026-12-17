**English** · [Türkçe](#türkçe)

# Veyra · User guide

[English overview](./Readme.md) · [Türkçe tanıtım](./README.tr.md)

Open Veyra from a writable folder. Choose **English** or **Türkçe** in the sidebar. Veyra remembers your choice, but Windows commands may still print output in the system language.

1. For a read-only check, keep the default disk and security reports. For other tasks, right-click the executable and select **Run as administrator**.
2. Pick individual tasks or a preset, read the plan and confirm only the changes you want.
3. Check each result in the log. Cancellation stops pending work, not the current command. Review logs in `Bakim` for personal paths, network details and hosts entries before sharing anything.

Back up files first. Emptying the Recycle Bin and deleting crash dumps can permanently remove data. WinGet accepts agreements, DNS changes affect the first active adapter, and offline Defender scans can restart Windows.

Close browsers yourself: Veyra does not force them to quit. User cleanup targets the local profile’s Temp folder. After Windows Update cleanup, Veyra tries to restart services that were running before cleanup. Other programs can affect the reported disk space change.

See the [build instructions and MIT license summary](./Readme.md). The legacy BAT script is not required.

---

## Türkçe

# Veyra · Sistem Bakım Asistanı

Windows x64 için Rust masaüstü uygulaması. [Eski BAT](./Sistem_Bakim_Asistani.bat) referans olarak korunur; uygulama onu çalıştırmaz.

## Kullanım

Sol menüden **Türkçe** veya **English** seçin. Dil tercihi kullanıcı profilinde saklanır. Windows komutlarının teknik çıktıları kendi dilinde kalabilir.

1. Veyra.exe dosyasını yazılabilir bir klasörden açın. Varsayılan plan yalnızca disk alanı ile güvenlik durumunu raporlar. Diğer adımlar için sağ tıklayıp **Yönetici olarak çalıştır** seçin.
2. Tek tek işlemleri veya bir hazır planı seçin. **Planı incele** ekranında açıklamaları okuyup **Onayla ve başlat** düğmesini kullanın.
3. Sonuçları işlem günlüğünden takip edin. İptal, çalışan sistem komutunu zorla kesmez; kalan adımları durdurur. Günlükler uygulamanın yanındaki Bakim klasöründe tutulur. Ağ, hosts ve sistem bilgileri içerebilir; paylaşmadan önce inceleyin.

**Tüm adımlar** rutin öneri değildir. Geçici dosyalar, tanılama dökümleri ve Geri Dönüşüm Kutusu kalıcı olarak silinebilir. Geri yükleme noktası kişisel dosya yedeği değildir. Seçilmişse ve yeni nokta oluşturulamaz ve son 24 saatten bir nokta doğrulanamazsa plan durur. WinGet adımı paket ve kaynak sözleşmelerini kabul eder. DNS adımı ilk etkin bağdaştırıcıyı değiştirir. Çevrimdışı Defender taraması yeniden başlatabilir.

BAT sürümünden farklı olarak açık tarayıcılar zorla kapatılmaz. Kullanıcı geçici dizini için yerel profilin Temp klasörü kullanılır. Windows Update temizliğinde önceden çalışan hizmetleri yeniden başlatma denenir. Disk alanı değişimi, arka plandaki diğer işlemleri de içerir.

## Kaynak ve derleme

- [Arayüz](./src/main.rs) · [Bakım motoru](./src/engine.rs) · [Bağımlılıklar](./Cargo.toml)
- Windows x64, Rust stable ve uyumlu bağlayıcı ile: `cargo test --locked --release`, ardından `cargo build --locked --release`. Standart MSVC kurulumunda Visual Studio C++ Build Tools gerekir.
- Sistem işlemleri Windows PowerShell ve yerleşik araçları kullanır. WinGet ve Defender ilgili adımlar için gereklidir.
- Veyra by chronosz · [MIT](./LICENSE). eframe/egui ve diğer üçüncü taraf bileşenlerin kendi lisansları geçerlidir.
