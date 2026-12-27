## WinTapo Mobile v0.4.0 for Android phones

[Download WinTapo-Mobile-v0.4.0-arm64.apk](https://github.com/twtindo-cmyk/WinTapo/releases/download/mobile-v0.4.0/WinTapo-Mobile-v0.4.0-arm64.apk) · [SHA256SUMS.txt](https://github.com/twtindo-cmyk/WinTapo/releases/download/mobile-v0.4.0/SHA256SUMS.txt)

**Preview for ARM64 touchscreen phones running Android 9 or later.** Check the APK against the linked checksum. The package `com.gantech.wintapo.mobile` retains its v0.3.0 signing identity and installs alongside the official Tapo app.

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

WinTapo is an independent viewer using an unofficial Tapo cloud interface. Features depend on your camera and account permissions.

[Guide](https://github.com/twtindo-cmyk/WinTapo/blob/mobile-v0.4.0/mobile/README.md) · [Verification](https://github.com/twtindo-cmyk/WinTapo/blob/mobile-v0.4.0/test-results/Hasil-uji.md) · [All versions](https://github.com/twtindo-cmyk/WinTapo/blob/main/CHANGELOG.md) · [Windows release](https://github.com/twtindo-cmyk/WinTapo/releases/tag/v0.4.0) · [TV release](https://github.com/twtindo-cmyk/WinTapo/releases/tag/tv-v0.4.0)
