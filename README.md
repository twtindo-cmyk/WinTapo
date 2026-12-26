# WinTapo

An independent Tapo camera viewer in **two editions**: **Windows x64 Portable** and **Android TV**. It uses Tapo Cloud at home and away — no home server, port forwarding, installer, emulator or FFmpeg required. TP-Link does not maintain this project. The unofficial cloud interface can change.

[Windows v0.2.0 Portable](https://github.com/twtindo-cmyk/WinTapo/releases/tag/v0.2.0) · [Android TV v0.2.0](https://github.com/twtindo-cmyk/WinTapo/releases/tag/tv-v0.2.0) · [User guide / Panduan](UserGuide.html) · [Test results](test-results/Hasil-uji.md) · [TV guide](tv/README.md)

![Material 3 Expressive six-tile overview](test-results/five-sd-en-GB.png)

## What's new in v0.2.0

- **Material 3 Expressive redesign** with automatic **System** (Windows Light/Dark), **Dark** and **Light** themes.
- **Cleaner layout** — removed `CLOUD` / `Tapo Cloud` pills, redundant `Cameras` heading and `SD · Low memory` text.
- **Expandable grid button** — click the layout pill (e.g. `3×2`) to animate out `1×1`, `2×2`, `3×2` and `3×3` choices.
- **Top-right status badges** — `LIVE` / `DEMO` / `REC MM:SS` now sit in the top-right above resolution and FPS so camera date/time OSDs in the top-left stay clear.
- **Drag-to-swap order** — drag grid tiles or sidebar rows to swap camera positions (persisted as SHA-256 digests, reversible via **Reset order**).
- **Hover-to-pause** on Windows with optional **Settings → Remember paused cameras** (disabled on TV; Android TV uses remote-friendly OSD controls).
- **Screenshot (PNG) & MP4 recording** — saves directly to **Desktop** on Windows and **`Download/WinTapo`** on Android TV.
- **M3 switches** for Privacy mode (confirms before turning on), Status LED and Manage cameras.
- **Portable-only Windows edition** — the redundant Setup installer has been removed. Only `WinTapo-v0.2.0-Windows-x64-Portable.zip` and `WinTapo-TV-v0.2.0-arm.apk` are shipped.

## Get started on Windows

- Extract **`WinTapo-v0.2.0-Windows-x64-Portable.zip`** and run `WinTapo.exe`. Compare your download with `SHA256SUMS.txt` using `Get-FileHash`.
- Choose **Try the offline demo** to explore synthetic footage, drag-to-swap, expandable grid layouts, hover-to-pause, PNG screenshots and MP4 recording without credentials.
- To view your own cameras, sign in with your TP-Link ID and choose 2FA via the Tapo app or email.
- **English (UK)** is the default. Switch to **Bahasa Indonesia** at sign-in, in **Settings**, or by pressing **Ctrl+L**.

| Focus view in demo mode |
|---|
| ![Focused camera with M3 Expressive controls](test-results/player-en-GB.png) |

## Android TV (v0.2.0 pre-release)

- Built for low-RAM televisions (1 GB target), using Android `MediaCodec` with one SD stream at a time and zero active decoders on the 3-column camera grid.
- Press **OK** while watching to open the floating remote OSD (`Prev`, `Pause/Resume`, `Screenshot`, `Record/Stop`, `Next`, `Back`). Saves captures to **`Download/WinTapo`** with zero extra storage permissions (`INTERNET` only).
- See [tv/README.md](tv/README.md) for USB installation instructions and limitations. Physical TV playback and RAM measurements are still pending.

## Adding another camera

Pair it in the official Tapo app with the same account. WinTapo syncs automatically on sign-in, session restore, every 5 minutes while active, on window focus (after 30 s), and immediately via **Sync**. Online cameras appear before offline cameras. **Ctrl+click** sidebar rows to show a custom subset; right-click or use **Manage** to hide cameras locally on this laptop.

## Account privacy

Passwords and 2FA codes are never written to disk. **Keep me signed in** stores the session token in Windows Credential Manager (`WinTapo/Tapo/v1`). Local preferences under `%LOCALAPPDATA%\WinTapo\` store language, theme, remember-paused preference, and SHA-256 digests only. Public screenshots use generated footage only.

## Build on Windows x64

```powershell
.\Build.ps1 -Test -Package
# Once dependencies are cached
.\Build.ps1 -Test -Package -Offline
```

The script compiles `WinTapo.exe`, stages the guide and licence notices, and creates `dist\WinTapo-v0.2.0-Windows-x64-Portable.zip` plus `dist\SHA256SUMS.txt`.

## Bahasa Indonesia

WinTapo kini tersedia dalam **2 versi saja**: **Windows x64 Portable** dan **Android TV**. Ekstrak ZIP portabel lalu jalankan `WinTapo.exe`. Tekan **Ctrl+L** untuk mengganti bahasa antara **English (UK)** dan **Bahasa Indonesia**, atau ubah tema (**Sistem / Gelap / Terang**) di **Pengaturan**. Panduan lengkap ada di [UserGuide.html](UserGuide.html) dan [tv/README.md](tv/README.md).

## Licence and credits

[MIT](LICENSE). Builds on [Tapo Camera Desktop](https://github.com/Dhananjay-JSR/tapo-camera-desktop), [Topo](https://github.com/filirnd/topo) and [go2rtc](https://github.com/AlexxIT/go2rtc). See [third-party notices](licenses/). Tapo and TP-Link are trademarks of their respective owners.
