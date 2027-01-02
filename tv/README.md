# WinTapo TV v0.6.0 · Android TV preview

[Download the TV APK](https://github.com/twtindo-cmyk/WinTapo/releases/download/tv-v0.6.0/WinTapo-TV-v0.6.0-arm.apk) · [Release notes and checksum](https://github.com/twtindo-cmyk/WinTapo/releases/tag/tv-v0.6.0) · [Windows Portable edition](../README.md) · [Android phones](../mobile/README.md) · [Changelog](../CHANGELOG.md#tv-v060)

WinTapo TV is an independent, lightweight Tapo viewer designed for TV remotes and low-memory Android TVs (1 GB RAM target). Physical TV testing is still pending. The APK supports ARMv7 and ARM64 with Android 7.0 or later.

## Moving to the new TV app

![White WinTapo TV banner with the new lens](../test-results/tv-banner.png)

The package is now **`com.gantech.wintapo.tv`**, aligned with the phone edition. Android treats this as a [separate installation](https://developer.android.com/google/play/app-updates) from `io.wintapo.tv`. The new app keeps the TV signing certificate and uses version code 6. The Java name of the shared player can still appear as `io.wintapo.tv.MainActivity` in diagnostics.

1. Install the v0.6.0 TV APK. The previous app can stay installed while you check the new one.
2. Choose the new white banner, sign in again and confirm playback. The old session and preferences stay in the old app.
3. On Android TV 7–9, copy important captures from the old app’s `Android/data/io.wintapo.tv/files/Download/WinTapo` folder before removing it. Android [deletes app-specific files on uninstall](https://developer.android.com/training/data-storage/app-specific). Android 10 and later use shared Downloads.
4. Once your files and playback are confirmed, you can remove the old version.

## Remote controls

Press **OK** while watching, choose **Zoom** and confirm to start at 200%. Use the D-pad to pan within the picture. Press **OK** for 10 percentage point steps with **Left / Right** between 100% and 400%. Press **OK** again to pan. **Back** resets the view before returning to normal playback. While zoom mode is active the arrows stay with the current camera. Zoom is local to the screen and keeps the full image in captures.

## Camera list

![WinTapo TV catalogue rendered with sample devices](../test-results/tv-catalogue.png)

- Camera cards show the model, hardware revision and availability separately. The original model still goes to the camera service. Missing versions stay hidden.
- Google Sans Flex is bundled with the APK. Settings and confirmation dialogs use the same dark surfaces and remote focus indicators as the viewer.
- The status badge has its own width. Capture names distinguish rapid saves. Incomplete downloads are cleaned up after a failed write.
- The TV catalogue uses no video decoder until you select a camera. TV keeps one SD feed for the 1 GB memory target. For a live multi-camera grid, use the [phone](../mobile/README.md) or [Windows](../README.md) edition.

The image is a host render with synthetic camera entries.

## Install and check playback

1. Compare `Get-FileHash .\WinTapo-TV-v0.6.0-arm.apk` with the entry in `SHA256SUMS.txt` from the same release.
2. Copy the APK to a USB drive and open it with a file manager on your TV. Enable unknown-source install temporarily for that file manager only, then turn it off again.
3. Open **WinTapo TV**, select **Try offline demo** first, and test **OK** to open the remote OSD, **Screenshot**, **Record/Stop** and **Pause/Resume**.
4. Sign in with your TP-Link ID (email or Tapo app 2FA). **Stay signed in** stores an encrypted session in Android Keystore locally on the TV.
5. On the camera grid, use D-pad arrows + **OK** to watch. While watching with the OSD hidden, **Left / Right** switches cameras and **OK / Up / Down** opens the OSD. **Back** saves any active recording and returns to the list.
6. PNG screenshots require Android 8 or later. Silent MP4 recordings begin with the next keyframe. Allow a few seconds before stopping. Captures go to **Download/WinTapo** on Android 10 or later and to the app’s Downloads folder on older versions. Copy captures from that app folder before uninstalling.

## Panduan Bahasa Indonesia

Versi TV v0.6.0 memakai package baru, `com.gantech.wintapo.tv`. Versi ini terpasang berdampingan dengan yang lama. Pilih banner putih, masuk lagi dan cek video. Salin rekaman penting dari folder khusus aplikasi lama sebelum menghapusnya, terutama di Android TV 7–9.

Kirim **`WinTapo-TV-v0.6.0-arm.apk`** dari HP ke TV atau salin lewat flashdisk. Buka berkasnya dari pengelola file TV. Aktifkan izin pemasangan hanya untuk aplikasi pengelola file itu lalu matikan kembali setelah selesai.

Nama, model, versi perangkat keras, dan status kini tampil di kartu kamera. Buka **WinTapo TV**, pilih **Bahasa Indonesia**, lalu coba **Coba demo offline**. Saat menonton, tekan **OK** di remote untuk memunculkan menu bawah (**Sebelumnya**, **Jeda/Lanjut**, **Tangkapan**, **Rekam/Stop**, **Zoom**, **Lanjut**, **Kembali**). Pilih **Zoom** untuk memperbesar ke 200%. Tombol arah menggeser gambar. Tekan **OK** untuk mengubah skala dengan tombol kiri dan kanan, lalu **Kembali** untuk mengatur ulang. Buka **Setelan** untuk menyegarkan daftar kamera secara manual, berganti bahasa, atau keluar. Tangkapan layar PNG membutuhkan Android 8 atau lebih baru. PNG dan rekaman MP4 tanpa suara tersimpan di **Download/WinTapo** pada Android 10 ke atas atau di folder unduhan aplikasi pada versi sebelumnya. Aplikasi tetap hanya meminta izin **INTERNET**, satu video SD aktif dalam satu waktu, tanpa suara/PTZ/grid multi-kamera agar ringan di TV RAM 1 GB.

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

Video only (no audio, talk, PTZ or microSD playback). One SD H.264 stream at a time via Android `MediaCodec`. Host checks verify both ARM ABIs, v2/v3 APK signatures, ZIP and ARM64 16 KiB segment alignment, Leanback launcher and DEX classes, `INTERNET`-only permission, JNI exports, H.264 IDR/SPS/PPS parsing, Back navigation, pause and foreground rules and Rust tests. The [host tests](../mobile/tests/host/README.md) also cover the TV catalogue, settings, zoom mode, panning, step changes and Back. Physical TV performance and RAM usage still require on-device verification.

[Licence](../LICENSE) · [Dependency notices](THIRD-PARTY.txt) · [Google Sans Flex licence](../licenses/GoogleSansFlex-OFL.txt) · [Upstream credits](../licenses/)
