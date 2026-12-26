## WinTapo TV v0.3.0 for Android TV

[Download WinTapo-TV-v0.3.0-arm.apk](https://github.com/twtindo-cmyk/WinTapo/releases/download/tv-v0.3.0/WinTapo-TV-v0.3.0-arm.apk) · [SHA256SUMS.txt](https://github.com/twtindo-cmyk/WinTapo/releases/download/tv-v0.3.0/SHA256SUMS.txt)

For Android TV or Google TV running Android 7 or later on ARMv7 or ARM64. Compare the APK with the linked SHA-256 checksum before installing.

**Fixed**

- A stream interruption could discard a recording before it was saved. WinTapo now tries to finish the MP4 before closing the player. Recovery requires a usable keyframe.
- Long camera names are shortened to fit the player header.

**Changed**

- Open **Settings** to refresh the camera list, switch languages or sign out. The list no longer refreshes every five minutes.
- The TV package and signing certificate match v0.2.0, so you can update the existing installation.

**Playback** · Use the D-pad to select a camera and press **OK** to watch. Press **OK** again for pause, camera switching, screenshots and recording. This preview plays one SD H.264 feed at a time without audio. Screenshots require Android 8 or later. Physical TV testing is still pending.

**Bahasa Indonesia** · Buka **Setelan** untuk memperbarui daftar kamera secara manual. Saat koneksi terputus, WinTapo mencoba menyimpan rekaman yang sudah memiliki keyframe.

[TV guide](https://github.com/twtindo-cmyk/WinTapo/blob/tv-v0.3.0/tv/README.md) · [All versions](https://github.com/twtindo-cmyk/WinTapo/blob/main/CHANGELOG.md) · [Windows release](https://github.com/twtindo-cmyk/WinTapo/releases/tag/v0.3.0) · [Mobile release](https://github.com/twtindo-cmyk/WinTapo/releases/tag/mobile-v0.3.0)
