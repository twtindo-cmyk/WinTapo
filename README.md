# WinTapo

Watch your **TP-Link Tapo cameras on Windows, an Android phone or Android TV**. See up to **nine live feeds on Windows** or **six on a phone**. On TV, use the remote to watch one camera at a time.

Sign in with your TP-Link ID at home or away. No home server or port forwarding is required. WinTapo is an independent project that uses an unofficial cloud interface. TP-Link does not maintain it.

[What's new](#whats-new-in-v040) · [Full changelog](CHANGELOG.md) · [Bahasa Indonesia](#bahasa-indonesia) · [Test results](test-results/Hasil-uji.md)

## Download v0.4.0

| Edition | Download | Requirements | Release notes and checksum |
|---|---|---|---|
| **Windows Portable** | [ZIP](https://github.com/twtindo-cmyk/WinTapo/releases/download/v0.4.0/WinTapo-v0.4.0-Windows-x64-Portable.zip) | Windows x64 | [Windows v0.4.0](https://github.com/twtindo-cmyk/WinTapo/releases/tag/v0.4.0) |
| **Android phone** · Preview | [APK](https://github.com/twtindo-cmyk/WinTapo/releases/download/mobile-v0.4.0/WinTapo-Mobile-v0.4.0-arm64.apk) | Android 9+, ARM64 | [Mobile v0.4.0](https://github.com/twtindo-cmyk/WinTapo/releases/tag/mobile-v0.4.0) |
| **Android TV** · Preview | [APK](https://github.com/twtindo-cmyk/WinTapo/releases/download/tv-v0.4.0/WinTapo-TV-v0.4.0-arm.apk) | Android TV or Google TV 7+, ARMv7 or ARM64 | [TV v0.4.0](https://github.com/twtindo-cmyk/WinTapo/releases/tag/tv-v0.4.0) |

Compare your download with `SHA256SUMS.txt` from the same release. The Windows executable is unsigned. Both Android previews passed offline checks on a laptop and still need testing on physical devices.

![WinTapo on Windows showing six camera tiles with generated demo footage](test-results/five-sd-en-GB.png)

## What's new in v0.4.0

- **[Android phones](CHANGELOG.md#mobile-v040)** open a live grid after sign-in. Choose 1, 2, 4 or 6 cameras per page, pause a tile or tap a picture for the player. The phone edition now supports ARM64 devices from Android 9.
- **[Windows](CHANGELOG.md#windows-v040)** labels hardware versions in the sidebar, grid, Manage and player. Search by revision or hover over a short label to see the full details.
- **[Android TV](CHANGELOG.md#tv-v040)** gives camera names, hardware details and status their own space. TV still opens one SD stream at a time.
- **All editions** include Google Sans Flex for offline use. A label such as **Model C500 - Hardware version 1.0** describes the camera hardware. Unknown versions are omitted.

![Phone landscape layout with six decoded sample frames and the controls on the left](test-results/mobile-landscape.png)

The phone image is an [Android host render](test-results/Hasil-uji.md#android-builds) with demo frames. [See portrait and light mode](mobile/README.md#camera-grid).

[See every release, feature and fix →](CHANGELOG.md)

## Choose an edition

| Feature | Windows | Android phone | Android TV |
|---|---|---|---|
| Live view | Up to 9 feeds per page | Up to 6 previews¹ | 1 feed |
| Video quality | SD grid, SD or HD in single view | SD grid, SD or HD in single view | SD |
| Audio | Listen and Talk | Listen in single view | Video only |
| Pan/tilt and microSD playback | Supported cameras | — | — |
| PNG screenshots and silent MP4 recordings | Desktop | Downloads² | Downloads² |
| Controls | Mouse and keyboard | Touch | D-pad and OK |

¹ Phone preview capacity depends on the available H.264 decoders, memory, connection and camera availability. Reduce the grid size to use less data.

² TV screenshots require Android 8 or later. Android 10 and later save to `Download/WinTapo`. Android 9 phones and older TVs use the app’s own Downloads folder. Copy those files elsewhere before uninstalling. Features vary with camera model, firmware and account permissions.

## Get started

Try the offline demo to explore the controls without an account. For live video, pair your cameras in the official Tapo app first. Sign in to WinTapo with the same TP-Link ID. If prompted, verify through the Tapo app or email.

**Windows.** Extract the ZIP and open `WinTapo.exe`. Choose a grid size or **Ctrl+click** camera names to make your own view. Drag a tile onto another to swap positions. Hover over a tile to pause it, take a screenshot or start recording. Open **Settings → Camera list → Refresh** after adding a camera.

**[Android phone](mobile/README.md).** Install the ARM64 phone APK. The grid starts muted. Tap the layout button for a smaller page, a camera name for its details or a picture to watch. Use **Listen** for camera audio and **Back** to return to the grid.

**[Android TV](tv/README.md).** Install the TV APK. Select a camera with the D-pad and press **OK**. Press **OK** again for playback controls or **Back** to return to the list.

### A closer look on Windows

![Single-camera view with playback controls, pan and tilt, privacy and LED switches](test-results/player-en-GB.png)

- **Talk** pauses incoming audio while you speak. Wait for **Mic on · Stop** before speaking. Switching apps can leave your microphone active. Click **Stop** before stepping away.
- **Resolution** shows the height of the video received. Hover over the badge to see both the requested quality and the decoded frame size. The same SD request can produce 360p on one camera and 720p on another.
- **Manage** lets you hide cameras on this PC without removing them from Tapo. **Settings → Remember paused cameras** keeps pauses across restarts.

The ZIP includes the [bilingual user guide](UserGuide.html). Open it locally in a browser.

## Bahasa Indonesia

WinTapo membantu kamu memantau kamera Tapo dari laptop, HP Android, atau Android TV. Coba demo tanpa akun, atau masuk dengan TP-Link ID yang dipakai di aplikasi Tapo. Semua edisi mendukung bahasa Inggris dan Bahasa Indonesia.

- **Windows** · Ekstrak ZIP, lalu buka `WinTapo.exe`. Tekan **Ctrl+L** untuk berganti bahasa. Klik **Bicara** sekali untuk menyambung dan klik lagi untuk berhenti. Setelah menambah kamera, pilih **Pengaturan → Daftar kamera → Perbarui**.
- **[HP Android](mobile/README.md#panduan-ringkas)** · Pilih APK Mobile untuk HP ARM64 mulai Android 9. WinTapo bisa dipasang berdampingan dengan Tapo. Pantau hingga enam kamera sekaligus. Ketuk gambar untuk menonton atau ketuk nama kamera untuk melihat versi perangkat keras.
- **[Android TV](tv/README.md)** · Pilih APK TV. Gunakan tombol arah dan **OK** pada remote untuk memilih kamera. Tekan **OK** lagi untuk melihat kontrol.

[Baca ringkasan perubahan setiap versi](CHANGELOG.md)

## Account privacy

WinTapo does not save passwords or verification codes. Saving a session is optional. Windows uses Credential Manager (`WinTapo/Tapo/v1`). Android uses Android Keystore to protect the saved session. Sign out to remove the session before deleting a portable copy.

Windows preferences live under `%LOCALAPPDATA%\WinTapo\`. The camera order, hidden list and saved pauses use SHA-256 digests of camera IDs. Both Android apps request Internet access only. The screenshots above use generated footage.

## Build and test

On Windows x64, run the following from the repository root.

```powershell
.\Build.ps1 -Test -Package
# Once dependencies are cached
.\Build.ps1 -Test -Package -Offline
```

The script builds the portable ZIP, guide, licence notices and checksum under `dist\`. See the [phone build guide](mobile/README.md), [TV build guide](tv/README.md), [verification results](test-results/Hasil-uji.md), [design notes](docs/Design.md) and [engineering handoff](docs/Handoff.md).

## Licence and credits

[MIT](LICENSE). Built on [Tapo Camera Desktop](https://github.com/Dhananjay-JSR/tapo-camera-desktop), [Topo](https://github.com/filirnd/topo) and [go2rtc](https://github.com/AlexxIT/go2rtc). [Google Sans Flex](assets/fonts/) is distributed under the [SIL Open Font License 1.1](licenses/GoogleSansFlex-OFL.txt). See [third-party notices](licenses/). Tapo and TP-Link are trademarks of their respective owners.
