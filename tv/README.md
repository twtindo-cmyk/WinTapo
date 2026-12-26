# WinTapo TV (v0.2.0)

[Download Android TV v0.2.0 APK](https://github.com/twtindo-cmyk/WinTapo/releases/tag/tv-v0.2.0) · [Windows Portable edition](../README.md)

WinTapo TV is an independent, lightweight Tapo viewer designed for TV remotes and low-memory Android TVs (1 GB RAM target). It has **not been tested on the physical Changhong TV yet**. The APK supports ARMv7 and ARM64 with Android 7.0 or later.

## What's new in v0.2.0

- **Dark Material 3 Expressive 10-ft UI** with a 3-column camera grid (zero active decoders on the menu), pill buttons, focus ring and subtle scale animation.
- **Top-right status badges** (`LIVE · SD`, `DEMO`, `PAUSED`, `● REC MM:SS`) so the camera's top-left timestamp stays unobstructed.
- **Remote-friendly OSD** (no hover required): press **OK** while watching to toggle `◀ Prev`, `Pause/Resume`, `Screenshot`, `Record/Stop`, `Next ▶` and `Back`.
- **Screenshot (PNG) & MP4 recording** saved to **`Download/WinTapo`** via `MediaStore.Downloads` on Android 10+ (app Downloads directory on Android 7–9) — **still `INTERNET` permission only**.
- **Pause frees RAM**: pausing on TV stops the stream completely until you press **Resume**.

## Install and check playback

1. Download `WinTapo-TV-v0.2.0-arm.apk` and `SHA256SUMS.txt` from the same GitHub release. Verify with `Get-FileHash .\WinTapo-TV-v0.2.0-arm.apk`.
2. Copy the APK to a USB drive and open it with a file manager on your TV. Enable unknown-source install temporarily for that file manager only, then turn it off again.
3. Open **WinTapo TV**, select **Try offline demo** first, and test **OK** to open the remote OSD, **Screenshot**, **Record/Stop** and **Pause/Resume**.
4. Sign in with your TP-Link ID (email or Tapo app 2FA). **Stay signed in** stores an encrypted session in Android Keystore locally on the TV.
5. On the camera grid, use D-pad arrows + **OK** to watch. While watching with the OSD hidden, **Left / Right** switches cameras and **OK / Up / Down** opens the OSD. **Back** saves any active recording and returns to the list.

## Panduan Bahasa Indonesia

Salin **`WinTapo-TV-v0.2.0-arm.apk`** ke flashdisk lalu buka dari pengelola file TV. Aktifkan izin pemasangan hanya untuk aplikasi pengelola file itu lalu matikan kembali setelah selesai.

Buka **WinTapo TV**, pilih **Bahasa Indonesia**, lalu coba **Coba demo offline**. Saat menonton, tekan **OK** di remote untuk memunculkan menu bawah (**Sebelumnya**, **Jeda/Lanjut**, **Tangkapan**, **Rekam/Stop**, **Lanjut**, **Kembali**). Hasil tangkapan layar PNG dan rekaman MP4 tersimpan di folder **`Download/WinTapo`**. Aplikasi tetap hanya meminta izin **INTERNET**, satu video SD aktif dalam satu waktu, tanpa suara/PTZ/grid multi-kamera agar ringan di TV RAM 1 GB.

## Build on Windows

```powershell
rustup target add aarch64-linux-android armv7-linux-androideabi
$env:ANDROID_NDK_HOME = "$env:ANDROID_HOME\ndk\27.2.12479018"
$env:ANDROID_JAR = "$env:ANDROID_HOME\platforms\android-35\android.jar"
$env:ANDROID_BUILD_TOOLS = "$env:ANDROID_HOME\build-tools\35.0.0"
.\Build-TV.ps1 -Offline
.\Verify-TV.ps1
```

## Limits and verification

Video only (no audio, talk, PTZ or microSD playback). One SD H.264 stream at a time via Android `MediaCodec`. `FLAG_SECURE` was removed in `v0.2.0` so `PixelCopy` screenshots work on `SurfaceView`. Host checks verify both ARM ABIs, v2/v3 APK signatures, ZIP alignment, Leanback launcher, `INTERNET`-only permission, JNI exports, H.264 IDR/SPS/PPS parsing and Rust tests. Physical TV performance and RAM usage still require on-device verification.

[Licence](../LICENSE) · [Dependency notices](THIRD-PARTY.txt) · [Upstream credits](../licenses/)
