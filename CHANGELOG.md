# WinTapo changelog

Choose an edition to see what changed. Dates use Jakarta time (UTC+7). Published entries link to their original downloads and checksums.

Pilih edisi untuk melihat fitur baru, perubahan dan perbaikan. Tanggal mengikuti waktu Jakarta (WIB).

| Version | Windows | Android phones | Android TV |
|---|---|---|---|
| 0.6.0 | [New app icon and public zoom release](#windows-v060) | [Arrange cameras and themed icons](#mobile-v060) | [New package and launcher](#tv-v060) |
| 0.5.0 · Included in 0.6.0 | [Compact previews and zoom](#windows-v050) | [Unobstructed grid and pinch](#mobile-v050) | [Zoom with a remote](#tv-v050) |
| 0.4.0 | [Hardware labels and fonts](#windows-v040) | [Live grid and Android 9 support](#mobile-v040) | [Camera cards and capture fixes](#tv-v040) |
| 0.3.0 | [Talk and audio fixes](#windows-v030) | [First phone app](#mobile-v030) | [Recording recovery](#tv-v030) |
| 0.2.0 | [Grid, themes and capture](#windows-v020) | — | [Remote controls and capture](#tv-v020) |
| 0.1 series | [First Windows app](#windows-v010) | — | [First TV preview](#tv-v010-alpha1) |

The last public version before 0.6.0 was 0.4.0. Version 0.5.0 was tested locally. Its changes are included in the three 0.6.0 downloads. You can go straight from 0.4.0 to 0.6.0. **TV installs separately** as described below.

## Windows v0.6.0

[v0.6.0](https://github.com/twtindo-cmyk/WinTapo/releases/tag/v0.6.0) · 2027-01-02 · [Windows notes](docs/Release.md)

- A blue and teal lens on a white tile identifies WinTapo in File Explorer, the taskbar, the app and the bilingual offline guide. The EXE includes nine icon sizes from 16 to 256 pixels.
- This is the first public release with [compact previews and digital zoom](#windows-v050). Double-click to zoom, drag a magnified picture to pan and drag the caption to swap two cameras.
- The portable package remains Windows x64. Extract the whole ZIP. Existing camera order, saved pauses and account settings on this PC remain available.

**Bahasa Indonesia** · Ikon baru berlatar putih. Grid menampilkan gambar sesuai rasio kamera. Klik dua kali untuk zoom, seret gambar untuk menggeser tampilan, atau seret nama untuk menukar posisi.

## Mobile v0.6.0

[mobile-v0.6.0](https://github.com/twtindo-cmyk/WinTapo/releases/tag/mobile-v0.6.0) · 2027-01-02 · Preview · [Phone notes](mobile/RELEASE.md)

- Hold an unzoomed preview and drag it onto another camera. Only those two positions change. Release without moving to select, then tap the destination. **Cameras per page → Arrange cameras** offers the same controls without a long press.
- The numbered grid and **List** share one draft across pages. Use the grip to drag a row, or tap two names. **Undo** reverses a swap, **Cancel** discards the draft and **Save** commits it. The list can show small stills from recently viewed cameras without opening extra streams.
- A saved order belongs to the account on this phone. The offline demo has its own order. Renames, offline status, refreshes, grid size and rotation no longer move saved cameras. New cameras join at the end. Cameras temporarily missing from a refresh retain a place.
- Tap a name for hardware details and a picture for playback. Holding the picture previously opened details. Pinch still zooms and dragging a magnified view still pans. Reordering on a page reuses the existing preview streams. A demo camera keeps its scene when it moves.
- The white adaptive icon includes a monochrome layer for themed icons on compatible Android 13+ launchers. Android 9 and newer ARM64 phones remain supported. Version code 6 keeps `com.gantech.wintapo.mobile` and the previous Mobile signing key.
- Includes the [compact grid and pinch controls](#mobile-v050) from the local build.

**Bahasa Indonesia** · Tahan pratinjau pada 100%, lalu seret ke kamera tujuan atau ketuk dua kamera di **Atur urutan**. Gunakan **Daftar** untuk berpindah halaman, **Urungkan** untuk membalik satu pertukaran dan **Simpan** untuk mengingat susunan di HP. Ketuk nama untuk membuka detail. Ikon bertema mengikuti wallpaper jika didukung dan diaktifkan di launcher.

## TV v0.6.0

[tv-v0.6.0](https://github.com/twtindo-cmyk/WinTapo/releases/tag/tv-v0.6.0) · 2027-01-02 · Preview · [TV notes](tv/RELEASE.md)

- **New installation.** The application ID changes from `io.wintapo.tv` to `com.gantech.wintapo.tv`. Install alongside the old app, open the new white banner, sign in and check playback. Preferences and sessions stay in the old installation. Copy any app-specific captures out before uninstalling it, especially on Android TV 7–9.
- The launcher icon and Leanback banner use the same white lens design as the phone and Windows. The TV has its own signing key, version code 6, ARMv7 and ARM64 libraries, and an Android TV 7 minimum. It still opens one SD stream at a time.
- Includes [remote zoom and pan](#tv-v050) from the local build. The catalogue stays idle until a camera is selected.

**Bahasa Indonesia** · TV memakai package baru. Buka aplikasi berikon putih dan masuk ulang. Sebelum menghapus aplikasi lama, pastikan kamera tampil dan salin rekaman penting dari folder khusus aplikasi. Pilih **Zoom** dengan remote untuk memperbesar gambar.

## Windows v0.5.0

**Local build** · 2026-12-28 · [Original notes](https://github.com/twtindo-cmyk/WinTapo/blob/e1d6a14a85748394e927e89d0a88b58a2b82ea97/docs/Release.md)

**Added**

- Double-click a preview or a single-camera video to magnify the point under the cursor to 200%. Double-click again or select the percentage to return to 100%. Use **−** and **+** in 10 percentage point steps up to 400%.
- Drag a magnified image to pan within the frame. Each preview has its own zoom. Drag the camera name to reorder while zoomed. One click still opens the player and Ctrl+click selects cameras.

**Changed and fixed**

- The sidebar keeps the camera name, model and hardware version. In the grid, each caption normally shows the name, a status dot and received resolution. Hover to reveal hardware details, frame rate when available and camera controls. A running recording retains its timer.
- The grid sizes previews to the dimensions of incoming frames. This removes unused black bands on 2×2 tiles and preserves the aspect ratio for mixed feeds. Zoom and pan affect the display only. Screenshots, recordings and the physical camera stay unchanged.
- Long names preserve their distinguishing suffix. The offline guide covers the new controls in English and Indonesian.

**Bahasa Indonesia** · Model dan versi perangkat keras tetap terlihat di kiri. Di kanan, arahkan kursor ke pratinjau untuk melihat detailnya. Klik dua kali untuk memperbesar atau mengembalikan gambar. Seret nama untuk menukar posisi.

## Mobile v0.5.0

**Local build** · 2026-12-28 · [Original notes](https://github.com/twtindo-cmyk/WinTapo/blob/e1d6a14a85748394e927e89d0a88b58a2b82ea97/mobile/RELEASE.md)

**Added**

- Pinch to zoom between 100% and 400% on a single thumbnail or the player. Drag to pan. Tap the player’s percentage to reset. A pinch stays with the first tile even if the other finger reaches a neighbouring one.

**Changed and fixed**

- The live picture is unobstructed. A status dot, model and received resolution sit below the name. The details sheet and player show the hardware revision. Stopped, offline and reconnecting cameras still show a message.
- Captions can use two lines for long names and retain a distinguishing number on smaller screens. The last row fits a 320 × 580 dp test window at normal text size. Enlarged text can scroll.
- Navigation stays close to the safe lower edge in portrait and in the side rail in landscape. Space between rows adapts to the available height. The grid keeps 48 dp touch targets.

**Bahasa Indonesia** · Model dan resolusi tampil di bawah gambar. Ketuk nama untuk melihat versi perangkat keras. Renggangkan dua jari untuk memperbesar pratinjau atau pemutar dan rapatkan kembali untuk memperkecil.

## TV v0.5.0

**Local build** · 2026-12-28 · [Original notes](https://github.com/twtindo-cmyk/WinTapo/blob/e1d6a14a85748394e927e89d0a88b58a2b82ea97/tv/RELEASE.md)

**Added**

- Open the controls and choose **Zoom** for 200%. Use the D-pad to pan. **OK** switches between panning and 10 percentage point adjustments with left and right. **Back** resets the view. A second **Back** returns to the previous screen.
- The zoom hint shows the percentage and key assignments in English or Indonesian. Arrow keys control the image while zoom mode is active. The camera list stays idle until a camera is selected.

**Changed and fixed**

- Fit the TV player to the received frame ratio. Constrain panning to the available image and reset on a stream change. Compact controls leave room for Zoom and preserve remote navigation.
- Mobile and TV both use version code 5 and retain separate package names and signing certificates. [Offline verification and remaining device checks](test-results/Hasil-uji.md) cover both editions.

**Bahasa Indonesia** · Pilih **Zoom**, lalu geser tampilan dengan tombol arah. Tekan **OK** untuk mengubah skala menggunakan kiri atau kanan. **Kembali** mengatur ulang gambar sebelum meninggalkan pemutar.

## Windows v0.4.0

[v0.4.0](https://github.com/twtindo-cmyk/WinTapo/releases/tag/v0.4.0) · 2026-12-28

**Added**

- Camera details now read **Model C500 - Hardware version 1.0** in English and **Model C500 - Versi perangkat keras 1.0** in Indonesian. The sidebar, tiles, Manage and player use the same information. Hover over a shortened label to read the full text.
- Search accepts the displayed hardware revision, including when a dedicated version field supersedes a suffix in the camera model.

**Changed**

- Google Sans Flex Regular and SemiBold are bundled with the viewer and the offline guide. No font download is needed at startup. The ZIP includes the font licence.
- Each tile places the name and camera details on separate lines. Small tiles can show **HW**. The first six demo tiles now use six different sample scenes.
- A dedicated hardware field takes priority. Recognisable suffixes such as `C100 5.0` provide a fallback. Missing versions stay hidden. The original model string is preserved for streaming.

**Graphics reliability**

- WinTapo now finishes pending GPU work before retiring a group of video textures, sets shader samplers once and clears camera texture bindings after drawing.
- One early stress run stopped in the Intel OpenGL module `ig9icd64.dll`. A similar event existed on v0.3.0. Repeat tests completed, but the cause remains unconfirmed. Please include your GPU, driver version, grid size and last action if you see a similar crash.

**Bahasa Indonesia** · Angka seperti 1.0 dan 5.0 kini diberi keterangan versi perangkat keras. Arahkan kursor ke teks singkat untuk melihat detailnya. Google Sans Flex tersedia secara offline. Pelepasan tekstur video saat mengganti tampilan juga diperbarui.

## Mobile v0.4.0

[mobile-v0.4.0](https://github.com/twtindo-cmyk/WinTapo/releases/tag/mobile-v0.4.0) · 2026-12-28 · Pre-release

**Added**

- After sign-in or session restore, the overview opens up to **six muted SD previews** at once. The default adapts to the H.264 decoder limit. Choose **1, 2, 4 or 6** cameras per page when supported. WinTapo remembers the selection.
- Six tiles normally use two columns in portrait and three in landscape. Controls move to the side on wide screens. Narrow windows and enlarged text can use fewer columns and scrolling.
- Pause, resume or retry one camera independently. **Pause all** keeps individual pauses intact. Turning a page, leaving the grid, scrolling a picture fully out of view or sending the app to the background stops the corresponding previews.
- Tap a picture for single-camera playback. Tap the name or hold the picture for model, hardware version and available frame dimensions. Back returns to the page containing the selected camera.
- Try the eight-camera offline demo with six distinct H.264 scenes. The selected scene stays the same in the player. Settings includes System, Dark and Light themes.

**Changed and fixed**

- The minimum drops from Android 11 to **Android 9 (API 28)**. The target remains Android 16 (API 36) with no maximum SDK declared. Android 9 and 10 use the platform layout for system bars and the keyboard.
- Google Sans Flex, mint surfaces, state labels, vector controls and large touch targets bring the phone closer to the Windows layout. The player resizes its video on rotation and puts controls in one row on wide screens when space permits.
- Selecting a camera used to interrupt the only stream. Previews now have independent workers. Old callbacks cannot stop a replacement stream. A dropped connection retries twice before offering a manual retry. Busy decoders can be relieved by choosing fewer cameras.
- PNG and silent MP4 captures use `Download/WinTapo` on Android 10 and later. Android 9 uses the app’s own Downloads folder. **Copy Android 9 captures elsewhere before uninstalling.** Rapid captures get distinct names and failed writes are cleaned up.

**Preview limits** · Six simultaneous feeds depend on decoder resources, camera availability and bandwidth. Use fewer tiles on metered connections. Listen, SD/HD switching, Photo and Record are in the single-camera player. Talk, PTZ and microSD playback remain Windows features. Tests used a laptop and synthetic footage. Physical phone testing is pending.

**Bahasa Indonesia** · HP ARM64 mulai Android 9 bisa menampilkan hingga enam kamera SD sekaligus. Ketuk gambar untuk membuka pemutar atau nama kamera untuk melihat versi perangkat keras. Pilih jumlah kamera melalui tombol grid. Android 9 menyimpan hasil tangkapan di folder aplikasi, jadi salin dulu sebelum menghapus aplikasi.

## TV v0.4.0

[tv-v0.4.0](https://github.com/twtindo-cmyk/WinTapo/releases/tag/tv-v0.4.0) · 2026-12-28 · Pre-release

**Changed**

- Camera cards separate the name, model, hardware version and status. Shared cameras keep their own indicator. Missing revisions are omitted.
- Google Sans Flex is bundled for the catalogue, sign-in, settings, playback controls and TV banner. The interface uses the same dark mint colours as Windows and the phone.
- Settings and the sign-out confirmation now use matching controls with a visible focus ring for the remote. Manual refresh and language selection stay available.
- The catalogue stays idle until you select a camera. TV retains **one SD stream** for low-memory devices. The phone’s multi-camera grid and preview workers are excluded from the TV interface.

**Fixed**

- The player measures the status badge independently so a short camera name cannot cut off the recording timer or live status.
- Capture names include milliseconds. On older TVs a duplicate name gets a suffix. An unsuccessful write removes the incomplete file or pending download.

**Preview limits** · Screenshots require Android 8+. On Android 7–9, copy files out of the app’s Downloads folder before uninstalling. Android 10 and later use `Download/WinTapo`. Video-only playback and silent MP4 recording remain unchanged. Physical TV testing is pending.

**Bahasa Indonesia** · Kartu kamera kini membedakan nama, model, versi perangkat keras, dan status. Font Google Sans Flex tersedia secara offline. TV tetap menjalankan satu video SD agar ringan. Pilih kamera dengan tombol arah dan OK pada remote.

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
