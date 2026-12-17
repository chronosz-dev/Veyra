@echo off
setlocal enabledelayedexpansion
title SISTEM BAKIM ASISTANI
color 07

echo.
echo =====================================================
echo        S I S T E M   B A K I M   A S I S T A N I
echo =====================================================
echo               - - - - - - - - - - - - - - -
echo              C R E A T E D   B Y   C H R O N O S
echo               - - - - - - - - - - - - - - -
echo.

:: Toplam adim sayisi. Yeni adim eklersen bu sayiyi guncelle.
:: DIKKAT: Windows Defender taramasi HER ZAMAN son adim olmali (cevrimdisi tarama bilgisayari yeniden baslatabilir).
set "toplam=21"

:: Log dosyasi (tarih bicimi bolgesel ayarlardan bagimsiz)
set "bugun="
for /f %%i in ('powershell -NoProfile -Command "Get-Date -Format yyyy-MM-dd"') do set "bugun=%%i"
if not defined bugun set "bugun=tarihsiz"
if not exist "%~dp0Bakim" mkdir "%~dp0Bakim"
set "logFile=%~dp0Bakim\bakim_log_%bugun%.txt"
set "rapor=%~dp0Bakim\_durum_rapor.tmp"

:: Yonetici kontrolu
net session >nul 2>&1
if %errorlevel% neq 0 (
    echo [UYARI] Dosya yonetici olarak calistirilmadi! >> "%logFile%"
    powershell -Command "Write-Host 'UYARI: Dosya YONETICI olarak calistirilmadi! Lutfen sag tiklayip ''Yonetici olarak calistir'' secenegiyle yeniden baslatin.' -ForegroundColor Red"
    timeout /t 5 >nul
    exit /b
)

echo Lutfen ne yapmak istiyorsunuz?
echo [1] Tum adimlari sirayla yap (1-%toplam%)
echo [2] Belirli adimlari sececegim (ornegin: 1 3 5 8)
echo [3] Sadece tek bir adim calistiracagim
set /p menuSecimi="Seciminiz (1/2/3): "

set "selectedSteps="
if "%menuSecimi%"=="1" (
    for /l %%i in (1,1,%toplam%) do set "selectedSteps=!selectedSteps! %%i"
) else if "%menuSecimi%"=="2" (
    call :adimListesi
    set /p selectedSteps="Lutfen calistirmak istediginiz adimlari boslukla ayirin (ornegin: 1 4 7 %toplam%): "
) else if "%menuSecimi%"=="3" (
    call :adimListesi
    set /p selectedSteps="Sadece hangi adimi calistirmak istiyorsunuz? (ornegin: 6): "
) else (
    echo Gecersiz secim yapildi. Program kapatiliyor...
    timeout /t 3 >nul
    exit /b
)

if not defined selectedSteps (
    echo Hicbir adim secilmedi. Program kapatiliyor...
    timeout /t 3 >nul
    exit /b
)

echo === SISTEM BAKIMI BASLADI - %DATE% %TIME% === >> "%logFile%"
echo Secilen adimlar: %selectedSteps% >> "%logFile%"
cls

:: Baslangic bos disk alani (MB) - sonda kazanilan alani hesaplamak icin
set "bosOnce=0"
for /f "usebackq delims=" %%a in (`powershell -NoProfile -Command "[math]::Round((Get-PSDrive -Name ($env:SystemDrive.Substring(0,1))).Free/1MB)"`) do set "bosOnce=%%a"

:: ADIM 1 - Sistem Geri Yukleme Noktasi
echo %selectedSteps% | findstr "\<1\>" >nul
if not errorlevel 1 (
    echo [1/%toplam%] Sistem geri yukleme noktasi olusturuluyor...
    powershell -Command "Checkpoint-Computer -Description 'BakimOncesi' -RestorePointType 'MODIFY_SETTINGS' -WarningAction Stop" >> "%logFile%" 2>&1
    if !errorlevel!==0 (
        echo -^> Geri yukleme noktasi olusturuldu. >> "%logFile%"
        powershell -Command "Write-Host '[1/%toplam%] Geri yukleme noktasi olusturuldu.' -ForegroundColor Green"
    ) else (
        echo -^> Geri yukleme noktasi olusturulamadi ^(Sistem Korumasi kapali olabilir veya son 24 saatte zaten bir nokta olusturulmus olabilir^). >> "%logFile%"
        powershell -Command "Write-Host '[1/%toplam%] Geri yukleme noktasi olusturulamadi (Sistem Korumasi kapali ya da son 24 saatte zaten olusturulmus olabilir).' -ForegroundColor Yellow"
    )
    echo.
)

:: ADIM 2 - Prefetch temizligi
echo %selectedSteps% | findstr "\<2\>" >nul
if not errorlevel 1 (
    echo [2/%toplam%] Prefetch temizleniyor...
    del /q /f /s "%SystemRoot%\Prefetch\*.*" >nul 2>&1
    echo -^> Prefetch temizlendi. >> "%logFile%"
    powershell -Command "Write-Host '[2/%toplam%] Prefetch temizlendi.' -ForegroundColor Green"
    echo.
)

:: ADIM 3 - Kullanici TEMP temizligi
echo %selectedSteps% | findstr "\<3\>" >nul
if not errorlevel 1 (
    echo [3/%toplam%] Kullanici TEMP klasoru temizleniyor...
    for /d %%i in ("%TEMP%\*") do rd /s /q "%%i" >nul 2>&1
    del /f /q "%TEMP%\*" >nul 2>&1
    echo -^> Kullanici TEMP temizlendi. >> "%logFile%"
    powershell -Command "Write-Host '[3/%toplam%] Kullanici TEMP temizlendi.' -ForegroundColor Green"
    echo.
)

:: ADIM 4 - Windows TEMP temizligi
echo %selectedSteps% | findstr "\<4\>" >nul
if not errorlevel 1 (
    echo [4/%toplam%] Windows TEMP klasoru temizleniyor...
    del /q /f /s "%SystemRoot%\Temp\*.*" >nul 2>&1
    echo -^> Windows TEMP temizlendi. >> "%logFile%"
    powershell -Command "Write-Host '[4/%toplam%] Windows TEMP temizlendi.' -ForegroundColor Green"
    echo.
)

:: ADIM 5 - Geri Donusum Kutusunu bosalt
echo %selectedSteps% | findstr "\<5\>" >nul
if not errorlevel 1 (
    echo [5/%toplam%] Geri Donusum Kutusu bosaltiliyor...
    powershell -Command "Clear-RecycleBin -Force -ErrorAction SilentlyContinue"
    echo -^> Geri Donusum Kutusu bosaltildi. >> "%logFile%"
    powershell -Command "Write-Host '[5/%toplam%] Geri Donusum Kutusu bosaltildi.' -ForegroundColor Green"
    echo.
)

:: ADIM 6 - DNS onbellek temizligi
echo %selectedSteps% | findstr "\<6\>" >nul
if not errorlevel 1 (
    echo [6/%toplam%] DNS onbellegi temizleniyor...
    ipconfig /flushdns >nul 2>&1
    echo -^> DNS onbellegi temizlendi. >> "%logFile%"
    powershell -Command "Write-Host '[6/%toplam%] DNS onbellegi temizlendi.' -ForegroundColor Green"
    echo.
)

:: ADIM 7 - Windows Update onbellek temizligi
echo %selectedSteps% | findstr "\<7\>" >nul
if not errorlevel 1 (
    echo [7/%toplam%] Windows Update onbellegi temizleniyor...
    net stop wuauserv >nul 2>&1
    net stop bits >nul 2>&1
    del /f /q "%SystemRoot%\SoftwareDistribution\Download\*" >nul 2>&1
    for /d %%i in ("%SystemRoot%\SoftwareDistribution\Download\*") do rd /s /q "%%i" >nul 2>&1
    net start wuauserv >nul 2>&1
    net start bits >nul 2>&1
    echo -^> Windows Update onbellegi temizlendi. >> "%logFile%"
    powershell -Command "Write-Host '[7/%toplam%] Windows Update onbellegi temizlendi.' -ForegroundColor Green"
    echo.
)

:: ADIM 8 - DISM onarimi
echo %selectedSteps% | findstr "\<8\>" >nul
if not errorlevel 1 (
    echo [8/%toplam%] DISM onarimi baslatildi, bu biraz surebilir...
    DISM /Online /Cleanup-Image /RestoreHealth >> "%logFile%"
    if !errorlevel!==0 (
        echo -^> DISM onarimi tamamlandi. >> "%logFile%"
        powershell -Command "Write-Host '[8/%toplam%] DISM onarimi tamamlandi.' -ForegroundColor Green"
    ) else (
        echo -^> DISM onarimi basarisiz oldu. >> "%logFile%"
        powershell -Command "Write-Host '[8/%toplam%] DISM onarimi basarisiz oldu.' -ForegroundColor Red"
    )
    echo.
)

:: ADIM 9 - SFC taramasi
echo %selectedSteps% | findstr "\<9\>" >nul
if not errorlevel 1 (
    echo [9/%toplam%] SFC taramasi baslatildi, bu biraz surebilir...
    sfc /scannow >> "%logFile%"
    if !errorlevel!==0 (
        echo -^> SFC taramasi tamamlandi. >> "%logFile%"
        powershell -Command "Write-Host '[9/%toplam%] SFC taramasi tamamlandi.' -ForegroundColor Green"
    ) else (
        echo -^> SFC taramasi basarisiz oldu. >> "%logFile%"
        powershell -Command "Write-Host '[9/%toplam%] SFC taramasi basarisiz oldu.' -ForegroundColor Red"
    )
    echo.
)

:: ADIM 10 - Winget ile uygulama guncelleme
echo %selectedSteps% | findstr "\<10\>" >nul
if not errorlevel 1 (
    echo [10/%toplam%] Winget ile uygulama guncellemeleri kontrol ediliyor...
    where winget >nul 2>&1
    if !errorlevel!==0 (
        powershell -Command "winget upgrade --all --accept-package-agreements --accept-source-agreements" >> "%logFile%"
        echo -^> Winget guncellemeleri tamamlandi. >> "%logFile%"
        powershell -Command "Write-Host '[10/%toplam%] Winget guncellemeleri tamamlandi.' -ForegroundColor Green"
    ) else (
        echo -^> Winget bulunamadi, adim atlandi. >> "%logFile%"
        powershell -Command "Write-Host '[10/%toplam%] Winget bulunamadi, bu adim atlandi.' -ForegroundColor Yellow"
    )
    echo.
)

:: ADIM 11 - Bos klasorleri temizle
echo %selectedSteps% | findstr "\<11\>" >nul
if not errorlevel 1 (
    echo [11/%toplam%] Bos klasorler temizleniyor...
    for /d /r "%TEMP%" %%d in (*) do (
        dir "%%d" /b >nul 2>&1 || rd "%%d" >nul 2>&1
    )
    echo -^> Bos klasor temizligi yapildi. >> "%logFile%"
    powershell -Command "Write-Host '[11/%toplam%] Bos klasorler temizlendi.' -ForegroundColor Green"
    echo.
)

:: ADIM 12 - Disk alani raporu
echo %selectedSteps% | findstr "\<12\>" >nul
if not errorlevel 1 (
    echo [12/%toplam%] Disk alani raporu olusturuluyor...
    echo === DISK RAPORU: %DATE% %TIME% === >> "%logFile%"
    powershell -Command "Get-PSDrive -PSProvider FileSystem | Select-Object Name, @{N='BosGB';E={[math]::Round($_.Free/1GB,2)}}, @{N='KullanilanGB';E={[math]::Round($_.Used/1GB,2)}} | Format-Table -AutoSize" >> "%logFile%"
    powershell -Command "Get-PSDrive -PSProvider FileSystem | Select-Object Name, @{N='BosGB';E={[math]::Round($_.Free/1GB,2)}}, @{N='KullanilanGB';E={[math]::Round($_.Used/1GB,2)}} | Format-Table -AutoSize"
    powershell -Command "Write-Host '[12/%toplam%] Disk alani raporu log dosyasina kaydedildi.' -ForegroundColor Green"
    echo.
)

:: ADIM 13 - DNS sunucusunu Cloudflare + Quad9 olarak ayarla
echo %selectedSteps% | findstr "\<13\>" >nul
if not errorlevel 1 (
    echo [13/%toplam%] DNS sunucusu Cloudflare + Quad9 olarak ayarlaniyor...
    powershell -NoProfile -Command "$adapter = Get-NetAdapter | Where-Object { $_.Status -eq 'Up' } | Select-Object -First 1 -ExpandProperty Name; if ($adapter) { Set-DnsClientServerAddress -InterfaceAlias $adapter -ServerAddresses '1.1.1.1','9.9.9.9'; Write-Host ('[13/%toplam%] DNS ayarlandi - Cloudflare 1.1.1.1 ve Quad9 9.9.9.9, adaptor: ' + $adapter) -ForegroundColor Green; exit 0 } else { Write-Host '[13/%toplam%] Aktif ag adaptoru bulunamadi, DNS ayari atlandi.' -ForegroundColor Red; exit 1 }"
    if !errorlevel!==0 (
        echo -^> DNS Cloudflare 1.1.1.1 ve Quad9 9.9.9.9 olarak ayarlandi. >> "%logFile%"
    ) else (
        echo -^> Aktif ag adaptoru bulunamadi, DNS ayari atlandi. >> "%logFile%"
    )
    echo.
)

:: ADIM 14 - Tarayici onbellegi (Chrome, Edge, Firefox) - cerez, sifre ve gecmis SILINMEZ
echo %selectedSteps% | findstr "\<14\>" >nul
if not errorlevel 1 (
    echo [14/%toplam%] Tarayici onbellegi temizleniyor...
    set "tarayiciAcik="
    for %%b in (chrome.exe msedge.exe firefox.exe) do (
        tasklist /fi "imagename eq %%b" 2>nul | find /i "%%b" >nul && set "tarayiciAcik=1"
    )
    if defined tarayiciAcik powershell -Command "Write-Host 'Not: Acik tarayici var, kilitli onbellek dosyalari atlanabilir. Tam temizlik icin once tarayicilari kapatin.' -ForegroundColor Yellow"
    for /d %%p in ("%LOCALAPPDATA%\Google\Chrome\User Data\*") do (
        for %%c in ("Cache" "Code Cache" "GPUCache") do if exist "%%p\%%~c" rd /s /q "%%p\%%~c" >nul 2>&1
    )
    for /d %%p in ("%LOCALAPPDATA%\Microsoft\Edge\User Data\*") do (
        for %%c in ("Cache" "Code Cache" "GPUCache") do if exist "%%p\%%~c" rd /s /q "%%p\%%~c" >nul 2>&1
    )
    for /d %%p in ("%LOCALAPPDATA%\Mozilla\Firefox\Profiles\*") do if exist "%%p\cache2" rd /s /q "%%p\cache2" >nul 2>&1
    echo -^> Tarayici onbellegi temizlendi. >> "%logFile%"
    powershell -Command "Write-Host '[14/%toplam%] Tarayici onbellegi temizlendi.' -ForegroundColor Green"
    echo.
)

:: ADIM 15 - Hata raporlari ve cokme dosyalari (WER, Minidump, MEMORY.DMP)
echo %selectedSteps% | findstr "\<15\>" >nul
if not errorlevel 1 (
    echo [15/%toplam%] Hata raporlari ve cokme dosyalari temizleniyor...
    for %%d in ("%ProgramData%\Microsoft\Windows\WER\ReportArchive" "%ProgramData%\Microsoft\Windows\WER\ReportQueue" "%SystemRoot%\Minidump" "%LOCALAPPDATA%\CrashDumps") do (
        if exist "%%~d" (
            for /d %%s in ("%%~d\*") do rd /s /q "%%s" >nul 2>&1
            del /f /q "%%~d\*" >nul 2>&1
        )
    )
    if exist "%SystemRoot%\MEMORY.DMP" del /f /q "%SystemRoot%\MEMORY.DMP" >nul 2>&1
    echo -^> Hata raporlari ve cokme dosyalari temizlendi. >> "%logFile%"
    powershell -Command "Write-Host '[15/%toplam%] Hata raporlari ve cokme dosyalari temizlendi.' -ForegroundColor Green"
    echo.
)

:: ADIM 16 - Teslimat Iyilestirme (Delivery Optimization) onbellegi
echo %selectedSteps% | findstr "\<16\>" >nul
if not errorlevel 1 (
    echo [16/%toplam%] Teslimat Iyilestirme onbellegi temizleniyor...
    powershell -NoProfile -Command "try { Delete-DeliveryOptimizationCache -Force -ErrorAction Stop; exit 0 } catch { exit 1 }" >nul 2>&1
    if !errorlevel!==0 (
        echo -^> Teslimat Iyilestirme onbellegi temizlendi. >> "%logFile%"
        powershell -Command "Write-Host '[16/%toplam%] Teslimat Iyilestirme onbellegi temizlendi.' -ForegroundColor Green"
    ) else (
        echo -^> Teslimat Iyilestirme onbellegi temizlenemedi, adim atlandi. >> "%logFile%"
        powershell -Command "Write-Host '[16/%toplam%] Teslimat Iyilestirme onbellegi temizlenemedi, bu adim atlandi.' -ForegroundColor Yellow"
    )
    echo.
)

:: ADIM 17 - Windows bilesen deposu temizligi (WinSxS eski surumler, geri alma imkani korunur)
echo %selectedSteps% | findstr "\<17\>" >nul
if not errorlevel 1 (
    echo [17/%toplam%] Bilesen deposu temizligi baslatildi, bu biraz surebilir...
    DISM /Online /Cleanup-Image /StartComponentCleanup >> "%logFile%"
    if !errorlevel!==0 (
        echo -^> Bilesen deposu temizligi tamamlandi. >> "%logFile%"
        powershell -Command "Write-Host '[17/%toplam%] Bilesen deposu temizligi tamamlandi.' -ForegroundColor Green"
    ) else (
        echo -^> Bilesen deposu temizligi basarisiz oldu. >> "%logFile%"
        powershell -Command "Write-Host '[17/%toplam%] Bilesen deposu temizligi basarisiz oldu.' -ForegroundColor Red"
    )
    echo.
)

:: ADIM 18 - Disk optimizasyonu (SSD icin TRIM, HDD icin birlestirme) - sadece sistem surucusu
echo %selectedSteps% | findstr "\<18\>" >nul
if not errorlevel 1 (
    echo [18/%toplam%] Sistem diski optimize ediliyor ^(SSD: TRIM, HDD: birlestirme^), HDD'de uzun surebilir...
    defrag %SystemDrive% /O >> "%logFile%" 2>&1
    if !errorlevel!==0 (
        echo -^> Disk optimizasyonu tamamlandi. >> "%logFile%"
        powershell -Command "Write-Host '[18/%toplam%] Disk optimizasyonu tamamlandi.' -ForegroundColor Green"
    ) else (
        echo -^> Disk optimizasyonu tamamlanamadi. >> "%logFile%"
        powershell -Command "Write-Host '[18/%toplam%] Disk optimizasyonu tamamlanamadi, log dosyasina bakin.' -ForegroundColor Yellow"
    )
    echo.
)

:: ADIM 19 - Disk saglik durumu ve hata taramasi (sadece okur, duzeltme yapmaz)
echo %selectedSteps% | findstr "\<19\>" >nul
if not errorlevel 1 (
    echo [19/%toplam%] Disk saglik durumu kontrol ediliyor, hata taramasi biraz surebilir...
    echo === DISK SAGLIK DURUMU: !DATE! !TIME! === >> "%logFile%"
    powershell -NoProfile -Command "Get-PhysicalDisk | Select-Object FriendlyName, MediaType, HealthStatus, OperationalStatus | Format-Table -AutoSize" >> "%logFile%"
    powershell -NoProfile -Command "Get-PhysicalDisk | Select-Object FriendlyName, MediaType, HealthStatus, OperationalStatus | Format-Table -AutoSize"
    chkdsk %SystemDrive% /scan >> "%logFile%" 2>&1
    if !errorlevel!==0 (
        echo -^> Disk hata taramasi: sorun bulunmadi. >> "%logFile%"
        powershell -Command "Write-Host '[19/%toplam%] Disk hata taramasi tamamlandi, sorun bulunmadi.' -ForegroundColor Green"
    ) else (
        echo -^> Disk hata taramasi sorun bildirdi veya tamamlanamadi. >> "%logFile%"
        powershell -Command "Write-Host '[19/%toplam%] Disk hata taramasi sorun bildirdi veya tamamlanamadi, log dosyasina bakin.' -ForegroundColor Yellow"
    )
    echo.
)

:: ADIM 20 - Guvenlik ve sistem durumu raporu (sadece okur, hicbir sey degistirmez)
echo %selectedSteps% | findstr "\<20\>" >nul
if not errorlevel 1 (
    echo [20/%toplam%] Guvenlik ve sistem durumu kontrol ediliyor...
    > "%rapor%" echo === GUVENLIK VE SISTEM DURUMU: !DATE! !TIME! ===
    echo --- Windows Defender --- >> "%rapor%"
    powershell -NoProfile -Command "try { Get-MpComputerStatus -ErrorAction Stop | Format-List AMServiceEnabled, RealTimeProtectionEnabled, AntivirusSignatureLastUpdated, AntivirusSignatureVersion } catch { 'Defender durumu okunamadi - baska bir antivirus aktif olabilir.' }" >> "%rapor%" 2>&1
    echo --- Guvenlik Duvari --- >> "%rapor%"
    powershell -NoProfile -Command "Get-NetFirewallProfile | Format-Table Name, Enabled -AutoSize" >> "%rapor%" 2>&1
    echo --- hosts dosyasi --- >> "%rapor%"
    powershell -NoProfile -Command "$h = Get-Content ($env:SystemRoot + '\System32\drivers\etc\hosts') | Where-Object { $_.Trim() -ne '' -and -not $_.TrimStart().StartsWith('#') }; if ($h) { 'hosts dosyasinda ozel kayit var:'; $h } else { 'hosts dosyasi temiz, ozel kayit yok.' }" >> "%rapor%" 2>&1
    echo --- Bekleyen yeniden baslatma --- >> "%rapor%"
    powershell -NoProfile -Command "$p = (Test-Path 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Component Based Servicing\RebootPending') -or (Test-Path 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\WindowsUpdate\Auto Update\RebootRequired'); if ($p) { 'Bekleyen yeniden baslatma VAR - bakim sonrasi bilgisayari yeniden baslatin.' } else { 'Bekleyen yeniden baslatma yok.' }" >> "%rapor%" 2>&1
    type "%rapor%"
    type "%rapor%" >> "%logFile%"
    del /q "%rapor%" >nul 2>&1
    echo -^> Guvenlik ve sistem durumu raporu olusturuldu. >> "%logFile%"
    powershell -Command "Write-Host '[20/%toplam%] Guvenlik ve sistem durumu raporu log dosyasina kaydedildi.' -ForegroundColor Green"
    echo.
)

:: OZET - Kazanilan disk alani
:: (Defender adimindan ONCE yazilir, cunku cevrimdisi tarama bilgisayari yeniden baslatabilir)
set "bosSonra=%bosOnce%"
for /f "usebackq delims=" %%a in (`powershell -NoProfile -Command "[math]::Round((Get-PSDrive -Name ($env:SystemDrive.Substring(0,1))).Free/1MB)"`) do set "bosSonra=%%a"
set "kazanilan=0"
set /a kazanilan=bosSonra-bosOnce
if %kazanilan% gtr 0 (
    echo -^> Kazanilan disk alani: %kazanilan% MB >> "%logFile%"
    powershell -Command "Write-Host 'Kazanilan disk alani: %kazanilan% MB' -ForegroundColor Cyan"
) else (
    echo -^> Belirgin bir disk alani kazanci olmadi. >> "%logFile%"
    powershell -Command "Write-Host 'Belirgin bir disk alani kazanci olmadi.' -ForegroundColor Cyan"
)
echo.

:: ADIM 21 - Windows Defender taramasi (restart ihtimali oldugundan HER ZAMAN EN SONDA)
:: DIKKAT: Bu adim dosyanin en sonunda kalmali. Yeni adimlari bunun USTUNE ekle ve "toplam" degerini guncelle.
echo %selectedSteps% | findstr "\<%toplam%\>" >nul
if not errorlevel 1 (
    echo [%toplam%/%toplam%] Defender tarama secimi yapiliyor...
    echo.
    echo Defender virus imzalari guncelleniyor...
    powershell -NoProfile -Command "try { Update-MpSignature -ErrorAction Stop; exit 0 } catch { exit 1 }" >nul 2>&1
    if !errorlevel!==0 (
        echo -^> Defender imzalari guncellendi. >> "%logFile%"
        powershell -Command "Write-Host 'Defender imzalari guncel.' -ForegroundColor Green"
    ) else (
        echo -^> Defender imzalari guncellenemedi, mevcut imzalarla devam ediliyor. >> "%logFile%"
        powershell -Command "Write-Host 'Imza guncellemesi yapilamadi, mevcut imzalarla devam ediliyor.' -ForegroundColor Yellow"
    )
    echo.
    echo Hangi tur tarama yapilsin?
    echo [1] Hizli Tarama
    echo [2] Tam Tarama
    echo [3] Cevrimdisi Tarama ^(guclu tarama, bilgisayari YENIDEN BASLATABILIR^)

    choice /c 123 /n /m "Seciminizi girin (1, 2 veya 3): "
    set "scanSecimi=!errorlevel!"

    if "!scanSecimi!"=="1" (
        echo -^> Hizli Tarama secildi. >> "%logFile%"
        powershell -Command "Write-Host 'Secilen: Hizli Tarama baslatiliyor...' -ForegroundColor White"
        powershell -Command "$p = Start-Process -FilePath '%ProgramFiles%\Windows Defender\MpCmdRun.exe' -ArgumentList '-Scan -ScanType 1' -Wait -WindowStyle Hidden -PassThru; exit $p.ExitCode"
        set "scanKod=!errorlevel!"
        echo -^> Hizli Tarama sonlandi, cikis kodu: !scanKod! >> "%logFile%"
        if "!scanKod!"=="0" (
            powershell -Command "Write-Host '[%toplam%/%toplam%] Hizli Tarama tamamlandi.' -ForegroundColor Green"
        ) else (
            powershell -Command "Write-Host '[%toplam%/%toplam%] Hizli Tarama sonlandi, cikis kodu: !scanKod! - Windows Guvenligi icindeki Koruma gecmisi bolumunu kontrol edin.' -ForegroundColor Yellow"
        )
    ) else if "!scanSecimi!"=="2" (
        echo -^> Tam Tarama secildi. >> "%logFile%"
        powershell -Command "Write-Host 'Secilen: Tam Tarama baslatiliyor, bu saatler surebilir, pencereyi kapatmayin...' -ForegroundColor White"
        powershell -Command "$p = Start-Process -FilePath '%ProgramFiles%\Windows Defender\MpCmdRun.exe' -ArgumentList '-Scan -ScanType 2' -Wait -WindowStyle Hidden -PassThru; exit $p.ExitCode"
        set "scanKod=!errorlevel!"
        echo -^> Tam Tarama sonlandi, cikis kodu: !scanKod! >> "%logFile%"
        if "!scanKod!"=="0" (
            powershell -Command "Write-Host '[%toplam%/%toplam%] Tam Tarama tamamlandi.' -ForegroundColor Green"
        ) else (
            powershell -Command "Write-Host '[%toplam%/%toplam%] Tam Tarama sonlandi, cikis kodu: !scanKod! - Windows Guvenligi icindeki Koruma gecmisi bolumunu kontrol edin.' -ForegroundColor Yellow"
        )
    ) else if "!scanSecimi!"=="3" (
        choice /c EH /n /m "Bilgisayar yeniden baslayabilir. Acik islerinizi kaydettiniz mi, devam edilsin mi? (E/H): "
        if !errorlevel!==1 (
            echo -^> Cevrimdisi Tarama secildi, bilgisayar yeniden baslayabilir. >> "%logFile%"
            echo === SISTEM BAKIMI TAMAMLANDI - !DATE! !TIME! === >> "%logFile%"
            set "bitisYazildi=1"
            powershell -Command "Write-Host 'Secilen: Cevrimdisi Tarama - bilgisayariniz yeniden baslayabilir.' -ForegroundColor White"
            powershell -Command "Start-MpWDOScan"
            powershell -Command "Write-Host '[%toplam%/%toplam%] Cevrimdisi tarama baslatildi.' -ForegroundColor Green"
        ) else (
            echo -^> Cevrimdisi Tarama kullanici tarafindan iptal edildi. >> "%logFile%"
            powershell -Command "Write-Host 'Cevrimdisi tarama iptal edildi.' -ForegroundColor Yellow"
        )
    ) else (
        echo -^> Gecersiz tarama secimi, hicbir tarama baslatilmadi. >> "%logFile%"
        powershell -Command "Write-Host '[%toplam%/%toplam%] Gecersiz secim, tarama baslatilmadi.' -ForegroundColor Red"
    )
    echo.
)

if not defined bitisYazildi echo === SISTEM BAKIMI TAMAMLANDI - %DATE% %TIME% === >> "%logFile%"
echo Sistem bakim islemi tamamlandi. Log dosyasi: "%logFile%"
pause
exit /b

:: ---------------------------------------------------------------
:: Adim listesi (menude 2 veya 3 secilince gosterilir)
:: ---------------------------------------------------------------
:adimListesi
echo.
echo   --- ADIM LISTESI ---
echo    1  Sistem geri yukleme noktasi
echo    2  Prefetch temizligi
echo    3  Kullanici TEMP temizligi
echo    4  Windows TEMP temizligi
echo    5  Geri Donusum Kutusunu bosalt
echo    6  DNS onbellek temizligi
echo    7  Windows Update onbellek temizligi
echo    8  DISM onarimi
echo    9  SFC taramasi
echo   10  Winget ile uygulama guncelleme
echo   11  Bos klasorleri temizle
echo   12  Disk alani raporu
echo   13  DNS sunucusunu Cloudflare + Quad9 yap
echo   14  Tarayici onbellegi - Chrome, Edge, Firefox
echo   15  Hata raporlari ve cokme dosyalari
echo   16  Teslimat Iyilestirme onbellegi
echo   17  Windows bilesen deposu temizligi
echo   18  Disk optimizasyonu - SSD TRIM / HDD birlestirme
echo   19  Disk saglik durumu ve hata taramasi
echo   20  Guvenlik ve sistem durumu raporu
echo   21  Windows Defender taramasi - her zaman en sonda calisir
echo.
exit /b