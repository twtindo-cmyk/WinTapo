# WinTapo changelog

Choose an edition to see what changed. Dates use Jakarta time (UTC+7). Each entry links to the original download and checksum.

Pilih edisi untuk melihat fitur baru, perubahan dan perbaikan. Tanggal mengikuti waktu Jakarta (WIB).

| Version | Windows | Android phones | Android TV |
|---|---|---|---|
| 0.3.0 | [Talk and audio fixes](#windows-v030) | [First phone app](#mobile-v030) | [Recording recovery](#tv-v030) |
| 0.2.0 | [Grid, themes and capture](#windows-v020) | — | [Remote controls and capture](#tv-v020) |
| 0.1 series | [First Windows app](#windows-v010) | — | [First TV preview](#tv-v010-alpha1) |

## Windows v0.3.0

[v0.3.0](https://github.com/twtindo-cmyk/WinTapo/releases/tag/v0.3.0) · 2026-12-27

**Fixed**

- Releasing the mouse or moving the pointer away from **Talk** used to cancel the connection. Click once to connect, then click again to cancel or disconnect.
- WinTapo now stops microphone capture before closing an accepted Talk session. Connection attempts time out after 20 seconds. Cancelling a pending request keeps the microphone off even if the camera accepts it later.
- Windows audio now handles more device formats and mixes all microphone channels. **Check speakers** points to an output device problem. **No audio** means the camera has sent no playable audio for three seconds.

**Added**

- Hover over the resolution badge to compare the requested quality with the actual frame size. A camera can return 720p for the same SD request that gives another camera 360p.
- The **Always on top** pin turns green and points down when active. Click again to release it.

**Changed**

- The camera list loads when you sign in or restore a session. Use **Settings → Camera list → Refresh** after adding a camera. Periodic and window-focus refreshes have been removed.
- Drag handles appear on hover. Open **Manage** to see the hidden count. The **Sync** shortcut is gone from the overview, and **Reset order** has been removed.
- A door and arrow mark **Sign out**. Settings puts **English** on the left and **Bahasa Indonesia** on the right, with **ganTech** beside the version.

**Microphone reminder** · Wait for **Mic on · Stop** before speaking. Listen pauses while Talk is connected. Switching apps can leave the microphone on. Click **Stop**, minimise WinTapo or leave the live view to disconnect.

**Bahasa Indonesia** · Klik **Bicara** sekali untuk menyambung dan sekali lagi untuk berhenti. Pin hijau menghadap ke bawah saat aktif. Perbarui daftar kamera lewat **Pengaturan → Daftar kamera → Perbarui**.

## Mobile v0.3.0

[mobile-v0.3.0](https://github.com/twtindo-cmyk/WinTapo/releases/tag/mobile-v0.3.0) · 2026-12-27 · Pre-release

**First release for Android phones**

- Install WinTapo alongside the official Tapo app. The separate package `com.gantech.wintapo.mobile` has its own sign-in and settings.
- Tap a camera to watch one H.264 stream in portrait or landscape. Tap the video to show controls for pause, camera switching and SD or HD quality. The badge shows the actual frame height.
- Use **Listen** for compatible G.711 audio. Playback starts muted. Changing cameras or quality, pausing or leaving the app stops the audio.
- Save PNG screenshots and video-only MP4 recordings to `Download/WinTapo`.
- Sign in with a TP-Link ID and verify by email or the Tapo app. Saving a session with Android Keystore is optional. Settings includes manual refresh, language and sign-out.

**Preview limits** · This ARM64 build targets Android 16 and requests Internet access only. It passed offline checks on a laptop. Physical phone testing is still pending. Talk, pan/tilt and microSD playback are available on Windows.

**Bahasa Indonesia** · Versi HP pertama bisa dipasang berdampingan dengan Tapo. Ketuk kamera untuk menonton, memilih SD atau HD, mendengar suara, mengambil foto atau merekam video tanpa suara.

## TV v0.3.0

[tv-v0.3.0](https://github.com/twtindo-cmyk/WinTapo/releases/tag/tv-v0.3.0) · 2026-12-27 · Pre-release

**Fixed**

- A stream interruption could discard a recording before it was saved. WinTapo now tries to finish the MP4 before closing the player. Recovery requires a usable keyframe.
- Long camera names are shortened to fit the player header.

**Changed**

- Open **Settings** to refresh the camera list, switch languages or sign out. The list no longer refreshes every five minutes.
- The TV package and signing certificate match v0.2.0, so you can update the existing installation.

**Playback** · Use the D-pad to select a camera and press **OK** to watch. Press **OK** again for pause, camera switching, screenshots and recording. This preview plays one SD H.264 feed at a time without audio. Screenshots require Android 8 or later. Physical TV testing is still pending.

**Bahasa Indonesia** · Buka **Setelan** untuk memperbarui daftar kamera secara manual. Saat koneksi terputus, WinTapo mencoba menyimpan rekaman yang sudah memiliki keyframe.

## Windows v0.2.0

[v0.2.0](https://github.com/twtindo-cmyk/WinTapo/releases/tag/v0.2.0) · 2026-12-26

**Added**

- **Ctrl+click** camera rows to build a custom view. Hide cameras on this PC through **Manage** or the right-click menu without removing them from Tapo. Hidden cameras also stay out of Activity.
- Drag one camera onto another to swap their positions. The sidebar and grid share the saved order. Use **Reset order** to restore the default layout in this version.
- Hover over a tile to pause just that camera. Turn on **Remember paused cameras** to keep those pauses after restarting.
- Save PNG screenshots and video-only MP4 recordings from a tile or the single-camera view to your Windows Desktop.

**Changed**

- The Material 3 Expressive interface follows the Windows theme by default. Choose **Dark** or **Light** in Settings to override it.
- One expanding grid button replaces the row of layout choices. The redundant cloud labels and low-memory caption are gone. Privacy mode and the status LED use switches on supported cameras.
- Windows downloads are now portable ZIPs only. The separate installer was retired.

**Fixed**

- Live and recording badges sit above resolution and frame rate in the upper right, leaving the camera's upper-left timestamp visible.
- Tooltips and context menus follow the app theme when Windows uses a different theme.

**Bahasa Indonesia** · Pilih beberapa kamera dengan **Ctrl+klik**, tukar posisi dengan menyeret, atau sembunyikan kamera di laptop. Jeda per kamera, tangkapan layar dan rekaman video kini tersedia.

## TV v0.2.0

[tv-v0.2.0](https://github.com/twtindo-cmyk/WinTapo/releases/tag/tv-v0.2.0) · 2026-12-26 · Pre-release

**Added**

- Press **OK** during playback to show remote controls for previous, next, pause, resume, screenshot, record and back. Pausing closes the stream and releases the decoder.
- Save PNG screenshots on Android 8 or later and record video-only MP4 files. Captures go to `Download/WinTapo` on Android 10 or later and the app's Downloads folder on older TVs.

**Changed**

- A three-column camera picker with an animated focus outline replaces the list. The picker runs no video decoders. Selecting a camera starts one SD stream.
- Live and recording badges sit in the upper right to keep the camera timestamp clear.

**Preview limits** · Video only. This release requests Internet access only. Playback and memory use on a physical TV remain unverified.

**Bahasa Indonesia** · Pilih kamera dari tiga kolom menggunakan remote. Tekan **OK** saat menonton untuk menjeda, berpindah kamera, mengambil tangkapan layar atau merekam video.

## Windows v0.1.0

[v0.1.0](https://github.com/twtindo-cmyk/WinTapo/releases/tag/v0.1.0) · 2026-12-26

**First Windows release**

- Sign in with a TP-Link ID and verify through the Tapo app or email. Optionally save the session in Windows Credential Manager. Try the offline demo without signing in.
- View up to nine live cameras per page. Choose a 1×1, 2×2, 3×2 or 3×3 grid, search cameras or sync the list after pairing a new device.
- Open one camera for HD video, listening, hold-to-talk, pan/tilt, privacy and LED controls, or microSD playback where supported.
- Review camera activity, pause all feeds, enter full screen or pin WinTapo above other windows. Switch between English and Bahasa Indonesia with **Ctrl+L**.

**Download availability** · The original Setup installer was retired. The portable ZIP includes the application, bilingual guide and licence notices. The checksum file covers the ZIP.

**Bahasa Indonesia** · Rilis Windows pertama menampilkan hingga sembilan kamera per halaman. Buka satu kamera untuk menonton dalam HD atau memutar rekaman microSD pada perangkat yang mendukung. Tahan tombol **Bicara** selama berbicara.

## TV v0.1.0-alpha.1

[tv-v0.1.0-alpha.1](https://github.com/twtindo-cmyk/WinTapo/releases/tag/tv-v0.1.0-alpha.1) · 2026-12-26 · Pre-release

**First Android TV preview**

- Browse cameras with the remote. Press **OK** to open one SD H.264 stream, **Left** or **Right** to switch and **Back** to return to the list. **Home** stops streaming.
- Try the offline demo or sign in with your TP-Link ID. Verify through email or the Tapo app. Remembering the session is optional.
- Choose English or Bahasa Indonesia. The APK requests Internet access only.

**Preview limits** · This build is for video viewing. It has no audio, Talk, pan/tilt, microSD playback or simultaneous live feeds. Playback on a physical TV remains unverified.

**Bahasa Indonesia** · Versi awal TV memutar satu kamera SD tanpa suara. Gunakan **OK** untuk membuka kamera, tombol kiri atau kanan untuk berpindah dan **Back** untuk kembali.
