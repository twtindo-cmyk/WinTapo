## WinTapo v0.3.0 for Windows x64

Download **WinTapo-v0.3.0-Windows-x64-Portable.zip**, extract it and run **WinTapo.exe**. The Windows executable is unsigned. Run `Get-FileHash .\WinTapo-v0.3.0-Windows-x64-Portable.zip` in PowerShell and compare the result with **SHA256SUMS.txt**.

### Talk and Listen

- Click **Talk** once and wait for **Mic on · Stop** before speaking. Releasing the mouse or moving the pointer away no longer cancels the connection.
- Click the same button to cancel a pending connection or stop an active microphone. Switching to a different app can leave Talk open. Minimise WinTapo, leave the live view or click **Stop** to disconnect.
- **Listen** plays supported camera audio. It pauses while Talk is open. The audio controls now accept more Windows device formats. **Check speakers** identifies an output device problem. **No audio** means the camera stream has provided no playable audio for three seconds.

### Camera grid and settings

- The animated pin points down when WinTapo stays above other windows. Click again to unpin.
- Hover over a tile or sidebar row to see the drag handle. Swap positions by dragging one camera onto another. The hidden count now appears inside **Manage**. The overview no longer shows **Sync** or **Reset order**.
- After pairing a new camera in Tapo, use **Settings → Camera list → Refresh**. The list loads at sign-in or session restore, with no timer or reload on window focus.
- Hover over a live resolution badge to compare the requested stream with the frame dimensions received. Different cameras can deliver 360p or 720p for the same SD request.
- Settings shows **English** on the left, **Bahasa Indonesia** on the right and **ganTech** beside the version. The door-and-arrow icon beside Settings signs you out.

### Android downloads

Choose [WinTapo Mobile for ARM64 phones](https://github.com/twtindo-cmyk/WinTapo/releases/tag/mobile-v0.3.0) for touch controls or [WinTapo TV](https://github.com/twtindo-cmyk/WinTapo/releases/tag/tv-v0.3.0) for a remote. The phone package `com.gantech.wintapo.mobile` installs alongside Tapo. Talk is a Windows feature.

WinTapo is an independent viewer that uses an unofficial cloud interface. The bundled user guide is available in English and Bahasa Indonesia.
