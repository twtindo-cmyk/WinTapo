# WinTapo Mobile v0.6.0 · Android preview

[Download the ARM64 APK](https://github.com/twtindo-cmyk/WinTapo/releases/download/mobile-v0.6.0/WinTapo-Mobile-v0.6.0-arm64.apk) · [Release notes and checksum](https://github.com/twtindo-cmyk/WinTapo/releases/tag/mobile-v0.6.0) · [Windows](../README.md) · [Android TV](../tv/README.md) · [Changelog](../CHANGELOG.md#mobile-v060)

Watch up to **six cameras at once** on a touchscreen phone with **64-bit ARM Android 9 or later**. The APK targets Android 16 (API 36) and declares no maximum SDK. It contains only the `arm64-v8a` native library. A phone running a 32-bit Android system cannot install this edition, even if its processor is 64-bit.

The package `com.gantech.wintapo.mobile` installs alongside TP-Link Tapo. WinTapo has its own sign-in and settings. The signing certificate matches the public v0.4.0 and the local v0.5.0 APKs. Install the Mobile APK directly over either release to keep your settings.

## Arrange cameras

<p align="center">
  <img src="../test-results/mobile-order.png" alt="A selected camera, position indicators and drag grips in the editing grid" width="38%">
  <img src="../test-results/mobile-order-list.png" alt="The list includes cameras on both pages, with a small still for recently viewed feeds" width="38%">
</p>

1. Hold an unzoomed picture until the position numbers appear. The phone uses its normal long-press delay and haptic settings. Drag onto a second camera, then release. Only the pair changes places.
2. To avoid dragging, lift your finger after the hold and tap a destination. You can also open the grid menu beside **Overview → Arrange cameras**, then tap two cameras. Tap the selected camera again to clear the selection.
3. For another page, select a camera and use the arrows or **List**. Tap a second camera or drag a list grip. The list uses stills from recently viewed feeds and a camera symbol for others. Going back to **Grid** resumes previews. The list opens no additional streams.
4. Tap **Undo** to reverse a swap, **Cancel** to discard the draft or **Save** to keep it. Back from the list returns to the editing grid. Back from that grid cancels.
5. The phone remembers one order per account across page sizes, restarts and camera refreshes. Offline or renamed cameras keep their positions. New cameras go to the end. The demo has its own order. A magnified picture still pans with one finger. Pinch back to 100% or use the layout menu before rearranging it.

Order is local to this phone. Only account and camera digests are used for the preference. Recently viewed stills stay in memory during editing. Saved sessions from before v0.6.0 lack an account identifier, so a layout saved under one of those sessions lasts until sign-out. To keep your order across future sign-ins, sign in once on v0.6.0 before arranging cameras.

## Launcher icon

![Full colour and two sample themed palettes from the APK](../test-results/launcher.png)

The default adaptive icon has a white background. On Android 13 or newer, enable **Themed icons** in your launcher's wallpaper or appearance settings if available. The launcher can then tint the [monochrome artwork](https://developer.android.com/develop/ui/compose/system/icon_design_adaptive) using your wallpaper. The exact colours and whether an app drawer follows the theme depend on the launcher. **Settings → Theme** controls the app's light and dark appearance independently.

## Camera grid

<p align="center">
  <img src="../test-results/mobile-portrait.png" alt="Dark overview in English with six camera previews" width="38%">
  <img src="../test-results/mobile-light-id.png" alt="Light overview in Indonesian with six camera previews" width="38%">
</p>

These [Android 16 host renders](../test-results/Hasil-uji.md#android-builds) show frames decoded from the bundled demo. Actual camera names, availability and resolution depend on your account.

The normal grid keeps the picture clear. The dot, model and received resolution appear below the camera name. The header counts active cameras. A pause, a failed connection or an offline camera replaces the image with a message. On tall screens the grid redistributes spare space between rows, with the page controls just inside the system insets.

1. Open the grid button beside **Overview** to choose 1, 2, 4 or 6 cameras per page. The app remembers the layout. The maximum depends on the phone’s H.264 decoder. Choose fewer tiles if the decoder is busy, the phone gets warm or you want to save data.
2. Tap **Pause** beside a camera name to pause just that preview. **Pause all** keeps individual pauses when you resume. A dropped stream retries twice. Tap the retry icon to try again.
3. Tap the name to see the model, hardware version and decoded dimensions when available. **HW** is the hardware revision. WinTapo leaves it out when unknown.
4. Tap a picture to open the player. Back returns to the selected camera’s page. Rotate the phone to move the controls to the side. Very narrow windows and large text can require scrolling. Fully hidden pictures stop streaming.
5. Pinch on a picture to zoom from 100% to 400%. Drag to pan. This works independently on each preview and in the player. Pinch back to 100%, or tap the percentage in the player. Captures keep the original view.
6. Open **Settings** to change language or theme, sign out or refresh the list after adding cameras in Tapo. The theme can follow the system or stay dark or light.

![Three columns and two rows of demo cameras in landscape](../test-results/mobile-landscape.png)

## First use

1. Compare `Get-FileHash .\WinTapo-Mobile-v0.6.0-arm64.apk` with the entry in `SHA256SUMS.txt` from the same release.
2. Copy the APK to your phone and open it in the file manager. If prompted, allow installations from that file manager and turn the setting off again afterwards.
3. Select **Try offline demo** to explore the grid and the player without signing in. Eight example cameras share six synthetic scenes. The demo has no audio.
4. Sign in with your TP-Link ID. Verification can use email or the Tapo app. **Stay signed in** saves a session encrypted with an Android Keystore key. The password and verification code are never saved.

## Playback and capture

![Demo player with controls in one row on a wide screen](../test-results/mobile-player.png)

- Grid previews request SD and start muted. Tap the player to show or hide controls. **SD / HD** requests a different stream. The badge reports the actual frame height. Cameras may return the same quality at both settings. If HD is unsupported, switch back to SD.
- **Listen / Mute** controls G.711 camera sound. Changing cameras or quality, pausing or leaving the app stops sound. WinTapo Mobile never opens the phone microphone.
- **Photo** saves a PNG. **Record / Stop** saves a silent MP4. Allow time for the next keyframe. Changing the stream or leaving the player finalises the recording. **Pause** closes the stream and **Resume** reconnects.
- **Android 10+** saves to `Download/WinTapo` in shared storage.
- **Android 9** saves under `Android/data/com.gantech.wintapo.mobile/files/Download/WinTapo` in the app’s external files directory. Copy important captures elsewhere before uninstalling. Android [removes app-specific files](https://developer.android.com/training/data-storage/app-specific) during uninstall.

## Panduan ringkas

Buka **WinTapo-Mobile-v0.6.0-arm64.apk** di HP ARM64 mulai Android 9. WinTapo bisa dipasang berdampingan dengan Tapo. Pilih **Indonesia** lalu **Coba demo offline** atau masuk dengan akun TP-Link.

- Tampilan awal memuat hingga enam kamera SD tanpa suara. Tombol grid memilih 1, 2, 4, atau 6 kamera sesuai kemampuan HP. Pilih lebih sedikit kamera untuk menghemat kuota.
- Nama, model dan resolusi tampil di bawah gambar. Renggangkan atau rapatkan dua jari untuk mengatur zoom, lalu geser dengan satu jari. Ketuk persentase di pemutar untuk kembali ke 100%.
- Ketuk gambar untuk membuka pemutar, atau ketuk nama kamera untuk melihat versi perangkat keras. Tombol kembali membawa kamu ke halaman kamera yang dipilih.
- Pada zoom 100%, tahan gambar sampai nomor posisi muncul, lalu seret ke kamera tujuan. Bisa juga pilih **Atur urutan** dari menu grid dan ketuk dua kamera. Gunakan **Daftar** untuk menukar kamera antarhalaman. **Urungkan** membalik satu langkah, **Batal** membuang perubahan, dan **Simpan** mengingat urutan di HP ini.
- Kamera offline tetap di tempatnya dan kamera baru masuk di akhir. Bila masih memakai sesi yang disimpan sebelum v0.6.0, masuk ulang sekali sebelum mengatur kamera agar susunan tetap dikenali setelah keluar akun.
- Di Android 13 atau lebih baru, aktifkan **Ikon bertema** bila tersedia di pengaturan launcher. Warna ikon mengikuti wallpaper. Jika tidak aktif, ikon tampil dengan latar putih.
- Ketuk video untuk melihat kontrol. **Dengar** menyalakan suara kamera. **Foto** menyimpan PNG dan **Rekam** menyimpan MP4 tanpa suara.
- Android 10 ke atas memakai **Download/WinTapo**. Android 9 memakai folder unduhan milik aplikasi. Salin file penting sebelum menghapus aplikasi.
- Buka **Setelan** untuk mengganti tema atau bahasa, memperbarui daftar kamera secara manual, atau keluar.

## Build and verify on Windows

Use JDK 17, Android SDK Platform 36, Build Tools 35 or later, NDK r27c and Rust with the Android ARM64 target. Set `JAVA_HOME` and `ANDROID_HOME` first. The build shares the Rust/JNI bridge and Android components in [tv](../tv).

```powershell
rustup target add aarch64-linux-android
$env:ANDROID_NDK_HOME = "$env:ANDROID_HOME\ndk\27.2.12479018"
$env:ANDROID_JAR = "$env:ANDROID_HOME\platforms\android-36\android.jar"
$env:ANDROID_BUILD_TOOLS = "$env:ANDROID_HOME\build-tools\35.0.0"
.\Build-Mobile.ps1
.\Verify-Mobile.ps1
```

Use `-Offline` on the build command when the Rust dependency cache is ready. The build creates or reuses a device-local signing key outside this repository. Updates must use the same key. The verification script checks signatures, checksums, manifest, DEX, ARM64 ELF alignment for 16 KiB pages, JNI, H.264 samples, G.711 decoding, video sizing and navigation logic without connecting to a camera or installing anything on a phone.

For optional Android framework tests and renders, see [host testing](tests/host/README.md).

## Preview limits

The APK and Android interface were tested on a laptop. Physical devices still need checks for live sign-in, hardware decoding, audio output, gestures, heat, bandwidth and real capture destinations. The only declared permission is `android.permission.INTERNET`. Talk, PTZ and microSD playback are Windows features.

[Licence](../LICENSE) · [Dependency notices](../tv/THIRD-PARTY.txt) · [Google Sans Flex licence](../licenses/GoogleSansFlex-OFL.txt) · [Upstream credits](../licenses/)
