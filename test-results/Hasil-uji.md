# WinTapo v0.3.0 verification

## Windows x64 Portable

- [Rust results](cargo-test.txt) show 82 passing tests (40 in "tapo-core" and 42 in "wintapo"), zero failures and one optional network check skipped. The release build passed formatting checks and produced no compiler warnings.
- [Normal window](ui-release.csv) and [compact window](ui-small.csv) each passed 43 of 43 steps with generated footage. The checks cover the two language buttons, the single-camera view, PNG capture, grid selection, paging, pause and recovery, visibility, hover states, pinning and manual refresh. Windows reported the topmost flag off, on and off again in each run.
- A separate egui test simulates the press, release, pointer exit and second click on Talk. Worker tests cover cancellation before and after acceptance, error reporting and expiry. No test sends microphone audio to a camera. Camera speaker output still needs an end-to-end check.
- The portable ZIP contains ten entries, including a manifest covering the other nine. Checks verified the ZIP and file digests, matched the included guide to the source, and checked for local build paths. [Imported DLLs](dll-imports.txt) were collected from the packaged EXE.

The [short benchmark](smoke-en-GB.csv) sampled 14 scenarios across 63 rows. These are the last samples of the selected stages.

| Scenario | Workers | Fresh streams | Private working set |
|---|---:|---:|---:|
| SD grid | 6 | 6 | 103.1 MiB |
| 1,007 synthetic cameras | 6 | 6 | 106.0 MiB |
| One camera in HD | 1 | 1 | 90.8 MiB |
| All paused | 0 | 0 | 93.7 MiB |

## Android builds

| Edition | Package | Target API | Native ABI | APK signing |
|---|---|---:|---|---|
| [Mobile](../mobile/README.md) | com.gantech.wintapo.mobile | 36 | arm64-v8a | v3 |
| [TV](../tv/README.md) | io.wintapo.tv | 35 | arm64-v8a and armeabi-v7a | v2 and v3 |

Both packages passed signature, alignment, SHA-256, launcher, DEX and native library checks. Only Internet access is requested. ARM64 load segments support 16 KiB alignment. The TV certificate matches v0.2.0.

Offline host tests covered JNI entry points, stream cancellation, stale audio requests, Back navigation, 40 combinations of playback conditions and 360 H.264 sample frames. Mobile checks also covered aspect ratios and G.711 audio samples. There was no installation on a physical phone or TV. Account login, playback, capture and device performance on those devices remain unverified.

## Reproduce on Windows

```powershell
.\Build.ps1 -Test -Package -Offline
$exe = '.\dist\WinTapo-Windows-x64-Portable\WinTapo.exe'
Start-Process -FilePath $exe -ArgumentList '--uji-ui normal' -Wait
Start-Process -FilePath $exe -ArgumentList '--uji-ui compact --kecil' -Wait
Start-Process -FilePath $exe -ArgumentList '--cek smoke --kecil --en-gb' -Wait
```

For Android, follow each edition's build guide and run its verification script.

## Ringkasan Indonesia

Sebanyak 82 tes Rust lulus. Uji antarmuka lulus 43 dari 43 langkah pada masing-masing ukuran jendela. Windows mengonfirmasi perubahan status pin. Tes Talk menggunakan simulasi klik tanpa mengirim suara. APK HP dan TV telah diverifikasi di laptop. Keduanya belum diuji di perangkat fisik.
