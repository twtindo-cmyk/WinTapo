## WinTapo TV v0.4.0 for Android TV

[Download WinTapo-TV-v0.4.0-arm.apk](https://github.com/twtindo-cmyk/WinTapo/releases/download/tv-v0.4.0/WinTapo-TV-v0.4.0-arm.apk) · [SHA256SUMS.txt](https://github.com/twtindo-cmyk/WinTapo/releases/download/tv-v0.4.0/SHA256SUMS.txt)

**Preview for Android TV or Google TV 7+ on ARMv7 or ARM64.** Check the APK against the linked checksum. The TV launcher, `io.wintapo.tv` package and signing identity are unchanged.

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

WinTapo is an independent viewer using an unofficial Tapo cloud interface. Features depend on your camera and account permissions.

[Guide](https://github.com/twtindo-cmyk/WinTapo/blob/tv-v0.4.0/tv/README.md) · [Verification](https://github.com/twtindo-cmyk/WinTapo/blob/tv-v0.4.0/test-results/Hasil-uji.md) · [All versions](https://github.com/twtindo-cmyk/WinTapo/blob/main/CHANGELOG.md) · [Windows release](https://github.com/twtindo-cmyk/WinTapo/releases/tag/v0.4.0) · [Mobile release](https://github.com/twtindo-cmyk/WinTapo/releases/tag/mobile-v0.4.0)
