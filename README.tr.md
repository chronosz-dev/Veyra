[English](./Readme.md) · **Türkçe**

# Veyra · Windows Sistem Bakım Asistanı

**by chronosz** · Windows x64 · Rust · Türkçe / English · [MIT](./LICENSE)

Veyra, Windows bakım işlemlerini tek bir masaüstü arayüzünde toplar. Örneğin, diskte ne kadar yer kaldığını görmek ve Defender durumunu okumak için temizlik yapmanız gerekmez. Varsayılan plan yalnızca bu iki raporu çalıştırır.

[İlk kullanım](./Veyra.md) · [Güvenlik bildirimi](./SECURITY.md) · [Katkı rehberi](./CONTRIBUTING.md)

## İlk çalıştırma

1. Depoyu ZIP olarak indirdiyseniz önce tamamını çıkarın. Ana klasördeki [Veyra.exe](./Veyra.exe) dosyasını çift tıklayarak açın. Kurulum veya Rust gerekmez. Günlükler için klasöre yazma izniniz olmalıdır. Sol menüden dili seçin.
2. İlk denemede standart kullanıcı olarak **Disk alanı** ve **Güvenlik raporu** seçimini koruyun. Diğer adımlar için yönetici yetkisi gerekir.
3. **Planı incele** ekranında işlemleri kontrol edin. Yalnızca istediğiniz adımlar varsa **Onayla ve başlat** seçeneğini kullanın.
4. Sonuçları günlükten okuyun. İptal, sıradaki adımları durdurur; çalışan komutu geri almaz. Bir hata sonrasında sonraki adımlar devam edebilir.

> **Tüm adımlar günlük bakım önerisi değildir.** Önemli dosyaları önce yedekleyin. Geri yükleme noktası kişisel dosyaları korumaz. Seçilen geri yükleme adımında yeni nokta oluşturulamaz ve son 24 saatten bir nokta doğrulanamazsa plan durur.

## 21 işlem ve etkileri

| No | İşlem | Ne yapar? |
|---:|---|---|
| 1 | Geri yükleme noktası | Sistem ayarlarının bakım öncesi kopyasını oluşturur. |
| 2 | Prefetch | Başlatma önbelleğini siler. İlk açılışlar yavaşlayabilir. |
| 3 | Kullanıcı TEMP | Yerel geçici dosyaları siler. Açık uygulamaları kapatın. |
| 4 | Windows TEMP | Sistemin geçici dosyalarını siler. |
| 5 | Geri Dönüşüm Kutusu | Tüm sürücülerdeki kutuyu kalıcı olarak boşaltır. |
| 6 | DNS önbelleği | Önbellekteki adres kayıtlarını sıfırlar. |
| 7 | Windows Update | İndirilen güncellemeleri siler. Güncelleme sırasında kullanmayın. |
| 8 | Windows imajı | DISM ile bileşenleri onarır. İnternet gerekebilir. |
| 9 | Sistem dosyaları | SFC ile korunan dosyaları tarar ve onarır. |
| 10 | Uygulama güncellemeleri | WinGet ile tüm uygun paketleri günceller ve sözleşmeleri kabul eder. |
| 11 | Boş klasörler | Kullanıcı TEMP içindeki boş dizinleri kaldırır. |
| 12 | Disk alanı | Sürücülerin boş ve kullanılan alanlarını raporlar. |
| 13 | DNS sunucuları | İlk aktif bağdaştırıcıya 1.1.1.1 ve 9.9.9.9 atar. |
| 14 | Tarayıcı önbelleği | Chrome, Edge ve Firefox önbelleklerini siler. Önce tarayıcıları kapatın. |
| 15 | Hata raporları | WER kayıtlarını ve bellek dökümlerini kalıcı olarak siler. |
| 16 | Teslim İyileştirme | Paylaşılan güncelleme önbelleğini siler. |
| 17 | Bileşen deposu | DISM ile eski Windows bileşenlerini kaldırır. |
| 18 | Disk optimizasyonu | Sistem diskine uygun TRIM veya birleştirme işlemini uygular. |
| 19 | Disk sağlığı | Fiziksel disk durumunu okur ve CHKDSK /scan çalıştırır. |
| 20 | Güvenlik raporu | Defender, güvenlik duvarı, hosts ve yeniden başlatma durumunu okur. |
| 21 | Microsoft Defender | İmzaları günceller ve seçilen taramayı en son başlatır. |

DNS önbelleğini temizlemek (6), DNS sunucularını değiştirmez. Sunucu değişikliği (13) için önce mevcut ayarlarınızı not edin. Kurum ağında ağ yöneticisine danışın. Çevrimdışı Defender taramasından önce açık belgeleri kaydedin; bilgisayar yeniden başlayabilir.

## Kaynaktan derleme

Windows x64 üzerinde [Rust stable](https://rustup.rs/) ve MSVC için Visual Studio Build Tools içindeki C++ masaüstü araçları ile Windows SDK kurulu olmalıdır. ZIP kullanıyorsanız önce çıkarın. Cargo.toml bulunan dizinde PowerShell açın:

```powershell
cargo test --locked
cargo build --release --locked
.\target\release\veyra.exe
```

İlk derlemede Cargo bağımlılıkları indirir. `--locked` kayıtlı bağımlılık sürümlerinin değişmesini önler. Çalışma sırasında Windows PowerShell ve seçilen işleme göre WinGet, DISM, SFC veya Defender gerekir. Güncellemeler internet erişimi gerektirebilir.

## Nasıl çalışır?

- [Uygulama](./src/main.rs) seçimi numara sırasına koyar. Bakım ayrı bir iş parçacığında çalışır; ilerleme mesajları arayüze bir kanal üzerinden gelir.
- [Arayüz](./src/design.rs) eframe/egui ile çizilir. [Dil modülü](./src/language.rs) tercihi `%LOCALAPPDATA%\Veyra\language.txt` içinde saklar. Windows araçlarının çıktıları sistem dilinde kalabilir.
- [Bakım motoru](./src/engine.rs) dosya işlemlerini ve Windows komutlarını yürütür. Disk alanı farkına arka plandaki başka uygulamalar da etki edebilir.
- Günlükler çalıştırılabilir dosyanın yanındaki `Bakim` dizinine yazılır. Ağ, hosts, kullanıcı yolları ve sistem bilgileri içerebilir. Ham günlükleri herkese açık paylaşmayın.

## Geçmiş ve lisans

Veyra, önceki [BAT asistanından](./Sistem_Bakim_Asistani.bat) bağımsız çalışır. [Eski kılavuz](./Legacy-BAT.md) yalnızca BAT sürümüne aittir; Rust uygulamasını kullanmak için betiği çalıştırmayın.

Özgün proje kodu ve belgeleri © 2026 chronosz, [MIT lisansı](./LICENSE). Kullanabilir, değiştirebilir ve ticari olarak dağıtabilirsiniz. Kopyalarda veya yazılımın önemli bölümlerinde telif ve izin metnini koruyun. Garanti verilmez. Üçüncü taraf bağımlılıklar kendi lisanslarına tabidir.
