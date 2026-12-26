# WinTapo Mobile v0.3.0

[Download for Android phones](https://github.com/twtindo-cmyk/WinTapo/releases/tag/mobile-v0.3.0) · [Windows](../README.md) · [Android TV](../tv/README.md) · [Changelog](../CHANGELOG.md#mobile-v030)

This preview is a touch viewer for **ARM64 phones running Android 11 or later**. It targets Android 16 (API 36). Its own package `com.gantech.wintapo.mobile` and separate signing key let it coexist with TP-Link Tapo. Sign in separately in WinTapo. The apps do not share credentials, settings or saved sessions.

## First use

1. Download **WinTapo-Mobile-v0.3.0-arm64.apk** and **SHA256SUMS.txt** from the same release. Compare the APK digest with `Get-FileHash .\WinTapo-Mobile-v0.3.0-arm64.apk` in PowerShell.
2. Copy the APK to the phone, then open it in the file manager. If Android asks to allow installation from this source, enable it for that file manager and turn it off again afterwards.
3. Open **WinTapo** and select **Try offline demo** to check the controls with synthetic footage. The demo has no sound.
4. Sign in with a TP-Link ID. Verification can use email or the Tapo app. **Stay signed in** saves an encrypted session locally using an Android Keystore key. WinTapo does not save the password or verification code.
5. Tap a camera to watch. Tap the picture to show or hide the controls. Rotate the phone to change orientation. **Back** returns to the camera list. **Settings** contains manual camera refresh, language and sign-out.

## Playback and capture

- One H.264 feed plays at a time. **SD / HD** changes the requested stream. The number in pixels shows the actual frame height. Some cameras return the same video at both settings. If HD uses an unsupported codec, switch back to SD.
- **Listen / Mute** controls G.711 camera sound. Audio starts muted and stops on camera changes, quality changes, pause or backgrounding. The app never opens the phone microphone.
- **Photo** saves a PNG. **Record / Stop** saves a video-only MP4. Both go to **Download/WinTapo**. Allow a few seconds for a keyframe before stopping. Changing the stream or leaving playback finalises the recording.
- **Pause** closes the stream. **Resume** reconnects. A stream that was playing before the app went into the background resumes muted when the app returns to the foreground.

## Panduan ringkas

Buka **WinTapo-Mobile-v0.3.0-arm64.apk** di HP ARM64 dengan Android 11 atau lebih baru. WinTapo bisa dipasang berdampingan dengan Tapo. Pilih **Indonesia** lalu **Coba demo offline** untuk mencoba pemutar. Masuk dengan akun TP-Link dan pilih kamera. Ketuk video untuk menampilkan kontrol. **Dengar** menyalakan suara kamera. **Foto** dan **Rekam** menyimpan PNG dan MP4 tanpa suara di **Download/WinTapo**. Buka **Setelan** untuk menyegarkan daftar kamera atau keluar dari akun.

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

## Preview limits

This build has been checked on a laptop only. The POCO F7 and other physical phones still need testing for sign-in, video decoding, audio output, gesture navigation and saving captures. One live view is supported. Talk, PTZ, microSD playback and simultaneous multi-camera video are unavailable on the phone. The only declared permission is `android.permission.INTERNET`.

[Licence](../LICENSE) · [Dependency notices](../tv/THIRD-PARTY.txt) · [Upstream credits](../licenses/)
