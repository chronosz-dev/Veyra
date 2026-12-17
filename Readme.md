# Veyra · Windows System Maintenance Assistant

**English** · [Türkçe](./README.tr.md)

**by chronosz** · Windows x64 · Rust · [MIT License](./LICENSE)

Veyra brings 21 Windows maintenance tasks into one desktop app. You can check disk space and Microsoft Defender status without deleting files or changing settings. These two reports are the only tasks selected by default.

[User guide](./Veyra.md) · [Report a security concern](./SECURITY.md) · [Contribute](./CONTRIBUTING.md)

## Quick start

1. Extract the entire ZIP into a writable folder and open [Veyra.exe](./Veyra.exe). No installation or Rust toolchain is needed. Select **English** in the sidebar.
2. Start as a standard user with **Disk space** and **Security report** selected. Other tasks require administrator privileges.
3. Review the plan before confirming. Watch the log for errors. Cancelling skips pending tasks; it does not undo changes or forcibly stop a running command.

> **Do not use all tasks as a routine cleanup.** Back up personal files first. A restore point is not a file backup. If the selected restore point task can neither create a point nor verify one from the last 24 hours, Veyra stops the plan. Other errors may not stop subsequent tasks.

## What each task does

| # | Task | Effect |
|---:|---|---|
| 1 | Restore point | Creates a restore point or verifies one from the last 24 hours. |
| 2 | Prefetch | Clears the launch cache. Apps may start more slowly at first. |
| 3 | User TEMP | Deletes local temporary files. Close open apps first. |
| 4 | Windows TEMP | Deletes temporary system files. |
| 5 | Recycle Bin | Permanently empties the Recycle Bin on all drives. |
| 6 | DNS cache | Clears cached DNS records. |
| 7 | Windows Update | Deletes downloaded updates. Do not run during an update. |
| 8 | Windows image | Repairs components with DISM. Internet access may be required. |
| 9 | System files | Scans and repairs protected files with SFC. |
| 10 | App updates | Updates all eligible packages with WinGet and accepts package and source agreements. |
| 11 | Empty folders | Removes empty folders from User TEMP. |
| 12 | Disk space | Reports free and used space on each drive. |
| 13 | DNS servers | Sets 1.1.1.1 and 9.9.9.9 on the first active network adapter. |
| 14 | Browser cache | Clears Chrome, Edge and Firefox caches. Close browsers first. |
| 15 | Error reports | Permanently deletes Windows error reports and memory dumps. |
| 16 | Delivery Optimization | Deletes the shared update cache. |
| 17 | Component store | Removes outdated Windows components with DISM. |
| 18 | Drive optimization | Runs TRIM or defragmentation as appropriate for the system drive. |
| 19 | Drive health | Checks physical drive status and runs CHKDSK /scan. |
| 20 | Security report | Checks Defender, firewall, hosts entries and pending restarts. |
| 21 | Microsoft Defender | Updates signatures and runs the selected scan last. |

Clearing the DNS cache (6) does not change your DNS servers. Before changing servers (13), record your current settings and consult your administrator on managed networks. Save open documents before an offline Defender scan: Windows may restart.

## Build from source

On Windows x64, install [stable Rust](https://rustup.rs/) and, for MSVC, the Desktop development with C++ workload and Windows SDK from Visual Studio Build Tools. From the project root, run:

```powershell
cargo test --locked
cargo build --release --locked
.\target\release\veyra.exe
```

Cargo downloads dependencies on the first build. The lockfile pins their versions. Depending on the task, Veyra uses Windows PowerShell, WinGet, DISM, SFC or Defender. Updates may require internet access.

## How it works

- [Application](./src/main.rs): sorts selected tasks by number and runs them on a worker thread. Progress messages travel back to the interface through a channel.
- [Interface](./src/design.rs): built with eframe/egui. The [language module](./src/language.rs) saves your preference in `%LOCALAPPDATA%\Veyra\language.txt`.
- [Maintenance engine](./src/engine.rs): handles files and Windows commands. Logs in the `Bakim` folder next to the executable may contain private system and network details. Do not post raw logs publicly.

The Rust app does not run the [legacy batch script](./Sistem_Bakim_Asistani.bat). Its [separate guide](./Legacy-BAT.md) is for historical reference.

## License

Copyright © 2026 chronosz. The [MIT License](./LICENSE) allows use, modification, redistribution and commercial use. Keep the copyright and permission notices in all copies or substantial portions of the software. The software comes without warranty. Third-party components retain their own licenses.
