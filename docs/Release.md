## WinTapo v0.2.0 for Windows x64 (Portable only)

The redundant Windows Setup installer has been removed. WinTapo now ships in two clean editions: **Windows x64 Portable** (this release) and **Android TV** (`tv-v0.2.0`).

- **WinTapo-v0.2.0-Windows-x64-Portable.zip** — extract and run `WinTapo.exe` with no installation required.
- **SHA256SUMS.txt** — SHA-256 checksum for verifying the archive.

### Highlights

- **Material 3 Expressive UI** with **System** (auto-follows Windows light/dark), **Dark** and **Light** themes.
- **Decluttered layout**: removed `CLOUD` / `Tapo Cloud` badges, redundant `Cameras` heading and `SD · Low memory` text.
- **Expandable grid layout button**: click `3×2` (or current size) to animate out `1×1`, `2×2`, `3×2` and `3×3` pills.
- **Top-right live badge**: `LIVE` / `DEMO` / `REC MM:SS` stacked above resolution and FPS so camera top-left timestamps remain clear.
- **Drag-to-swap order** on both the main grid tiles and sidebar camera list (stored locally as SHA-256 digests with **Reset order**).
- **Hover-to-pause** per camera tile with **Settings → Remember paused cameras**.
- **Screenshot (PNG) & MP4 stream recording** saved directly to your **Desktop**.
- **M3 switches** for Privacy mode (confirms before turning on), Status LED and Manage cameras.
- **English (UK)** default with **Bahasa Indonesia** toggle (`Ctrl+L` or Settings).

The executable is unsigned. Verify with `Get-FileHash .\WinTapo-v0.2.0-Windows-x64-Portable.zip` against `SHA256SUMS.txt`. This independent client uses an unofficial cloud interface. Public screenshots use generated demo footage only.
