# WinTapo v0.5.0 verification

Local review on a Windows x64 laptop, 28 December 2026 (WIB). All images and recordings in these checks use the bundled demo or synthetic catalogue entries. No live account, camera movement, microphone transmission or device installation was part of this run.

## Windows x64 Portable

- [Rust results](cargo-test.txt) record **91 passes** across the shared library (42) and Windows viewer (49). Formatting passed. The opt-in public HTTPS test was skipped.
- The [normal window](ui-release.csv) and [compact window](ui-small.csv) each passed **70/70 actions**. Both ran from an extracted copy of the ZIP. A separate earlier run missed the demo button when the window height changed during scripted input. Automated windows now keep their size. Interactive windows are still resizable.
- The [2 × 2 view](windows-zoom-id.png) shows the resolution and status dot below the image, with model, hardware revision, frame rate and actions on hover. The sidebar retains the hardware label. Geometry tests check 1–9 previews with 16:9, 4:3, square, portrait and mixed aspect ratios. At 100% the video rectangle follows the source aspect ratio.
- Interaction tests cover language switching, grid sizes, page changes, pausing, selecting cameras, pinning, manual refresh, single and double clicks, dragging a magnified picture, repeated **+** clicks and the first **−** click after moving from another tile. Two cameras were enlarged and swapped by dragging their captions. Each zoom was reset independently.
- Each run captured a **1920 × 1080 PNG** while zoomed and panned. While recording, the view changed from 200% to 210%. Both MP4 tracks reported **1920 × 1080**. In each file all 43 compressed samples matched the original HD demo in sequence after converting Annex B start codes to MP4 lengths and excluding parameter sets and access unit delimiters.
- The ZIP contained 13 files. Its internal SHA-256 manifest covers the other 12 files. All entries were checked against the tested copy, including the executable, bilingual guide, fonts and licences. File and product versions both read 0.5.0. The [28 imported DLLs](dll-imports.txt) match the previous edition. The Windows executable is unsigned.

### Sustained playback

The [short check](smoke-en-GB.csv) produced 59 samples. The [extended check](stress-en-GB.csv) produced 369 samples over 199 seconds. Both finished all 14 scenarios. A second short run in Indonesian also completed all 14. These are the **last private working set samples** of selected stages in the extended run. They describe one laptop and do not establish system requirements or peak usage.

| Stage | Catalogue | Workers | Fresh streams | Private working set |
|---|---:|---:|---:|---:|
| Six SD previews | 12 | 6 | 6 | 89.9 MiB |
| One HD player | 12 | 1 | 1 | 80.6 MiB |
| Nine SD previews | 12 | 9 | 9 | 116.2 MiB |
| Large catalogue | 1,007 | 6 | 6 | 71.3 MiB |
| Five HD samples | 5 | 5 | 5 | 184.4 MiB |
| Final pause | 5 | 0 | 0 | 22.7 MiB |

An early v0.4.0 stress test failed in the Intel OpenGL module `ig9icd64.dll`. A v0.3.0 event had the same offset. The failure did not recur in these v0.5.0 runs. Its cause remains unconfirmed.

## Android builds

| Edition | Package | Minimum / target API | Native ABI | Signatures |
|---|---|---|---|---|
| [Mobile](../mobile/README.md) | `com.gantech.wintapo.mobile` | 28 / 36 | arm64-v8a | v3 |
| [TV](../tv/README.md) | `io.wintapo.tv` | 24 / 35 | arm64-v8a, armeabi-v7a | v2 and v3 |

Both APKs declare version 0.5.0, code 5 and only the Internet permission. Each signing certificate matches the corresponding v0.4.0 APK. Mobile has no declared maximum SDK. Checks cover checksums, ZIP integrity, signatures, alignment, launcher, DEX classes, native libraries, fonts and licences. ARM64 ELF segments support 16 KiB alignment. The TV APK excludes the phone’s grid workers and touch handler.

The offline bridge checks cover four Rust tests, JNI ticket ownership and cancellation, delayed callbacks, 40 lifecycle combinations and 360 H.264 sample frames. The shared zoom tests exercise the anchor point, 10 percentage point steps, rotation, invalid input, reset and 1,000 pan bounds. Phone checks also cover 64 combinations for starting or stopping previews, layout limits, page bounds, aspect ratios and G.711 samples. Existing Rust provider and Java API deprecation warnings remain.

### Android host tests

[Reproduction instructions](../mobile/tests/host/README.md). The phone passed four tests on each of Android 9, 10, 11, 15 and 16 (**20/20**). TV passed two tests on each of Android 9 and 15 (**4/4**).

| Check | Observed result |
|---|---|
| Phone overview | Six independent workers delivered distinct demo keyframes to a JCodec adapter. The model and received height moved below each picture. A paused tile stopped showing a resolution. |
| Layout | Six tiles fit at 412 × 850 dp and 320 × 580 dp in portrait and 850 × 360 dp in landscape. Page controls stayed near the lower edge in portrait. Footer actions measured at least 48 dp. At 150% text size, scrolling stopped hidden previews. |
| Numbered names | The last digit of each of six similar names remained on a visible line at widths of 320, 412 and 850 dp. Offline labels and models remained visible. |
| Phone gestures | Two-finger input zoomed a thumbnail and the player. Crossing into the adjacent card left that camera unchanged. One finger continued panning. Pinching back and tapping the percentage each restored 100%. |
| Navigation and storage | Independent pause, background and foreground, focus, details, Back, page changes, 1/2/4/6 layouts, themes, language, rotation and storage failure handling passed. |
| TV controls | Synthetic catalogue entries, labels, settings, focusable buttons and remote input passed. Zoom started at 200%. Pan, OK, 10 percentage point adjustments, the 400% limit and Back worked. A 4:3 source occupied 720 × 540 of a 960 × 540 viewport before zoom. |

Phone images show decoded sample frames behind simulated surfaces. The TV test injects a first-frame notification and remote key events. Real Android hardware decoding, playback quality, heat, audio, saving media and remote behaviour still need [physical-device checks](../docs/Handoff.md#remaining-device-checks).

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

Seluruh 91 tes Rust offline lulus. Dua ukuran jendela Windows masing-masing lulus 70 langkah. Foto dan rekaman saat zoom tetap berukuran 1920 × 1080. Seluruh sampel kedua MP4 cocok dengan video sumber. Uji beban selesai dalam 199 detik dan berakhir dengan nol stream aktif. Gangguan grafis Intel dari versi sebelumnya tidak muncul kembali dalam tes ini. Di laptop, 20 tes HP dan empat tes TV lulus. Perilaku pada perangkat Android fisik masih perlu diperiksa.
