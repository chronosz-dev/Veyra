use std::{fs, path::PathBuf};

#[derive(Default, Clone, Copy, PartialEq, Eq)]
pub enum Language {
    #[default]
    Turkish,
    English,
}

impl Language {
    fn path(app: &str) -> Option<PathBuf> {
        Some(PathBuf::from(std::env::var_os("LOCALAPPDATA")?).join(app).join("language.txt"))
    }

    pub fn load() -> Self {
        // Keep the language preference from installations before the rename.
        let read = |app| fs::read_to_string(Self::path(app)?).ok();
        match read("Veyra").or_else(|| read("Cleanop")).as_deref() {
            Some("en") => Self::English,
            _ => Self::Turkish,
        }
    }

    pub fn save(self) -> std::io::Result<()> {
        let path = Self::path("Veyra").ok_or_else(|| std::io::Error::other("LOCALAPPDATA"))?;
        fs::create_dir_all(path.parent().unwrap())?;
        fs::write(path, self.text("tr", "en"))
    }

    pub fn text<'a>(self, tr: &'a str, en: &'a str) -> &'a str {
        if self == Self::English { en } else { tr }
    }

    pub fn steps(self) -> &'static [(&'static str, &'static str); 21] {
        match self {
            Self::Turkish => &crate::engine::STEPS,
            Self::English => &EN,
        }
    }
}

const EN: [(&str, &str); 21] = [
    ("Restore point", "Creates a restore point or verifies one from the last 24 hours."),
    ("Prefetch", "Clears the launch cache. Apps may start more slowly at first."),
    ("User TEMP", "Deletes local temporary files. Close open apps first."),
    ("Windows TEMP", "Deletes temporary system files."),
    ("Recycle Bin", "Permanently empties the Recycle Bin on all drives."),
    ("DNS cache", "Clears cached DNS records."),
    ("Windows Update", "Deletes downloaded updates. Do not run during an update."),
    ("Windows image", "Repairs components with DISM. Internet access may be required."),
    ("System files", "Scans and repairs protected files with SFC."),
    ("App updates", "Updates all eligible packages with WinGet and accepts package and source agreements."),
    ("Empty folders", "Removes empty folders from User TEMP."),
    ("Disk space", "Reports free and used space on each drive."),
    ("DNS servers", "Sets 1.1.1.1 and 9.9.9.9 on the first active network adapter."),
    ("Browser cache", "Clears Chrome, Edge and Firefox caches. Close browsers first."),
    ("Error reports", "Permanently deletes Windows error reports and memory dumps."),
    ("Delivery Optimization", "Deletes the shared update cache."),
    ("Component store", "Removes outdated Windows components with DISM."),
    ("Drive optimization", "Runs TRIM or defragmentation as appropriate for the system drive."),
    ("Drive health", "Checks physical drive status and runs CHKDSK /scan."),
    ("Security report", "Checks Defender, firewall, hosts entries and pending restarts."),
    ("Microsoft Defender", "Updates signatures and runs the selected scan last."),
];
