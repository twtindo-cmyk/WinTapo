# WinTapo v0.2.0 Verification Results

## Windows x64 Portable (`WinTapo-v0.2.0-Windows-x64-Portable.zip`)

- [Rust unit tests](cargo-test.txt): **75 passed** (40 `tapo-core` + 35 `wintapo`), 0 failed, 1 opt-in HTTPS transport test ignored. Covers `prefs` (theme/order/pause state round-trip), `capture` (PNG RGB8 + ISO-BMFF H.264 MP4 recorder), `catalog` (drag-swap order, hidden IDs, online-first sorting, 1,007-camera paging), `style` (Dark/Light M3 Expressive pinned variants), `device_state` parsing, gateway pagination, relay framing, audio G.711 A-law/µ-law and bilingual i18n.
- Release build completed with **0 compiler warnings**.
- UI checks: both [normal](ui-release.csv) and [compact](ui-small.csv) runs completed **36 of 36** automated steps on isolated synthetic footage, including expandable grid layout (`grid-open-gb`), PNG screenshot capture (`player-shot-gb`), multi-select Ctrl+click, Manage visibility switches, language switching (`English (UK)` / `Bahasa Indonesia`), pause, offline recovery and sign-out.
- [Short benchmark](smoke-en-GB.csv): **14 scenarios (63 rows)**. Sample private working set:
  - `enam-sd` (6 active SD feeds): **101.7 MiB** (6 workers, 6 fresh)
  - `seribu-kamera` (1,007-camera synthetic catalogue): **104.7 MiB** (6 workers, 6 fresh)
  - `fokus-hd` (single focused HD feed): **90.5 MiB** (1 worker, 1 fresh)
  - `jeda-akhir` (all paused): **96.1 MiB** (**0 workers**)
- Portable archive check: confirmed **zero `Setup.exe`** files in `dist/`, verified all **10 ZIP entries** against `SHA256SUMS.txt`, confirmed `UserGuide.html` inside the archive matches the repo byte-for-byte, verified removed strings (`SD  ·  Low memory`, `Tapo Cloud`) are absent from `WinTapo.exe`, and scrubbed local paths/private markers. [Imported DLLs](dll-imports.txt) were collected from the release binary.

## Android TV v0.2.0 (`WinTapo-TV-v0.2.0-arm.apk`)

- Signed with APK Signature Schemes **v2 and v3** (2,716,689 B), ZIP-aligned, `INTERNET` permission only (no storage, camera or mic permissions).
- Verified both `arm64-v8a` and `armeabi-v7a` native libraries, Leanback launcher intent, JNI exports (`request`, `watch`, `selectStream`), zero leaked local build paths, 2 Rust unit tests, 360 generated H.264 access units (360p & 1080p) plus `Avc.isIdr` assertions, and Java-to-Rust session/switching/cancellation checks.
- Physical Changhong TV (`redwood` DVB92) playback, `PixelCopy` screenshot, `MediaMuxer` MP4 recording and RAM usage still require on-device testing.

### Reproduce without signing in

```powershell
.\WinTapo.exe --uji-ui normal
.\WinTapo.exe --uji-ui compact --kecil
.\WinTapo.exe --cek smoke --kecil --en-gb
.\WinTapo.exe --demo 1007
```

## Ringkasan Indonesia

WinTapo v0.2.0 hanya menyediakan 2 versi: **Windows x64 Portable** dan **Android TV** (versi Setup installer telah dihapus). Sebanyak **75 tes Rust** lulus tanpa warning, uji UI otomatis **36/36** lulus di jendela normal maupun kecil, dan benchmark **14 skenario** lulus (1.007 kamera hanya memakai 6 worker aktif, `jeda-akhir` 0 worker). APK Android TV `v0.2.0` juga lolos seluruh verifikasi signature, ABI, izin `INTERNET` saja, dan tes host; uji langsung di TV fisik masih menunggu.
