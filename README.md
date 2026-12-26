# WinTapo

An independent Tapo camera viewer for **Windows x64** with a lightweight **Android TV preview**. It uses Tapo Cloud at home and away. No home server, port forwarding, emulator or FFmpeg installation is required. TP-Link does not maintain this project. The unofficial cloud interface can change.

[Download for Windows](https://github.com/twtindo-cmyk/WinTapo/releases/tag/v0.1.0) · [User guide / Panduan](UserGuide.html) · [Test results](test-results/Hasil-uji.md) · [Design notes](docs/Design.md)

[Android TV preview](https://github.com/twtindo-cmyk/WinTapo/releases/tag/tv-v0.1.0-alpha.1) · [TV installation and remote controls / Panduan TV](tv/README.md)

The Android TV APK uses the same Rust cloud core with Android's video decoder. It requests one SD feed at a time and supports ARMv7 and ARM64. Try the offline demo first. Live playback and RAM use on a physical TV still need verification.

![Six-tile layout showing five synthetic feeds](test-results/five-sd-en-GB.png)

## Get started on Windows

- **Setup.exe** installs for the current user under `%LOCALAPPDATA%\Programs\WinTapo`. You can create shortcuts and uninstall from Windows Settings.
- **Portable.zip** opens without installation. Extract the ZIP and run `WinTapo.exe`. Both versions use the same Windows profile for preferences and saved sessions. The executables are unsigned. Compare your download with the release's `SHA256SUMS.txt` using `Get-FileHash`.
- Choose **Try the offline demo** to explore synthetic feeds without credentials. To view your own cameras, use your TP-Link ID and choose verification via the Tapo app or email.
- **English (UK)** is the default. Choose **Bahasa Indonesia** at sign-in or in Settings, or press **Ctrl+L**. Your camera names remain unchanged.

## Adding another camera

Pair it in the official Tapo app with the same account. Sign-in and session restore fetch the catalogue. With automatic sync enabled, WinTapo checks every five minutes while not minimised, on returning to the window at least 30 seconds after the last sync, and every minute if an offline tile is visible. **Sync** refreshes immediately. Clear any search, then check subsequent pages. Discovery does not guarantee support for a new model's codec or controls.

Choose 1, 4, 6 or 9 tiles per page. Open one camera to request HD and stop other decoders. Use **Space** to pause viewing, **←** and **→** to turn pages, **F11** for full screen and **Esc** to step back. Five or six SD feeds are a useful starting point on an 8 GB laptop. Six actual feeds used 97–109 MiB of private working set in an earlier test. Results vary with camera resolution and firmware.

| Live controls in demo mode | Setup |
|---|---|
| ![Focused camera](test-results/player-en-GB.png) | ![Installer](test-results/installer-en-GB.png) |

## Supported features and limits

- H.264 live view, listening, push-to-talk, pan/tilt on compatible cameras, status LED, privacy mode and microSD playback. Available actions depend on the device and your permissions. Shared cameras are labelled.
- Earlier cloud tests covered C100, C200 and C500, plus read-only viewing and playback on a shared C520WS. Talk transport was tested with silent packets. Room acoustics and audible speaker output need a listener.
- Windows requires a working OpenGL 3.3 driver. The reference machine used Windows 11 x64. No cloud service availability or frame rate is guaranteed.

## Account privacy

The app does not save your password or verification code. **Keep me signed in** saves the session token, terminal identifier and cloud endpoints in Windows Credential Manager. Use **Sign out** to remove the remembered session before handing over your device. Removing the portable folder or uninstalling leaves the remembered session intact. The language choice is stored separately in `%LOCALAPPDATA%\WinTapo\language.txt`.

Only use cameras you are authorised to access. Do not attach account details, device IDs, live images or unfiltered logs to bug reports. The public screenshots here use generated imagery.

## Build on Windows x64

Use stable Rust with rustfmt, the matching C/C++ toolchain and NASM. The release was built with Rust 1.101.0 and LLVM-MinGW. For MSVC use the Visual Studio native build tools. The optional sibling toolchain folder used by the script is local to development.

```powershell
.\Build.ps1 -Test -Setup
# Once all dependencies are cached
.\Build.ps1 -Test -Setup -Offline
```

The script stages the current executable, licences and guide, then creates both packages and a SHA-256 manifest in `dist`. Run `.\Build.ps1 -OnlineCheck` for an optional credential-free gateway check. See [reproduction steps](test-results/Hasil-uji.md) for the offline UI and memory checks.

## Bahasa Indonesia

Pasang versi Setup atau ekstrak versi Portable dan buka **WinTapo.exe**. Untuk mengganti bahasa, tekan **Ctrl+L** atau buka **Settings → Language**. Daftarkan kamera baru di aplikasi resmi Tapo dengan TP-Link ID yang sama, lalu klik **Sinkron**. Panduan dua bahasa tersedia di [UserGuide.html](UserGuide.html).

## Licence and credits

[MIT](LICENSE). The cloud, transport, audio and rendering code builds on [Tapo Camera Desktop](https://github.com/Dhananjay-JSR/tapo-camera-desktop). [Topo](https://github.com/filirnd/topo) and [go2rtc](https://github.com/AlexxIT/go2rtc) informed the compatibility work. See [third-party notices](licenses/). Tapo and TP-Link are trademarks of their respective owners.
