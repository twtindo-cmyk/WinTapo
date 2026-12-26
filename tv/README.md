# WinTapo TV

[Download the Android TV preview](https://github.com/twtindo-cmyk/WinTapo/releases/tag/tv-v0.1.0-alpha.1) · [Windows edition](../README.md)

WinTapo TV is an independent, video-only Tapo viewer built for TV remotes. It targets low-memory Android TVs. It has **not been run on the target television yet**. The APK supports ARMv7 and ARM64 with Android 7.0 or later. This is a direct download, separate from Google Play.

## Install and check playback

1. Download the APK and the SHA-256 file from the same GitHub release. On Windows use `Get-FileHash .\WinTapo-TV-v0.1.0-alpha.1-arm.apk` and compare the digest.
2. Copy the APK to a USB drive. Open it with a file manager on your TV. If prompted, allow installation from that file manager for this installation, then disable that permission again. The TV must allow sideloading. Keep Google Play Protect enabled.
3. Open **WinTapo TV** from the TV apps list. Choose **Try offline demo** before signing in. The progress marker in the lower right moves as the decoder renders the sample frames. Press Back to return to sign-in.
4. Choose email or Tapo app verification, enter your own TP-Link ID and sign in. **Stay signed in** is optional. This TV has a separate session from the Windows client. On a shared TV, anyone with the remote can view a remembered account. Use **Sign out** to remove it.
5. Choose a camera with Up / Down and OK. Left / Right changes cameras, Back opens the catalogue and Home stops streaming. When an error appears, OK retries. The language button switches between English (UK) and Bahasa Indonesia.
6. Pair new cameras in the official Tapo app with the same account. Select **Sync** or leave the catalogue open. Automatic refresh runs every five minutes on the list, and waits while a video is playing.

The app requests SD. The camera controls the delivered resolution. A model can be visible in the catalogue yet return an unsupported codec. H.265, audio, talk, PTZ, recorded clips and a multi-camera grid are outside this preview. No real account or footage is bundled.

## Panduan Bahasa Indonesia

Salin APK rilis ke flashdisk. Buka lewat pengelola file TV. Kalau TV meminta izin pemasangan dari sumber tersebut, aktifkan hanya untuk pengelola file itu dan matikan lagi sesudahnya. Buka **WinTapo TV**, pilih **Bahasa Indonesia**, lalu **Coba demo offline**. Pastikan indikator di kanan bawah bergerak.

Masuk dengan TP-Link ID milikmu. Pilih kode lewat email atau aplikasi Tapo. Pilihan **Ingat sesi** berlaku khusus untuk TV ini. Pengguna remote lain bisa membuka kamera kalau sesi disimpan. Tekan **OK** untuk menonton, **kiri/kanan** untuk beralih kamera, dan **Kembali** untuk membuka daftar. **Sinkron** memuat kamera baru. Rilis ini hanya menampilkan satu video tanpa suara. Kinerja pada TV dengan RAM 1 GB belum diukur.

## Implementation and limits

Rust handles authentication, paging, relay transport, cancellation and MPEG-TS demultiplexing. A small Java activity uses Android views, a recycled list and one MediaCodec decoder with direct Surface output. The app requests no large heap, camera, microphone or shared-storage access. The only manifest permission is INTERNET. A single serial worker prevents two decoders from running together. Stream generation numbers discard obsolete work after channel changes or Home. The app does not depend on the Windows client, a phone mirror or a server at home.

If requested, the session is encrypted using a device-local Android Keystore key. The app disables backup and excludes the sign-in fields from saved instance state. Screenshots are blocked in the TV viewer. Passwords and verification codes are not saved. Live video is not recorded to disk.

## Build on Windows

Install JDK 17, Rust with rustfmt, a C compiler for host checks, Android SDK platform 35, Build Tools 35.0.0 and NDK r27c. Run the following in the `tv` directory with PowerShell. Set JAVA_HOME and ANDROID_HOME to your installed JDK and SDK.

```powershell
rustup target add aarch64-linux-android armv7-linux-androideabi
$env:ANDROID_NDK_HOME = "$env:ANDROID_HOME\ndk\27.2.12479018"
$env:ANDROID_JAR = "$env:ANDROID_HOME\platforms\android-35\android.jar"
$env:ANDROID_BUILD_TOOLS = "$env:ANDROID_HOME\build-tools\35.0.0"
.\Build-TV.ps1
.\Verify-TV.ps1
```

The build uses a separate Cargo workspace to keep desktop dependencies out of the APK. Dependencies are pinned. Use `-Offline` after caching them. Run `.\Notices.ps1` after changing the Rust graph. Local builds create a new private signing key in the current user's local application data. Keep that key and its Windows-protected password file private. Android updates require the same signing identity. A locally signed build cannot update the published APK in place.

## Verification

The build checks both ARM libraries, APK signing schemes v2 and v3, ZIP alignment, the TV launcher, internet-only permissions and JNI exports. Host tests exercise session rejection, stale stream cancellation and the Java-to-Rust bridge. A Java test reads 360 generated access units across 360p and 1080p. These checks do not measure Android video decoding or RAM. On a physical TV, verify the demo first, then watch SD for ten minutes, switch cameras repeatedly and try Home and resume. If reporting an issue, include the TV model, Android version and the step that failed. Omit account details, camera identifiers and footage.

[Licence](../LICENSE) · [Dependency notices](THIRD-PARTY.txt) · [Upstream credits](../licenses/)
