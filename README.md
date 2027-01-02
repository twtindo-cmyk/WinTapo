# WinTapo

Watch your **TP-Link Tapo cameras on Windows, an Android phone or Android TV**. See up to **nine live feeds on Windows** or **six on a phone**. On TV, use the remote to watch one camera at a time.

Sign in with your TP-Link ID at home or away. No home server or port forwarding is required. WinTapo is an independent project that uses an unofficial cloud interface. TP-Link does not maintain it.

[What's new](#whats-new-in-v060) · [Full changelog](CHANGELOG.md) · [Bahasa Indonesia](#bahasa-indonesia) · [Test results](test-results/Hasil-uji.md)

## Download v0.6.0

| Edition | Download | Requirements | Release notes and checksum |
|---|---|---|---|
| **Windows Portable** | [ZIP](https://github.com/twtindo-cmyk/WinTapo/releases/download/v0.6.0/WinTapo-v0.6.0-Windows-x64-Portable.zip) | Windows x64 | [Windows v0.6.0](https://github.com/twtindo-cmyk/WinTapo/releases/tag/v0.6.0) |
| **Android phone** · Preview | [APK](https://github.com/twtindo-cmyk/WinTapo/releases/download/mobile-v0.6.0/WinTapo-Mobile-v0.6.0-arm64.apk) | Android 9+, ARM64 | [Mobile v0.6.0](https://github.com/twtindo-cmyk/WinTapo/releases/tag/mobile-v0.6.0) |
| **Android TV** · Preview | [APK](https://github.com/twtindo-cmyk/WinTapo/releases/download/tv-v0.6.0/WinTapo-TV-v0.6.0-arm.apk) | Android TV or Google TV 7+, ARMv7 or ARM64 | [TV v0.6.0](https://github.com/twtindo-cmyk/WinTapo/releases/tag/tv-v0.6.0) |

**Updating from an earlier version?** The phone APK updates in place. The TV uses a [new application ID](tv/README.md#moving-to-the-new-tv-app). Install it alongside the old version and sign in again. Keep important recordings before removing the old app.

Compare your download with `SHA256SUMS.txt` from the same release. The Windows executable is unsigned. Both Android previews passed offline checks on a laptop and still need testing on physical devices.

![WinTapo on Windows showing six camera tiles with generated demo footage](test-results/five-sd-en-GB.png)

## What's new in v0.6.0

The previous public release was v0.4.0. All three downloads include the [zoom and layout work from the local v0.5.0 build](CHANGELOG.md#windows-v050).

- **Arrange phone cameras.** Hold a preview at 100% and drag it onto another, or choose **Arrange cameras** from the grid menu. Tap two cameras in **List** to swap across pages. **Undo**, **Cancel** and **Save** give you control over the result. [See the controls](mobile/README.md#arrange-cameras).
- **New app icon.** The blue and teal lens sits on a white background. With [themed icons](https://developer.android.com/develop/ui/compose/system/icon_design_adaptive) enabled on compatible Android 13+ launchers, wallpaper colours replace the default palette.
- **TV installation.** The TV app is now `com.gantech.wintapo.tv`. The phone remains `com.gantech.wintapo.mobile`. Both Android editions use version code 6.

![Default WinTapo icon with two examples of launcher tinting](test-results/launcher.png)

### Zoom and compact controls

- **[Windows](CHANGELOG.md#windows-v060)** keeps camera models and hardware versions in the sidebar. Each preview follows the incoming aspect ratio. Hover over a card for details and controls. Double-click the video for 200% or to reset.
- **[Android phones](CHANGELOG.md#mobile-v060)** show the model and received resolution below a clear, unobstructed preview. The page buttons stay near the bottom. Pinch any preview or the single-camera player to zoom.
- **[Android TV](CHANGELOG.md#tv-v060)** adds a remote-friendly **Zoom** action. Use the arrows to pan, **OK** to change modes and **Back** to reset.
- Digital zoom ranges from **100% to 400%**. It changes only the view on your screen. Camera direction, captured images and recorded video keep the original framing.

[See a 2 × 2 Windows grid with one camera magnified and the controls visible on another](test-results/windows-zoom-id.png)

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
| Digital zoom | Double-click, − / +, drag | Pinch and drag | Zoom, arrows, OK |
| Camera order | Drag camera names | Hold and drag, or tap two cameras | Automatic |
| Controls | Mouse and keyboard | Touch | D-pad and OK |

¹ Phone preview capacity depends on the available H.264 decoders, memory, connection and camera availability. Reduce the grid size to use less data.

² TV screenshots require Android 8 or later. Android 10 and later save to `Download/WinTapo`. Android 9 phones and older TVs use the app’s own Downloads folder. Copy those files elsewhere before uninstalling. Features vary with camera model, firmware and account permissions.

## Get started

Try the offline demo to explore the controls without an account. For live video, pair your cameras in the official Tapo app first. Sign in to WinTapo with the same TP-Link ID. If prompted, verify through the Tapo app or email.

**Windows.** Extract the ZIP and open `WinTapo.exe`. Choose a grid size or **Ctrl+click** camera names to make your own view. Drag one camera name onto another to swap positions. Drag a magnified picture to pan. Click the percentage to reset zoom. Hover over a tile to pause it, take a screenshot or start recording. Open **Settings → Camera list → Refresh** after adding a camera.

**[Android phone](mobile/README.md).** Install the ARM64 phone APK. The grid starts muted. Tap the layout button to set the page size or arrange cameras. Hold a preview at 100% to swap it with another. Tap a name for details or a picture to watch. Use **Listen** for camera audio and **Back** to return to the grid.

**[Android TV](tv/README.md).** Install the TV APK. Select a camera with the D-pad and press **OK**. Press **OK** again for playback controls or **Back** to return to the list.

### A closer look on Windows

![Single-camera view with playback controls, pan and tilt, privacy and LED switches](test-results/player-en-GB.png)

- **Talk** pauses incoming audio while you speak. Wait for **Mic on · Stop** before speaking. Switching apps can leave your microphone active. Click **Stop** before stepping away.
- **Resolution** shows the height of the video received. Hover over the resolution to see both the requested quality and the decoded frame size. The same SD request can produce 360p on one camera and 720p on another.
- **Manage** lets you hide cameras on this PC without removing them from Tapo. **Settings → Remember paused cameras** keeps pauses across restarts.

The ZIP includes the [bilingual user guide](UserGuide.html). Open it locally in a browser.

## Bahasa Indonesia

WinTapo membantu kamu memantau kamera Tapo dari laptop, HP Android, atau Android TV. Coba demo tanpa akun, atau masuk dengan TP-Link ID yang dipakai di aplikasi Tapo. Semua edisi mendukung bahasa Inggris dan Bahasa Indonesia.

- **Windows** · Ekstrak ZIP, lalu buka `WinTapo.exe`. Tekan **Ctrl+L** untuk berganti bahasa. Klik dua kali pada video untuk beralih antara 100% dan 200%. Tombol **−** dan **+** mengubah skala 10 poin per klik. Klik **Bicara** sekali untuk menyambung dan klik lagi untuk berhenti. Setelah menambah kamera, pilih **Pengaturan → Daftar kamera → Perbarui**.
- **[HP Android](mobile/README.md#panduan-ringkas)** · Pilih APK Mobile untuk HP ARM64 mulai Android 9. WinTapo bisa dipasang berdampingan dengan Tapo. Pantau hingga enam kamera sekaligus. Model dan resolusi ada di bawah pratinjau. Ketuk nama untuk melihat versi perangkat keras. Gunakan dua jari untuk zoom di pratinjau maupun pemutar. Pada zoom 100%, tahan gambar lalu seret ke kamera tujuan. Buka **Atur urutan → Daftar** untuk menukar kamera antarhalaman, lalu ketuk **Simpan**.
- **[Android TV](tv/README.md)** · APK TV v0.6.0 terpasang terpisah dari aplikasi lama. Buka ikon putih dan masuk kembali. Salin rekaman penting sebelum menghapus versi lama. Gunakan tombol arah dan **OK** pada remote untuk memilih kamera. Tekan **OK** lagi untuk melihat kontrol. Pilih **Zoom** lalu geser dengan tombol arah. **OK** mengubah fungsi tombol arah dan **Kembali** mengatur ulang tampilan.

[Baca ringkasan perubahan setiap versi](CHANGELOG.md)

## Account privacy

WinTapo does not save passwords or verification codes. Saving a session is optional. Windows uses Credential Manager (`WinTapo/Tapo/v1`). Android uses Android Keystore to protect the saved session. Sign out to remove the session before deleting a portable copy.

Windows preferences live under `%LOCALAPPDATA%\WinTapo\`. The camera order, hidden list and saved pauses use SHA-256 digests of camera IDs. The phone stores camera order on the device under account-specific digests. List thumbnails stay in memory during the edit. Both Android apps request Internet access only. The screenshots above use generated footage.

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
