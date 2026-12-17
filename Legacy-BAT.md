**English** · [Türkçe](#türkçe)

# Legacy Windows batch assistant

This guide covers the earlier batch script, not the [Veyra desktop app](./Readme.md). You do not need to run the script to use Veyra.

The script requires administrator privileges. Its menu supports all tasks, multiple numbered tasks or one task. Logs are written to `Bakim`. The historical Turkish notes below describe the original workflow.

- **1–7:** Restore point, Prefetch, user and system temporary files, Recycle Bin, DNS cache and Windows Update downloads.
- **8–14:** DISM repair, SFC, WinGet upgrades, empty temporary folders, disk space, DNS servers and browser caches.
- **15–20:** Crash reports, Delivery Optimization cache, component cleanup, drive optimization, drive health and security status.
- **21–22:** Disk space change and a quick, full or offline Defender scan.

Back up personal files before cleanup. DNS settings persist, deleted files may be unrecoverable and an offline scan can restart Windows.

---

## Türkçe

Bu araç, bilgisayarı düzenli kullanımda biriken gereksiz dosyalardan (TEMP, Prefetch, güncelleme önbelleği vb.) temizlemek, sistem sağlığını kontrol etmek (DISM/SFC), uygulamaları güncel tutmak, DNS'i daha hızlı/güvenilir sunuculara (Cloudflare + Quad9) yönlendirmek ve gerektiğinde Defender taramasıyla kötü amaçlı yazılım kontrolü yapmak için hazırlandı — yani tek dosyayla çalıştırılabilen bir "bakım seti" olsun diye, elle tek tek yapılan bu işleri otomatikleştirip loglayan bir asistan.



Neden



Bilgisayar bakimi icin tek tek yapilan islemleri (TEMP temizligi, DISM/SFC, DNS ayari, Defender taramasi vb.) tek bir yerden, loglu ve tekrarlanabilir sekilde calistirmak icin.



Kullanim

Sistem\_Bakim\_Asistani.bat dosyasina sag tiklayip "Yonetici olarak calistir" secin.

Menuden calistirmak istediginiz modu secin:

1 Tum adimlar (1-14)

2 Birden fazla adim (orn: 1 3 5 8)

3 Tek bir adim

Islem bitince sonuclari Bakim\\bakim\_log\_<tarih>.txt dosyasinda bulabilirsiniz.



Her adım: başlarken menüden (tek seferde hepsi, seçtiklerin, veya tek bir adım) seçilip seçilmediğine bakılıyor, log dosyasına (Bakim\\bakim\_log\_tarih.txt) sonucu yazılıyor, yönetici olarak çalıştırılmadıysa en başta uyarı verip kapanıyor.



\--- ADIM LISTESI ---



1. Önce "BakimOncesi" adıyla bir geri yükleme noktası oluşturur. Sistem Koruması kapalıysa ya da son 24 saatte zaten bir nokta varsa uyarı verir.
2. Prefetch klasöründeki dosyaları siler.
3. Kullanıcı TEMP klasörünün içini siler.
4. Windows\\Temp içindeki dosyaları siler.
5. Geri Dönüşüm Kutusunu boşaltır.
6. DNS önbelleğini temizler (ipconfig /flushdns).
7. Windows Update servislerini durdurur, indirme önbelleğini siler (alt klasörler dahil), servisleri tekrar başlatır.
8. DISM /RestoreHealth ile Windows imajındaki bozuklukları onarır.
9. sfc /scannow ile bozuk sistem dosyalarını tarar ve onarır.
10. winget upgrade --all ile yüklü uygulamaları günceller.
11. TEMP altındaki boş klasörleri siler.
12. Sürücülerin boş ve kullanılan alanını ekrana yazar, log'a kaydeder.
13. İlk aktif ağ adaptörünün DNS'ini Cloudflare 1.1.1.1 ve Quad9 9.9.9.9 yapar. Kalıcı bir ayar değişikliğidir.
14. Chrome, Edge ve Firefox'un önbelleğini siler. Çerez, şifre ve geçmiş kalır. Tarayıcı açıksa bir kısım dosya silinemez, uyarı verir.
15. Hata raporlarını ve çökme dosyalarını siler (WER, Minidump, MEMORY.DMP, CrashDumps).
16. Teslimat İyileştirme önbelleğini temizler. Windows sürümünde yoksa adımı atlar.
17. DISM /StartComponentCleanup ile WinSxS'teki eski bileşenleri temizler. Güncellemeleri geri alma imkânı korunur.
18. Sistem diskini optimize eder: SSD'de TRIM, HDD'de birleştirme.
19. Disk sağlığını (SMART) okur ve chkdsk /scan çalıştırır. Sadece okur, düzeltme yapmaz.
20. Defender, güvenlik duvarı, hosts dosyasındaki özel kayıtlar ve bekleyen yeniden başlatma durumunu raporlar. Hiçbir şeyi değiştirmez.
21. Defender'dan hemen önce: Başlangıca göre kaç MB boş alan kazandığını ekrana ve log'a yazar.
22. Önce Defender imzalarını günceller, sonra hızlı / tam / çevrimdışı taramadan birini yaptırır. Çevrimdışı seçilirse yeniden başlatmadan önce onay ister ve log'a "bakım tamamlandı" satırı yeniden başlamadan önce yazılır.





Geri Yukleme Noktasi -> Prefetch -> Kullanici TEMP -> Windows TEMP -> Geri Donusum Kutusu -> DNS Onbellek -> Windows Update Onbellek -> DISM -> SFC -> Winget Guncelleme -> Bos Klasorler -> Disk Raporu -> DNS (Cloudflare + Quad9) -> Defender Taramasi (hizli/tam/cevrimdisi)



Not: Cevrimdisi Defender taramasi bilgisayari yeniden baslatabilir, bu yuzden her zaman en son adimdir.







Created by Chronos
