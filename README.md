<div align="center">
  <img src="logo-tr.png" alt="DW6 Cheat Project logo" width="144" />
  <h1>DW6 Cheat Project</h1>
  <p>Standalone native desktop trainer dan floating overlay ringan untuk penggunaan single-player offline.</p>

  <img src="https://img.shields.io/badge/Platform-Windows%20x64-1F2937?style=flat-square" alt="Platform Windows x64" />
  <img src="https://img.shields.io/badge/Runtime-Tauri%20v2%20%2B%20Rust-9C5A34?style=flat-square" alt="Tauri v2 and Rust" />
  <img src="https://img.shields.io/badge/Target-DW6__WIN.exe-356642?style=flat-square" alt="Target DW6_WIN.exe" />
  <img src="https://img.shields.io/badge/License-MIT-5C4E41?style=flat-square" alt="MIT License" />
</div>

---

Proyek ini awalnya dikembangkan sebagai kolaborasi akademis Game Application & Cyber Security BINUS, lalu dibangun ulang sepenuhnya pada versi `v2.0.0` menjadi aplikasi desktop native Windows (`.exe`) berbasis **Tauri v2 + Rust** dengan konsumsi CPU/RAM minimal, UI anti-slop, dan mode floating circular overlay.

## Arsitektur Aplikasi

Aplikasi memisahkan antarmuka pengguna dari proses pembacaan memori untuk menjaga stabilitas frame rate saat berjalan bersamaan dengan game:

- **UI Layer (`src/`):** Antarmuka frameless (`420x620`) dengan custom titlebar, dual tema (*Warm Parchment* & *Warm Obsidian*), serta mode **Compact Floating Circular Overlay** (`64x64` medallion di atas viewport transparan) tanpa membebani GPU. Dibangun mengikuti pipeline 5 referensi desain:
  1. `nextlevelbuilder/ui-ux-pro-max-skill` — Design system & token kontras WCAG AA
  2. `Motionsites-AI/claude-skill` — Struktur layout & transisi ringkas
  3. `darkroomengineering/lenis` — Smooth scroll scoped yang otomatis berhenti saat overlay aktif atau jendela tersembunyi
  4. `heydamir/unslop` — Audit tipografi, spacing 4px, ikonografi SVG konsisten, dan copywriting langsung ke inti
  5. `wheresryan22/anatomy` — Diagram interaktif isometrik *Memory Bridge* yang terhubung 1:1 dengan status code-cave
- **Core Engine (`src-tauri/src/trainer/`):** Berjalan di background thread terpisah (`dw6-memory-worker`) memakai Win32 API (`CreateToolhelp32Snapshot` dengan flag `TH32CS_SNAPMODULE32`, `ReadProcessMemory`, `VirtualAllocEx`, `VirtualProtectEx`, `WriteProcessMemory`, `FlushInstructionCache`). Pemindaian AOB hanya dilakukan satu kali saat fitur diaktifkan — bukan polling memori agresif di UI thread.
- **IPC Bridge (`src-tauri/src/lib.rs`):** Komunikasi berlatensi rendah melalui Tauri IPC command (`get_snapshot`, `toggle_cheat`, `disable_all_cheats`, `force_rescan_process`, `set_overlay_mode`) serta event `trainer://snapshot` yang hanya dipancarkan ketika status koneksi atau injeksi berubah.

1. Start **Dynasty Warriors 6** and wait until the game is running.
2. [Download `DW6_Launcher.exe`](https://github.com/aldoroku76-netizen/DW6_Cheat_Project/raw/refs/heads/main/DW6_Launcher.exe).
3. Run the launcher (Right-click the launcher and select **Run as administrator** or Properties > Compatibility > checklist Run this program as an Administrator.
4. Turn cheats on or off from the trainer window.

The trainer looks for the game process `DW6_WIN.exe`. 
- Renbu may need to be unlocked/upgrade  in-game, land a hit on an enemy for the fill gauge cheat to take effect.
- Max highlighted horse and weapon, end game your battle with get the item horse and weapon first to trigger the cheat. (to look go to Camp on main menu game)
- Instant max level / EXP, play any battle and finish the game.
- If all this button no function go relog the game
### Run from source if launcher error

## System Requirements

- **OS:** Windows 10 atau Windows 11 (64-bit)
- **Runtime:** Microsoft Edge WebView2 Runtime (sudah terpasang secara bawaan di Windows 10/11 modern)
- **Hak Akses:** Administrator (aplikasi sudah menyertakan manifest UAC `requireAdministrator` untuk akses memori proses lokal)
- **Game Target:** *Dynasty Warriors 6* versi PC (`DW6_WIN.exe`)

## Cara Penggunaan (Quick Start)

1. Unduh file `.zip` terbaru (mis. `DW6_Cheat_Project-v2.0.0-win64.zip`) dari halaman **Releases**.
2. Ekstrak seluruh isi arsip ke folder lokal pilihan kamu (pastikan `WebView2Loader.dll` tetap berada satu folder dengan `DW6_Launcher.exe`).
3. Jalankan *Dynasty Warriors 6* terlebih dahulu hingga masuk ke menu utama atau gameplay.
4. Jalankan `DW6_Launcher.exe` (setujui prompt UAC Administrator).
5. Pastikan indikator status di bagian atas berubah menjadi **Connected** dengan PID `DW6_WIN.exe`.
6. Aktifkan fitur melalui switch di launcher atau tekan hotkey `F1`–`F6` langsung dari dalam game. Tekan `F8` untuk memakai mode circular overlay.

## Build from Source

Prasyarat: **Node.js 20+**, **Rust (`cargo` / `rustc`)**, serta toolchain linker Windows (**MSVC Build Tools** atau **MinGW-w64 / WinLibs**).

```powershell
# 1. Clone repository dan masuk ke direktori proyek
git clone https://github.com/aldoroku76-netizen/DW6_Cheat_Project.git
cd DW6_Cheat_Project

# 2. Pasang dependensi frontend (termasuk lenis dan Tauri API)
npm install

# 3. Jalankan unit test backend Rust (validasi AOB scanner & offset math)
cargo test --manifest-path src-tauri/Cargo.toml

# 4. Build executable release standalone (dist/ + target/release/DW6_Launcher.exe)
npx tauri build --no-bundle
```

> **Catatan Toolchain GNU (WinLibs):** Jika menggunakan toolchain `stable-x86_64-pc-windows-gnu` tanpa Visual Studio C++, pastikan direktori `mingw64\bin` berada di `PATH` dan `.cargo/config.toml` aktif agar `DW6_Launcher.exe` ter-link secara statis tanpa ketergantungan DLL tambahan.

## Disclaimer

Aplikasi ini adalah proyek independen berbasis komunitas dan **tidak resmi**, serta **tidak berafiliasi, disponsori, atau didukung** oleh developer maupun publisher game *The First Berserker: Khazan* maupun *Dynasty Warriors 6* (Koei Tecmo). Seluruh fitur modifikasi memori ditujukan semata-mata untuk lingkungan **single-player offline** dan tujuan edukasi/riset. Backup file save kamu sebelum menggunakan alat modifikasi memori apa pun.

## Lisensi

Hak cipta dilindungi di bawah lisensi MIT. Lihat file [LICENSE](./LICENSE) untuk detail lengkap.
