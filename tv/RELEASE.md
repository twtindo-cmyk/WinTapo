## WinTapo TV v0.6.0 for Android TV

[Download WinTapo-TV-v0.6.0-arm.apk](https://github.com/twtindo-cmyk/WinTapo/releases/download/tv-v0.6.0/WinTapo-TV-v0.6.0-arm.apk) · [SHA256SUMS.txt](https://github.com/twtindo-cmyk/WinTapo/releases/download/tv-v0.6.0/SHA256SUMS.txt) · Android TV or Google TV 7+ on ARMv7 or ARM64

Compare the APK with the matching `SHA256SUMS.txt`. Transfer the TV APK from a phone or USB drive and open it on the TV. The TV build is version code 6 with the existing TV signing certificate.

### Install the new TV app alongside the old one

- The new application ID is `com.gantech.wintapo.tv`. It replaces `io.wintapo.tv` in the release line. Android installs it as a separate app. Choose the new white WinTapo TV banner and sign in again. Check playback while the old installation is still available.
- Settings and the saved session stay in the old app. On Android TV 7–9, copy important files out of `Android/data/io.wintapo.tv/files/Download/WinTapo` before uninstalling the old edition. Android 10 and later use shared Downloads.
- The TV keeps the single SD player for low-memory devices. The remote controls below include the local v0.5.0 changes for viewers moving from v0.4.0.

### Zoom with a standard remote

1. Press **OK** to show the playback controls. Select **Zoom** to start at 200%.
2. Press the arrows to pan. While zoom mode is active they stay on the current camera.
3. Press **OK** to adjust magnification. **Left / Right** change the scale by 10 percentage points between 100% and 400%. Press **OK** again to pan.
4. Press **Back** once for the full frame. Press **Back** again to leave the player.

The on-screen hint shows the scale and the current button assignments. Changing streams resets the view. The player fits the video to the camera’s aspect ratio. Zoom changes only the display, so screenshots and recordings keep the original framing.

The catalogue stays idle until you choose a camera. TV plays one silent SD feed at a time. Screenshots need Android 8 or later. On Android 7–9 copy captures out of the app’s Downloads folder before uninstalling. Playback and controls still need testing on a physical TV.

**Bahasa Indonesia** · Paket TV baru terpasang terpisah dari aplikasi sebelumnya. Buka banner putih, masuk kembali, cek video dan salin rekaman penting dari folder khusus aplikasi sebelum menghapus versi lama. Tekan **OK**, pilih **Zoom** untuk masuk ke 200%, lalu geser gambar dengan tombol arah. Tekan **OK** untuk mengatur skala lewat kiri dan kanan. Tekan **Kembali** sekali untuk kembali ke 100%, lalu sekali lagi untuk keluar dari pemutar.

[TV guide](README.md) · [Verification](../test-results/Hasil-uji.md#android-builds) · [Changelog](../CHANGELOG.md#tv-v060)
