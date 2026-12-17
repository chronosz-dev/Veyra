use std::{env,fs,io::{self,Write},os::windows::{fs::MetadataExt,process::CommandExt},path::{Path,PathBuf},process::Command,sync::{Arc,atomic::{AtomicBool,Ordering}},time::SystemTime};

pub const STEPS:[(&str,&str);21]=[
("Geri yükleme noktası","Sistem ayarlarının bakım öncesi kopyasını oluşturur."),
("Prefetch","Başlatma önbelleğini siler. İlk açılışlar yavaşlayabilir."),
("Kullanıcı TEMP","Yerel geçici dosyaları siler. Açık uygulamaları kapatın."),
("Windows TEMP","Sistemin geçici dosyalarını siler."),
("Geri Dönüşüm Kutusu","Tüm sürücülerdeki kutuyu kalıcı olarak boşaltır."),
("DNS önbelleği","Önbellekteki adres kayıtlarını sıfırlar."),
("Windows Update","İndirilen güncellemeleri siler. Güncelleme sırasında kullanmayın."),
("Windows imajı","DISM ile bileşenleri onarır. İnternet gerekebilir."),
("Sistem dosyaları","SFC ile korunan dosyaları tarar ve onarır."),
("Uygulama güncellemeleri","WinGet ile tüm uygun paketleri günceller ve sözleşmeleri kabul eder."),
("Boş klasörler","Kullanıcı TEMP içindeki boş dizinleri kaldırır."),
("Disk alanı","Sürücülerin boş ve kullanılan alanlarını raporlar."),
("DNS sunucuları","İlk aktif bağdaştırıcıya 1.1.1.1 ve 9.9.9.9 atar."),
("Tarayıcı önbelleği","Chrome, Edge ve Firefox önbelleklerini siler. Önce tarayıcıları kapatın."),
("Hata raporları","WER kayıtlarını ve bellek dökümlerini kalıcı olarak siler."),
("Teslim İyileştirme","Paylaşılan güncelleme önbelleğini siler."),
("Bileşen deposu","DISM ile eski Windows bileşenlerini kaldırır."),
("Disk optimizasyonu","Sistem diskine uygun TRIM veya birleştirme işlemini uygular."),
("Disk sağlığı","Fiziksel disk durumunu okur ve CHKDSK /scan çalıştırır."),
("Güvenlik raporu","Defender, güvenlik duvarı, hosts ve yeniden başlatma durumunu okur."),
("Microsoft Defender","İmzaları günceller ve seçilen taramayı en son başlatır.")
];
pub const REPORTS:[usize;2]=[12,20];
pub type ResultText=Result<String,String>;
#[link(name="shell32")]
extern "system" {fn IsUserAnAdmin()->i32;}
pub fn admin()->bool {unsafe{IsUserAnAdmin()!=0}}
pub fn logs()->PathBuf {env::current_exe().unwrap().with_file_name("Bakim")}
pub fn system()->PathBuf {PathBuf::from(env::var_os("SystemRoot").unwrap()).join("System32")}
fn ps(code:&str)->ResultText{
 let script=format!("$ErrorActionPreference='Stop';$ProgressPreference='SilentlyContinue';[Console]::OutputEncoding=[Text.UTF8Encoding]::new($false); {code}");
 let o=Command::new(system().join(r"WindowsPowerShell\v1.0\powershell.exe")).args(["-NoProfile","-NonInteractive","-Command",&script]).creation_flags(0x08000000).output().map_err(|e|e.to_string())?;
 let msg=format!("{}{}",String::from_utf8_lossy(&o.stdout),String::from_utf8_lossy(&o.stderr)).replace('\0',"");
 if o.status.success(){Ok(msg.trim().into())}else{Err(format!("{} • {}",o.status,msg.trim()))}
}
pub(crate) fn clear(root:&Path,empty_only:bool)->io::Result<u64>{
 for p in root.ancestors(){
  match p.symlink_metadata(){
   Ok(m) if m.file_attributes()&0x400!=0=>return Err(io::Error::other("Bağlantı atlandı")),
   Err(e) if e.kind()==io::ErrorKind::NotFound=>return Ok(0),
   Err(e)=>return Err(e),_=>{}
  }
 }
 let mut n=0;
 let mut missed=0;
 for entry in fs::read_dir(root)?{
  let path=entry?.path();
  let Ok(m)=path.symlink_metadata() else{missed+=1;continue};
  if m.file_attributes()&0x400!=0 {missed+=1;continue}
  if m.is_dir(){
   match clear(&path,empty_only){Ok(k)=>n+=k,Err(_)=>{missed+=1;continue}}
   if empty_only && fs::read_dir(&path)?.next().is_some(){continue}
   if fs::remove_dir(path).is_ok(){n+=1}else{missed+=1}
  }else if !empty_only{
   if fs::remove_file(path).is_ok(){n+=1}else{missed+=1}
  }
 }
 if missed>0 {Err(io::Error::other(format!("{}: {missed} öğe veya alt dizin atlandı",root.display())))}else{Ok(n)}
}
fn cleanup(id:usize,lang:crate::Language)->ResultText{
 let win=system().parent().unwrap().to_owned();
 let local=PathBuf::from(env::var_os("LOCALAPPDATA").ok_or("Yerel profil bulunamadı")?);
 let mut dirs=vec![];
 match id{
  2=>dirs.push(win.join("Prefetch")),3|11=>dirs.push(local.join("Temp")),4=>dirs.push(win.join("Temp")),
  7=>dirs.push(win.join(r"SoftwareDistribution\Download")),
  14=>{
   ps("if(Get-Process chrome,msedge,firefox -ErrorAction SilentlyContinue){throw 'Tarayıcıları kapatıp tekrar deneyin.'}")?;
   for (base,cache) in [(r"Google\Chrome\User Data",&["Cache","Code Cache","GPUCache"][..]),(r"Microsoft\Edge\User Data",&["Cache","Code Cache","GPUCache"][..]),(r"Mozilla\Firefox\Profiles",&["cache2"][..])]{
    let base=local.join(base);
    if !base.exists(){continue}
    for profile in fs::read_dir(base).map_err(|e|e.to_string())?{
     let p=profile.map_err(|e|e.to_string())?.path();
     if p.is_dir(){dirs.extend(cache.iter().map(|c|p.join(c)))}
    }
   }
  },
  15=>{
   let wer=PathBuf::from(env::var_os("ProgramData").ok_or("ProgramData bulunamadı")?).join(r"Microsoft\Windows\WER");
   dirs.extend([wer.join("ReportArchive"),wer.join("ReportQueue"),win.join("Minidump"),local.join("CrashDumps")]);
   let dump=win.join("MEMORY.DMP");
   if dump.is_file(){fs::remove_file(dump).map_err(|e|e.to_string())?}
  },_=>unreachable!()
 }
 let mut count=0;
 let mut errors=vec![];
 for dir in dirs{
  match clear(&dir,id==11){Ok(n)=>count+=n,Err(e)=>errors.push(e.to_string())}
 }
 if errors.is_empty(){Ok(format!("{count} {}",lang.text("öğe kaldırıldı.","items removed.")))}else{Err(errors.join("\n"))}
}
fn update_cache(lang:crate::Language)->ResultText{
 let running=ps("Get-Service wuauserv,bits | Where-Object Status -eq Running | Select-Object -ExpandProperty Name")?;
 let mut result=ps("Stop-Service wuauserv,bits; if(Get-Service wuauserv,bits | Where-Object Status -ne Stopped){throw 'Servisler durmadı'}").and_then(|_|cleanup(7,lang));
 for name in ["bits","wuauserv"]{
  if running.lines().any(|s|s.eq_ignore_ascii_case(name)){
   if let Err(e)=ps(&format!("Start-Service {name}")){result=Err(format!("{result:?}\n{name} başlatılamadı: {e}"))}
  }
 }
 result
}
pub fn script(id:usize,scan:usize)->&'static str{
 match id{
 1=>r#"
$warnings = @()
Checkpoint-Computer -Description 'Veyra' -RestorePointType MODIFY_SETTINGS -WarningAction SilentlyContinue -WarningVariable warnings -ErrorAction Stop
if ($warnings.Count -eq 0) {
    'Yeni geri yükleme noktası oluşturuldu.'
} else {
    $now = [DateTime]::UtcNow
    $recent = Get-ComputerRestorePoint -ErrorAction Stop | ForEach-Object {
        $time = if ($_.CreationTime -is [datetime]) { $_.CreationTime } else {
            [System.Management.ManagementDateTimeConverter]::ToDateTime($_.CreationTime)
        }
        $utc = $time.ToUniversalTime()
        if ($utc -le $now -and $utc -ge $now.AddHours(-24)) { $utc }
    } | Sort-Object -Descending | Select-Object -First 1
    if (!$recent) { throw ($warnings -join '; ') }
    'Son 24 saat içinde oluşturulmuş geri yükleme noktası doğrulandı (' + $recent.ToLocalTime().ToString('dd.MM.yyyy HH:mm') + '). Yeni nokta oluşturulmadı.'
}
"#,
 5=>"Clear-RecycleBin -Force",
 6=>r"& $env:SystemRoot\System32\ipconfig.exe /flushdns; exit $LASTEXITCODE",
 8=>r"& $env:SystemRoot\System32\dism.exe /Online /Cleanup-Image /RestoreHealth /NoRestart; exit $LASTEXITCODE",
 9=>r"& $env:SystemRoot\System32\sfc.exe /scannow; exit $LASTEXITCODE",
 10=>r"& $env:LOCALAPPDATA\Microsoft\WindowsApps\winget.exe upgrade --all --accept-package-agreements --accept-source-agreements --disable-interactivity; exit $LASTEXITCODE",
 12=>"Get-PSDrive -PSProvider FileSystem | Format-Table Name,@{N='Boş GB';E={[math]::Round($_.Free/1GB,2)}},@{N='Kullanılan GB';E={[math]::Round($_.Used/1GB,2)}} -AutoSize",
 13=>"$a=Get-NetAdapter | Where-Object Status -eq Up | Select-Object -First 1; if(!$a){throw 'Aktif ağ bulunamadı'}; $a.Name; Get-DnsClientServerAddress -InterfaceIndex $a.ifIndex | Format-List ServerAddresses; Set-DnsClientServerAddress -InterfaceIndex $a.ifIndex -ServerAddresses '1.1.1.1','9.9.9.9'",
 16=>"Delete-DeliveryOptimizationCache -Force",
 17=>r"& $env:SystemRoot\System32\dism.exe /Online /Cleanup-Image /StartComponentCleanup /NoRestart; exit $LASTEXITCODE",
 18=>r"& $env:SystemRoot\System32\defrag.exe $env:SystemDrive /O; exit $LASTEXITCODE",
 19=>r"Get-PhysicalDisk | Format-Table FriendlyName,MediaType,HealthStatus,OperationalStatus; & $env:SystemRoot\System32\chkdsk.exe $env:SystemDrive /scan; exit $LASTEXITCODE",
 20=>r"try{Get-MpComputerStatus | Format-List AMServiceEnabled,RealTimeProtectionEnabled,AntivirusSignatureLastUpdated,AntivirusSignatureVersion}catch{Write-Warning $_}; Get-NetFirewallProfile | Format-Table Name,Enabled; 'Özel hosts kayıtları:'; Get-Content $env:SystemRoot\System32\drivers\etc\hosts | Where-Object {$_ -match '^\s*[^#\s]'}; 'Yeniden başlatma bekleniyor: '+((Test-Path 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Component Based Servicing\RebootPending') -or (Test-Path 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\WindowsUpdate\Auto Update\RebootRequired'))",
 21=>["Start-MpScan -ScanType QuickScan","Start-MpScan -ScanType FullScan","Start-MpWDOScan"][scan],
 _=>unreachable!()
 }
}
#[test]
fn restore_warning_requires_recent_point(){
 let code=script(1,0).replace("Checkpoint-Computer","Test-Checkpoint").replace("Get-ComputerRestorePoint","Get-TestPoint");
 let simulate=|action:&str,age:i32|ps(&format!(r#"
 function Test-Checkpoint {{ [CmdletBinding()]param($Description,$RestorePointType) {action} }}
 function Get-TestPoint {{ [CmdletBinding()]param() [pscustomobject]@{{CreationTime=(Get-Date).AddHours({age})}} }}
 {code}"#));
 assert!(simulate("",-30).unwrap().contains("Yeni geri"));
 assert!(simulate("Write-Warning 'limit'",-2).unwrap().contains("doğrulandı"));
 assert!(simulate("Write-Warning 'limit'",-25).is_err());
 assert!(simulate("Write-Warning 'limit'",1).is_err());
 assert!(simulate("throw 'error'",-1).is_err());
}
#[test]
fn parse_commands_without_running(){
 for id in [1,5,6,8,9,10,12,13,16,17,18,19,20,21]{
  for mode in 0..if id==21{3}else{1}{
   let code=script(id,mode).replace('\'', "''");
   ps(&format!("[void][scriptblock]::Create('{code}')")).unwrap();
  }
 }
}
fn free()->Option<i64>{ps("[math]::Round((Get-PSDrive -Name $env:SystemDrive.Substring(0,1)).Free/1MB)").ok()?.parse().ok()}
fn report_script(id:usize,scan:usize,lang:crate::Language)->String{
 let code=script(id,scan);
 if lang==crate::Language::Turkish{return code.into()}
 match id{
  1=>code.replace("Yeni geri yükleme noktası oluşturuldu.","Restore point created.")
    .replace("Son 24 saat içinde oluşturulmuş geri yükleme noktası doğrulandı","Verified a restore point from the last 24 hours")
    .replace("Yeni nokta oluşturulmadı.","No new point was created."),
  12=>code.replace("Boş GB","Free GB").replace("Kullanılan GB","Used GB"),
  13=>code.replace("Aktif ağ bulunamadı","No active network found"),
  20=>code.replace("Özel hosts kayıtları","Custom hosts entries").replace("Yeniden başlatma bekleniyor","Restart pending"),
  _=>code.into()
 }
}
pub fn run(lang:crate::Language,plan:Vec<usize>,scan:usize,stop:Arc<AtomicBool>,mut emit:impl FnMut(usize,String))->io::Result<()>{
 macro_rules! localized {
  ($tr:literal, $en:literal $(, $arg:expr)*) => {
   match lang {
    crate::Language::Turkish=>format!($tr $(,$arg)*),
    crate::Language::English=>format!($en $(,$arg)*),
   }
  };
 }
 fs::create_dir_all(logs())?;
 let stamp=SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).unwrap().as_millis();
 let path=logs().join(format!("veyra_{stamp}.txt"));
 let mut file=fs::File::create_new(&path)?;
 let mut record=|n,msg:String|->io::Result<()>{writeln!(file,"{msg}")?;file.flush()?;emit(n,msg);Ok(())};
 record(0,localized!("Günlük: {}","Log: {}",path.display()))?;
 let before=free();
 let mut failed=0;
 let mut done=0;
 for id in plan{
  if stop.load(Ordering::Relaxed){record(done,lang.text("Kalan adımlar iptal edildi.","Remaining tasks cancelled.").into())?;break}
  record(done,localized!("{:02}   {} başlatıldı","{:02}   {} started",id,lang.steps()[id-1].0))?;
  if id==21{
   if let Err(e)=ps("Update-MpSignature"){record(done,localized!("İmza güncellenemedi: {e}","Signature update failed: {e}"))?}
   if stop.load(Ordering::Relaxed){record(done,lang.text("Tarama iptal edildi.","Scan cancelled.").into())?;break}
   if scan==2{record(done,lang.text("Çevrimdışı tarama isteniyor. Bilgisayar yeniden başlayabilir.","Requesting offline scan. Your PC may restart.").into())?}
  }
  let result=match id{2..=4|11|14|15=>cleanup(id,lang),7=>update_cache(lang),_=>ps(&report_script(id,scan,lang))};
  done+=1;
  if id==1 {
   if let Err(detail)=&result {
    failed+=1;
    record(done,localized!("Hata: Yeni geri yükleme noktası oluşturulamadı veya son 24 saatteki bir nokta doğrulanamadı. Sistem Koruması ayarlarını kontrol edin. Kalan işlemler başlatılmadı.\nTeknik ayrıntı: {detail}","Error: Could not create a restore point or verify one from the last 24 hours. Check System Protection settings. Remaining tasks were not started.\nTechnical detail: {detail}"))?;
    break
   }
  }
  record(done,match result{Ok(s)=>localized!("Tamamlandı   {s}","Completed   {s}"),Err(e)=>{failed+=1;localized!("Hata / eksik işlem   {e}","Error / incomplete   {e}")}})?;
 }
 if let (Some(a),Some(b))=(before,free()){record(done,localized!("Boş alan değişimi: {:+} MB","Free space change: {:+} MB",b-a))?}
 record(done,localized!("Bitti   •   {done} işlem   •   {failed} hata","Finished   •   {done} tasks   •   {failed} errors"))
}
