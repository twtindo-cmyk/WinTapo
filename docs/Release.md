## WinTapo v0.3.0 for Windows x64

[Download WinTapo-v0.3.0-Windows-x64-Portable.zip](https://github.com/twtindo-cmyk/WinTapo/releases/download/v0.3.0/WinTapo-v0.3.0-Windows-x64-Portable.zip) · [SHA256SUMS.txt](https://github.com/twtindo-cmyk/WinTapo/releases/download/v0.3.0/SHA256SUMS.txt)

Extract the portable ZIP and open `WinTapo.exe`. The Windows build is unsigned. Run `Get-FileHash .\WinTapo-v0.3.0-Windows-x64-Portable.zip` in PowerShell and compare it with the linked checksum.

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

WinTapo is an independent viewer that uses an unofficial Tapo cloud interface. Features depend on the camera model and account permissions.

[Windows guide](https://github.com/twtindo-cmyk/WinTapo/blob/v0.3.0/UserGuide.html) · [All versions](https://github.com/twtindo-cmyk/WinTapo/blob/main/CHANGELOG.md) · [Mobile release](https://github.com/twtindo-cmyk/WinTapo/releases/tag/mobile-v0.3.0) · [TV release](https://github.com/twtindo-cmyk/WinTapo/releases/tag/tv-v0.3.0)
