# WinTapo TV (v0.3.0)

[Download Android TV v0.3.0 APK](https://github.com/twtindo-cmyk/WinTapo/releases/tag/tv-v0.3.0) · [Windows Portable edition](../README.md) · [Android phones](../mobile/README.md) · [Changelog](../CHANGELOG.md#tv-v030)

WinTapo TV is an independent, lightweight Tapo viewer designed for TV remotes and low-memory Android TVs (1 GB RAM target). It has **not been tested on the physical Changhong TV yet**. The APK supports ARMv7 and ARM64 with Android 7.0 or later.

## What's new in v0.3.0

- Open **Settings** to refresh the camera list manually, switch between English and Bahasa Indonesia or sign out. The camera list loads at sign-in or session restore. There is no timer for camera discovery.
- Recordings with a complete keyframe are finalised before the decoder shuts down after a stream interruption.
- The TV build keeps its existing application ID, **io.wintapo.tv**, and TV launcher. The phone release has its own package, launcher and signing key.

## Install and check playback

1. Download `WinTapo-TV-v0.3.0-arm.apk` and `SHA256SUMS.txt` from the same GitHub release. Verify with `Get-FileHash .\WinTapo-TV-v0.3.0-arm.apk`.
2. Copy the APK to a USB drive and open it with a file manager on your TV. Enable unknown-source install temporarily for that file manager only, then turn it off again.
3. Open **WinTapo TV**, select **Try offline demo** first, and test **OK** to open the remote OSD, **Screenshot**, **Record/Stop** and **Pause/Resume**.
4. Sign in with your TP-Link ID (email or Tapo app 2FA). **Stay signed in** stores an encrypted session in Android Keystore locally on the TV.
5. On the camera grid, use D-pad arrows + **OK** to watch. While watching with the OSD hidden, **Left / Right** switches cameras and **OK / Up / Down** opens the OSD. **Back** saves any active recording and returns to the list.
6. PNG screenshots require Android 8 or later. Silent MP4 recordings begin with the next keyframe. Allow a few seconds before stopping. Captures go to **Download/WinTapo** on Android 10 or later and to the app’s Downloads folder on older versions.

## Panduan Bahasa Indonesia

Salin **`WinTapo-TV-v0.3.0-arm.apk`** ke flashdisk lalu buka dari pengelola file TV. Aktifkan izin pemasangan hanya untuk aplikasi pengelola file itu lalu matikan kembali setelah selesai.

Buka **WinTapo TV**, pilih **Bahasa Indonesia**, lalu coba **Coba demo offline**. Saat menonton, tekan **OK** di remote untuk memunculkan menu bawah (**Sebelumnya**, **Jeda/Lanjut**, **Tangkapan**, **Rekam/Stop**, **Lanjut**, **Kembali**). Buka **Setelan** untuk menyegarkan daftar kamera secara manual, berganti bahasa, atau keluar. Tangkapan layar PNG membutuhkan Android 8 atau lebih baru. PNG dan rekaman MP4 tanpa suara tersimpan di **Download/WinTapo** pada Android 10 ke atas atau di folder unduhan aplikasi pada versi sebelumnya. Aplikasi tetap hanya meminta izin **INTERNET**, satu video SD aktif dalam satu waktu, tanpa suara/PTZ/grid multi-kamera agar ringan di TV RAM 1 GB.

## Build on Windows

Set `JAVA_HOME` to JDK 17 and `ANDROID_HOME` to your Android SDK folder. Use `-Offline` on the build command if the Rust dependencies are already cached.

```powershell
rustup target add aarch64-linux-android armv7-linux-androideabi
$env:ANDROID_NDK_HOME = "$env:ANDROID_HOME\ndk\27.2.12479018"
$env:ANDROID_JAR = "$env:ANDROID_HOME\platforms\android-36\android.jar"
$env:ANDROID_BUILD_TOOLS = "$env:ANDROID_HOME\build-tools\35.0.0"
.\Build-TV.ps1
.\Verify-TV.ps1
```

## Limits and verification

Video only (no audio, talk, PTZ or microSD playback). One SD H.264 stream at a time via Android `MediaCodec`. Host checks verify both ARM ABIs, v2/v3 APK signatures, ZIP and ARM64 16 KiB segment alignment, Leanback launcher and DEX classes, `INTERNET`-only permission, JNI exports, H.264 IDR/SPS/PPS parsing, Back navigation, pause and foreground rules and Rust tests. Physical TV performance and RAM usage still require on-device verification.

[Licence](../LICENSE) · [Dependency notices](THIRD-PARTY.txt) · [Upstream credits](../licenses/)
