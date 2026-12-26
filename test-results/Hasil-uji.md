# WinTapo 0.1.0 for Windows x64

## Release checks

- [Rust tests](cargo-test.txt) cover the viewer and cloud library. 65 passed. The optional network check was excluded from this offline run. Tests include overlapping gateway pages, a replacement camera with an unchanged account total, sync timers, device permissions, media pacing and two languages.
- Both [normal](ui-release.csv) and [compact](ui-small.csv) UI checks completed 23 of 23 steps using generated footage. They exercise sign-in controls, changing language, turning pages, adding a demo camera, pause, recovery and sign-out in an isolated demo.
- The [short benchmark](smoke-en-GB.csv) records 14 scenarios. The 1,007-camera scenario used six workers. Final pause returned to zero. The catalogue is synthetic. This does not claim 1,007 concurrent streams.
- The portable archive was extracted and checked against every entry in its SHA-256 manifest. A silent installation in a temporary folder with spaces was compared byte for byte with the portable files. Its own uninstaller removed the folder. These tests disabled shortcuts and registry writes. [Imported DLLs](dll-imports.txt) were collected from the release executable.

### Reproduce without signing in

Run the following from a freshly extracted portable package with unused output directory names.

```powershell
.\WinTapo.exe --uji-ui normal
.\WinTapo.exe --uji-ui compact --kecil
.\WinTapo.exe --cek smoke --kecil --en-gb
.\WinTapo.exe --demo 1007
```

The CSV fields include seconds, scenario, time within that scenario, catalogue size, workers, fresh streams, accumulated frames, working set, private working set, commit, CPU ticks, processor count and number of HD feeds. Divide private working set bytes by 1,048,576 to obtain MiB. A short sample includes startup and decoder transitions. Use `--uji longer` for longer runs.

## Earlier physical camera tests

These observations came from the development builds on Windows 11 x64 with 8 GB RAM. They were not repeated against a live account for this packaging pass.

- Six remote live feeds reached approximately 14–23 decoded frames per second per camera. The process used 97–109 MiB private working set with five 360p sources and one 720p source. A single focused 1080p feed used 73–84 MiB.
- C100, C200 and C500 returned 1080p recordings with A-law audio. A shared C520WS returned 1440p recordings. All six active feeds could list clips and start playback.
- Directional controls were exercised on owned C200 and C500 devices. The C100 is fixed-lens. The LED and privacy settings tested on owned cameras were restored. No write tests were performed on the shared camera.
- Five owned cameras accepted talk sessions and silent 8 kHz A-law packets. A physical listener still needs to confirm speaker output, clarity and echo. A successful transport test cannot establish those properties.

## Ringkasan Indonesia

Sebanyak 65 tes Rust lulus. Kedua ukuran jendela lulus 23 langkah uji antarmuka. Simulasi 1.007 kamera hanya memakai enam pemutar pada halaman aktif. Data kamera fisik berasal dari uji sebelumnya. Kualitas suara dari speaker kamera masih memerlukan pendengar di lokasi.
