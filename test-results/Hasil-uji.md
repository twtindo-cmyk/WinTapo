# WinTapo v0.4.0 verification

Release checks ran on a Windows x64 laptop on 28 December 2026 (WIB). All published pictures use synthetic demo scenes or synthetic catalogue entries.

## Windows x64 Portable

- [Rust test output](cargo-test.txt) records **87 passes** across the shared camera library (42) and Windows viewer (45). Formatting passed. The optional public network test was skipped. No microphone audio was transmitted.
- Both [normal](ui-release.csv) and [compact](ui-small.csv) windows passed **43/43 actions**. The test covered language switching, demo playback, PNG capture, grid selection, paging, pause, camera visibility, pinning and manual refresh. Windows reported the topmost flag off, on and off again in each run.
- Model parsing covered dedicated fields, suffixes, regional model names, malformed revisions, missing versions and preservation of the original relay model. A search test covers conflicting raw and displayed revisions.
- The portable ZIP contains 13 entries. Its internal manifest covers the 12 other files. Checks compared embedded fonts, the offline guide, font licence and [imported DLLs](dll-imports.txt). The guide was repackaged after the minimum Android version changed. The EXE and all other payloads stayed byte-identical to the tested copy.
- An early build crashed in Intel module `ig9icd64.dll`. The same module and offset also appeared in an earlier v0.3.0 event. After repeated runs and changes to OpenGL resource retirement, the packaged executable finished the short and extended runs. A causal link and a universal fix have not been established.

The [short run](smoke-en-GB.csv) sampled 60 rows. The [extended run](stress-en-GB.csv) sampled 382 rows over 199 seconds. Both completed 14 scenarios. The table uses the **last sample** of each selected stage in the extended run. These are private working set readings on one laptop, not peak or minimum memory requirements.

| Stage | Catalogue | Workers | Fresh streams | Private working set |
|---|---:|---:|---:|---:|
| Six SD tiles | 12 | 6 | 6 | 89.8 MiB |
| One HD player | 12 | 1 | 1 | 77.2 MiB |
| Nine SD tiles | 12 | 9 | 9 | 115.4 MiB |
| Large catalogue | 1,007 | 6 | 6 | 94.2 MiB |
| Five HD samples | 5 | 5 | 5 | 239.6 MiB |
| Final pause | 5 | 0 | 0 | 39.1 MiB |

## Android builds

| Edition | Package | Minimum / target API | Native ABI | Signatures |
|---|---|---|---|---|
| [Mobile](../mobile/README.md) | `com.gantech.wintapo.mobile` | 28 / 36 | arm64-v8a | v3 |
| [TV](../tv/README.md) | `io.wintapo.tv` | 24 / 35 | arm64-v8a, armeabi-v7a | v2 and v3 |

Both APKs passed checksum, signing, alignment, launcher, DEX, embedded typeface, licence and native library checks. Each retained its own v0.3.0 certificate. ARM64 ELF load segments support 16 KiB alignment. Only Internet access is declared. Mobile has no maximum SDK. A review against the SDK 36 API database found the newer storage, window and back-navigation references in version-gated code. Android builds still report the existing Rust provider deprecation warning and Java notices for legacy APIs.

Offline tests covered four Rust tests in the Android bridge, JNI ticket ownership and cancellation, delayed callbacks, playback navigation, 40 lifecycle combinations, 360 H.264 sample frames and six separate demo scenes. Phone tests also covered 64 combinations for starting or stopping a preview, layout limits, page bounds, aspect ratios and G.711 samples.

### Android host tests

[Reproduce with Robolectric](../mobile/tests/host/README.md). The phone ran three tests on each of Android 9, 10, 11, 15 and 16, **15/15 passed**. TV ran one catalogue test on each of Android 9 and 15, **2/2 passed**.

| Phone check | Observed result |
|---|---|
| Six-worker demo | Six independent workers delivered six different H.264 keyframes to a JCodec adapter. The overview showed six active feeds. |
| Geometry | A 412 × 850 dp frame showed 2 × 3 tiles. At 850 × 360 dp it showed 3 × 2. At 320 × 580 dp the six cards fit at default text size. Footer actions met 48 dp minimums. |
| Text at 150% | The compact view scrolled, retired the hidden preview and started a visible preview further down. |
| Interaction | Individual pause survived Pause all and Resume all. Background and foreground, details, focus, previous, next, Back, page changes, 1/2/4/6 layouts, light theme and Indonesian labels passed. |
| Player | A 16:9 sample measured 640 × 360 in an 850 × 360 dp landscape viewport. Controls shared one row. The status badge kept its full width with a short name. |
| Storage | The tests copied PNG-like bytes and MP4-sized test data, protected duplicate names on Android 9 and checked failed writes and MediaStore publication errors. |

The Android images are native host renders with first decoded demo frames placed behind simulated video surfaces. The TV catalogue uses generated entries. No APK was installed on a physical device. Live Android sign-in, real simultaneous decoders, audio output, saved media, remote controls and long-run performance still need on-device testing. See the [handoff](../docs/Handoff.md#remaining-device-checks).

## Reproduce on Windows

The built-in test modes only use the embedded samples. Each run needs a new output directory.

```powershell
.\Build.ps1 -Test -Package -Offline
$exe = (Resolve-Path '.\dist\WinTapo-Windows-x64-Portable\WinTapo.exe').Path
$run = [guid]::NewGuid().ToString('N')
foreach ($check in @("--uji-ui $run-normal","--uji-ui $run-small --kecil",
                     "--cek $run-smoke --kecil --en-gb","--uji $run-stress --kecil --en-gb")) {
    $p = Start-Process -FilePath $exe -ArgumentList $check -Wait -PassThru
    if ($p.ExitCode -ne 0) { throw "Failed $check" }
}
```

## Ringkasan Indonesia

Semua 87 tes Rust offline untuk Windows dan pustaka kamera lulus. Kedua ukuran jendela lulus 43 dari 43 langkah. Uji beban selesai setelah 199 detik dan berakhir dengan nol stream aktif. Penyebab crash Intel yang muncul sebelumnya belum terkonfirmasi. APK HP dan TV lolos pemeriksaan paket dan sertifikat. Sebanyak 15 tes HP dan dua tes TV lulus di laptop. Pengujian perangkat fisik masih diperlukan.
