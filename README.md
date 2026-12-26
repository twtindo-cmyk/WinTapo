# WinTapo

WinTapo is an independent viewer for Tapo cameras. Use your TP-Link ID at home or away without setting up a home server or forwarding ports. The app uses an unofficial cloud interface that can change. TP-Link does not maintain WinTapo.

| v0.3.0 download | Choose this for | Guide |
|---|---|---|
| [Windows x64 Portable](https://github.com/twtindo-cmyk/WinTapo/releases/tag/v0.3.0) | A live camera grid, Talk, camera controls and microSD playback | [User guide / Panduan](UserGuide.html) |
| [Android phone · ARM64](https://github.com/twtindo-cmyk/WinTapo/releases/tag/mobile-v0.3.0) | A touchscreen phone running Android 11 or later | [Mobile guide](mobile/README.md) |
| [Android TV · ARM](https://github.com/twtindo-cmyk/WinTapo/releases/tag/tv-v0.3.0) | A TV with a D-pad remote | [TV guide](tv/README.md) |

Each release includes `SHA256SUMS.txt`. Compare the SHA-256 hash of your download with its entry before opening the file. All screenshots in this repository use generated footage.

![Six-camera overview](test-results/five-sd-en-GB.png)

## Get started on Windows

1. Extract `WinTapo-v0.3.0-Windows-x64-Portable.zip` and run `WinTapo.exe`.
2. Choose **Try the offline demo** to explore the grid and controls, or sign in with your TP-Link ID. If prompted, enter the verification code from the Tapo app or email.
3. Click the grid size to choose **1×1**, **2×2**, **3×2** or **3×3**. Click a camera to open its live view.
4. Use **Ctrl+L** or **Settings → Language** to switch between **English** and **Bahasa Indonesia**. The theme follows Windows by default.

## What's new on Windows

- **Talk** connects in one click. Click again to cancel while connecting or disconnect when **Mic on · Stop** appears. **Listen** plays camera audio and pauses while Talk is open. Switching to another app can leave the microphone active. Click **Stop** before stepping away.
- **Always on top** keeps WinTapo above ordinary windows. The pin points down when active and left when off. To see the effect, resize WinTapo and select an overlapping window.
- **Camera list** loads when you sign in or restore a session. After pairing a camera in the official Tapo app with the same account, choose **Settings → Camera list → Refresh**. WinTapo no longer polls the list or reloads it when you switch windows.
- **Camera order** is shared by the sidebar and grid. Hover over a row or tile to reveal its drag handle, then drag it onto another camera to swap positions. **Manage** shows the hidden count inside the dialogue. A door and arrow mark **Sign out** beside Settings.
- **Resolution** shows the actual video frame height. The grid requests SD from each camera. One camera may deliver 720p while another delivers 360p. Hover over the resolution badge on live video to compare the requested quality with the dimensions received.

![Focused camera and audio controls](test-results/player-en-GB.png)

## Viewing and saving video

On Windows, **Ctrl+click** sidebar rows to view a subset. Right-click a camera or open **Manage** to hide it on this computer. Hover over a tile and click **Pause** to suspend that stream. **Settings → Remember paused cameras** preserves those pauses across restarts. The tile and single-camera controls save PNG screenshots and video-only MP4 files to the Desktop.

**WinTapo Mobile** is a separate app (`com.gantech.wintapo.mobile`) that can run alongside the official Tapo app. The ARM64 build targets Android 16. Tap a camera for SD or HD video and use Listen for supported camera audio. **WinTapo TV** (`io.wintapo.tv`) uses one SD stream at a time. Press **OK** during playback to open the remote controls.

On Android, captures go to `Download/WinTapo` on Android 10 and later. Older TVs use the app's own downloads folder. Screenshots require Android 8 or later. Talk, pan/tilt controls and microSD playback are available on Windows with supported cameras. The Android builds still need physical device testing.

## Account privacy on Windows

WinTapo does not save passwords or verification codes. **Keep me signed in on this laptop** stores the session in Windows Credential Manager (`WinTapo/Tapo/v1`). To remove it, sign out before deleting the portable folder. Preferences under `%LOCALAPPDATA%\WinTapo\` include language, theme and the option to remember pauses. WinTapo stores camera order, hidden cameras and saved pauses as SHA-256 digests.

## Build on Windows x64

```powershell
.\Build.ps1 -Test -Package
# Once dependencies are cached
.\Build.ps1 -Test -Package -Offline
```

The script compiles `WinTapo.exe`, stages the guide and licence notices, and creates `dist\WinTapo-v0.3.0-Windows-x64-Portable.zip` and `dist\SHA256SUMS.txt`. See [test results](test-results/Hasil-uji.md) and [design notes](docs/Design.md).

## Bahasa Indonesia

Di Windows, ekstrak ZIP portabel lalu buka `WinTapo.exe`. Tekan **Ctrl+L** untuk beralih ke **Bahasa Indonesia**. Setelah menambahkan kamera di aplikasi Tapo, buka **Pengaturan → Daftar kamera → Perbarui**. Klik **Bicara** sekali untuk menyambungkan mikrofon. Klik **Mik aktif · Stop** untuk memutus sambungan sebelum beralih aplikasi.

Untuk HP Android 11 ke atas dengan prosesor ARM64, pilih **WinTapo Mobile**. Aplikasi ini bisa dipasang berdampingan dengan Tapo. Untuk televisi yang dikendalikan dengan remote, pilih **WinTapo TV**.

## Licence and credits

[MIT](LICENSE). Builds on [Tapo Camera Desktop](https://github.com/Dhananjay-JSR/tapo-camera-desktop), [Topo](https://github.com/filirnd/topo) and [go2rtc](https://github.com/AlexxIT/go2rtc). See [third-party notices](licenses/). Tapo and TP-Link are trademarks of their respective owners.
