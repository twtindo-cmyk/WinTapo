# WinTapo v0.6.0 verification

Release checks on a Windows x64 laptop, 2 January 2027 (WIB). All images and recordings in these checks use the bundled demo or synthetic catalogue entries. No live account, camera movement, microphone transmission or device installation was part of this run.

## Windows x64 Portable

- [Rust results](cargo-test.txt) record **92 passes** across the shared library (42) and Windows viewer (50). Formatting passed. The opt-in public HTTPS test was skipped.
- The [normal window](ui-release.csv) and [compact window](ui-small.csv) each passed **70/70 actions**. Both ran from an extracted copy of the ZIP.
- The [2 × 2 view](windows-zoom-id.png) shows the resolution and status dot below the image, with model, hardware revision, frame rate and actions on hover. The sidebar retains the hardware label. Geometry tests check 1–9 previews with 16:9, 4:3, square, portrait and mixed aspect ratios. At 100% the video rectangle follows the source aspect ratio.
- Interaction tests cover language switching, grid sizes, page changes, pausing, selecting cameras, pinning, manual refresh, single and double clicks, dragging a magnified picture, repeated **+** clicks and the first **−** click after moving from another tile. Two cameras were enlarged and swapped by dragging their captions. Each zoom was reset independently.
- Each run captured a **1920 × 1080 PNG** while zoomed and panned. While recording, the view changed from 200% to 210%. Both MP4 tracks reported **1920 × 1080**. All 138 compressed samples (67 and 71) matched the original HD demo in sequence after converting Annex B start codes to MP4 lengths and excluding parameter sets and access unit delimiters.
- The ZIP contained 13 files. Its internal SHA-256 manifest covers the other 12 files. All entries were checked against the tested copy, including the executable, bilingual guide, fonts and licences. File and product versions both read 0.6.0. The executable contains nine icon sizes from 16 to 256 pixels. The [28 imported DLLs](dll-imports.txt) match the previous edition. The Windows executable is unsigned.

### Sustained playback

The [short check](smoke-en-GB.csv) produced 60 samples. The [extended check](stress-en-GB.csv) produced 379 samples over about 200 seconds. Both finished all 14 scenarios. A second short run in Indonesian also completed all 14. These are the **last private working set samples** of selected stages in the extended run. They describe one laptop and do not establish system requirements or peak usage.

| Stage | Catalogue | Workers | Fresh streams | Private working set |
|---|---:|---:|---:|---:|
| Six SD previews | 12 | 6 | 6 | 88.6 MiB |
| One HD player | 12 | 1 | 1 | 77.0 MiB |
| Nine SD previews | 12 | 9 | 9 | 112.3 MiB |
| Large catalogue | 1,007 | 6 | 6 | 88.6 MiB |
| Five HD samples | 5 | 5 | 5 | 226.4 MiB |
| Final pause | 5 | 0 | 0 | 33.8 MiB |

An early v0.4.0 stress test failed in the Intel OpenGL module `ig9icd64.dll`. A v0.3.0 event had the same offset. The failure did not recur in these v0.6.0 runs. Its cause remains unconfirmed.

## Android builds

| Edition | Package | Minimum / target API | Native ABI | Signatures |
|---|---|---|---|---|
| [Mobile](../mobile/README.md) | `com.gantech.wintapo.mobile` | 28 / 36 | arm64-v8a | v3 |
| [TV](../tv/README.md) | `com.gantech.wintapo.tv` | 24 / 35 | arm64-v8a, armeabi-v7a | v2 and v3 |

Both APKs declare version 0.6.0, code 6 and only the Internet permission. Each signing certificate matches its published v0.4.0 and local v0.5.0 APKs. Mobile retains its application ID. TV installs alongside the old `io.wintapo.tv` package. See the [TV migration instructions](../tv/README.md#moving-to-the-new-tv-app). Mobile has no declared maximum SDK. Checks cover checksums, ZIP integrity, signatures, alignment, launcher, DEX classes, native libraries, fonts and licences. ARM64 ELF segments support 16 KiB alignment. The TV APK excludes the phone’s grid workers and touch handler.

The offline bridge checks cover four Rust tests, JNI ticket ownership and cancellation, delayed callbacks, 40 lifecycle combinations and 360 H.264 sample frames. The shared zoom tests exercise the anchor point, 10 percentage point steps, rotation, invalid input, reset and 1,000 pan bounds. Phone checks also cover 64 combinations for starting or stopping previews, layout limits, page bounds, aspect ratios and G.711 samples. [Order checks](../mobile/tests/CameraOrderTest.java) exercise account isolation, missing and new cameras, refresh and 2,000 swaps with undo. Existing Rust provider and Java API deprecation warnings remain.

### Android host tests

[Reproduction instructions](../mobile/tests/host/README.md). The phone passed eight tests on each of Android 9, 10, 11, 15 and 16 (**40/40**). TV passed three tests on each of Android 9 and 15 (**6/6**).

| Check | Observed result |
|---|---|
| Phone overview | Six independent workers delivered distinct demo keyframes to a JCodec adapter. The model and received height moved below each picture. A paused tile stopped showing a resolution. |
| Layout | Six tiles fit at 412 × 850 dp and 320 × 580 dp in portrait and 850 × 360 dp in landscape. Page controls stayed near the lower edge in portrait. Footer actions measured at least 48 dp. At 150% text size, scrolling stopped hidden previews. |
| Numbered names | The last digit of each of six similar names remained on a visible line at widths of 320, 412 and 850 dp. Offline labels and models remained visible. |
| Phone gestures | Two-finger input zoomed a thumbnail and the player. Crossing into the adjacent card left that camera unchanged. One finger continued panning. Pinching back and tapping the percentage each restored 100%. |
| [Grid ordering](mobile-order.png) | Long press, continuous drag, tap-to-swap, selection and cancellation passed. Saving on the same page reused workers. A moved camera kept its pause state and its demo scene. |
| [List](mobile-order-list.png) and [landscape](mobile-order-wide.png) | Cross-page swaps, list grip, undo, Back, language, large text, page-number visibility and order on a fresh activity passed. |
| [Launcher artwork](launcher.png) | Both APKs loaded a white background and a blue and teal lens. On APIs 35 and 36 the monochrome silhouette fitted the adaptive safe area. The two tints are examples. Both API 35 renders matched byte for byte. See the [TV banner](tv-banner.png). |
| Navigation and storage | Independent pause, background and foreground, focus, details, Back, page changes, 1/2/4/6 layouts, themes, language, rotation and storage failure handling passed. |
| TV controls | Synthetic catalogue entries, labels, settings, focusable buttons and remote input passed. Zoom started at 200%. Pan, OK, 10 percentage point adjustments, the 400% limit and Back worked. A 4:3 source occupied 720 × 540 of a 960 × 540 viewport before zoom. |

Phone images show decoded sample frames behind simulated surfaces. A test double supplies list stills. No physical launcher or wallpaper was used. The TV test injects a first-frame notification and remote key events. Real Android hardware decoding, playback quality, heat, audio, saving media and remote behaviour still need [physical-device checks](../docs/Handoff.md#remaining-device-checks).

## Reproduce on Windows

Run from the repository root. Each test creates its own output directory. The interaction runs write a `passed.txt` marker only if every step passes.

```powershell
.\Build.ps1 -Test -Package -Offline
$exe = (Resolve-Path '.\dist\WinTapo-Windows-x64-Portable\WinTapo.exe').Path
$run = [guid]::NewGuid().ToString('N')
foreach ($check in @("--uji-ui $run-normal","--uji-ui $run-small --kecil",
                     "--cek $run-smoke --kecil --en-gb","--uji $run-stress --kecil --en-gb")) {
    $p = Start-Process -WindowStyle Hidden -FilePath $exe -ArgumentList $check -Wait -PassThru
    if ($p.ExitCode -ne 0) { throw "Failed $check" }
}
foreach ($size in 'normal','small') {
    if ((Get-Content -LiteralPath "$run-$size\passed.txt" -Raw -ErrorAction Stop).Trim() -ne '70/70') {
        throw "Incomplete UI run for $size"
    }
}
```

## Ringkasan Indonesia

Seluruh 92 tes Rust offline lulus. Dua ukuran jendela Windows masing-masing lulus 70 langkah. Foto dan rekaman saat zoom tetap berukuran 1920 × 1080. Seluruh 138 sampel kedua MP4 cocok dengan video sumber. Uji beban selesai dalam sekitar 200 detik dan berakhir dengan nol stream aktif. Gangguan grafis Intel dari versi sebelumnya tidak muncul kembali dalam tes ini. Di laptop, 40 tes HP dan enam tes TV lulus, termasuk urutan kamera di HP dan ikon dari kedua APK. Launcher, gestur, pemutaran dan perekaman di perangkat Android fisik masih perlu diperiksa.
