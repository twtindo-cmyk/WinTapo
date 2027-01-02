# Android host checks

These optional tests exercise the Android Views from the APK sources on a Windows laptop. They use the packaged fonts and demo assets. The JVM loads the **host** JNI library built by the normal verification step. They never install an APK, sign in or connect to a camera.

## Prepare once

1. Follow the [Mobile](../../README.md#build-and-verify-on-windows) or [TV](../../../tv/README.md#build-on-windows) instructions, including the verification step. Keep the same `CARGO_TARGET_DIR`, JDK 17 `JAVA_HOME` and API 36 `ANDROID_JAR` for compilation. Use a separate Java 21 runtime for Robolectric.
2. Pick a writable tools directory outside the checkout. Use a path without spaces on Windows because native resources in some Robolectric class loaders can fail to open an encoded URL. Create `robo` and `android-jvm` in it.
3. From this directory, resolve the [host-only dependencies](pom.xml) with Maven. Replace the example paths below. AndroidX supplies two AARs. Expose each one's `classes.jar` under its own filename on the Java class path.

```powershell
$tools = 'D:\WinTapoTestTools'
$java21 = 'D:\Java21\bin\java.exe'
New-Item -ItemType Directory -Force -Path "$tools\robo","$tools\android-jvm"
mvn -f pom.xml dependency:copy-dependencies "-DoutputDirectory=$tools\robo"
Add-Type -AssemblyName System.IO.Compression.FileSystem
foreach ($aar in Get-ChildItem -LiteralPath "$tools\robo" -Filter '*.aar') {
    $zip = [IO.Compression.ZipFile]::OpenRead($aar.FullName)
    try {
        $entry = $zip.GetEntry('classes.jar')
        if ($entry) {
            $dest = Join-Path $aar.DirectoryName ($aar.BaseName + '.jar')
            [IO.Compression.ZipFileExtensions]::ExtractToFile($entry,$dest,$true)
        }
    } finally { $zip.Dispose() }
}
```

4. Copy these Robolectric SDK JARs to `android-jvm`. The API 36 JAR is also needed on the compile class path. The host test run itself is offline.

```powershell
$versions = @('9-robolectric-4913185-2-i7','10-robolectric-5803371-i7',
              '11-robolectric-6757853-i7','15-robolectric-13954326-i7',
              '16-robolectric-13921718-i7')
foreach ($version in $versions) {
    mvn dependency:copy "-Dartifact=org.robolectric:android-all-instrumented:$version" "-DoutputDirectory=$tools\android-jvm"
}
```

## Run the tests

```powershell
.\Verify-Host.ps1 -Tools $tools -Java21 $java21
.\Verify-Host.ps1 -Tools $tools -Java21 $java21 -TV
```

Use `-Api 28` to isolate Android 9. The full Mobile run covers APIs 28, 29, 30, 35 and 36. The TV run covers 28 and 35. Each SDK runs in a fresh JVM to isolate native library loading. The script writes class files and PNGs to a new directory under the tools root.

- [WallRenderTest](WallRenderTest.java) exercises the phone activity, page sizes, visibility, theme and language changes, tap targets, individual and global pause, player selection, Back and text scaling. It also checks the pager gap, numbered names, two-finger zoom across a tile boundary, one-finger panning and the player’s reset button. The six workers read the bundled H.264 clips. A Robolectric codec adapter passes keyframes through JCodec. The first decoded images are placed behind the transparent textures for rendering because this host has no Android display compositor.
- The ordering cases send long presses, drags and taps to the real grid and list. They verify same-page worker reuse, cross-page swaps, undo, cancellation, saved order on a fresh activity, large text, language changes, the landscape page number and separation of account and demo layouts. List pictures use a test substitute for the texture readback. [CameraOrderTest](../CameraOrderTest.java) runs separately in APK verification and exercises identity reconciliation and 2,000 swaps with undo.
- [LauncherTest](../../../tv/tests/host/LauncherTest.java) loads the compiled resource from each signed APK. It checks a white adaptive background and the coloured foreground, then checks the monochrome layer on API 33 and above. The two example tints in `launcher.png` simulate launcher palettes. A physical launcher's wallpaper settings remain a device check.
- [CaptureStoreTest](CaptureStoreTest.java) verifies destination selection, byte copies, duplicate names and cleanup with a temporary folder and a test content provider. It does not evaluate camera image quality or real MediaMuxer output.
- [TvCatalogueTest](../../../tv/tests/host/TvCatalogueTest.java) supplies synthetic catalogue data, checks labels and focusable controls, switches languages, cancels sign-out and verifies that no player is created in the catalogue. A separate player test simulates a first frame and dispatches remote key events to check zoom, pan, a 4:3 source, the 400% limit and Back.

These tests do not measure real MediaCodec throughput, simultaneous hardware capacity, heat, camera relay stability, Android Keystore behaviour or physical remote navigation. Use the [device checklist](../../../docs/Handoff.md#remaining-device-checks) for the next validation pass.
