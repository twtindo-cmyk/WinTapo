# Offline verification. Does not install onto, or require, a connected device.
[CmdletBinding()]
param([switch]$Mobile)
$ErrorActionPreference='Stop'

function Test-Arm64PageAlignment([byte[]]$elf) {
    # ELF64 program headers. Every load segment must support Android's 16 KiB pages.
    if ($elf[4] -ne 2 -or $elf[5] -ne 1) { throw 'Expected ELF64 little-endian' }
    $offset=[BitConverter]::ToInt32($elf,32)
    $stride=[BitConverter]::ToUInt16($elf,54)
    $count=[BitConverter]::ToUInt16($elf,56)
    $loads=0
    for ($i=0; $i -lt $count; $i++) {
        $p=$offset+$i*$stride
        if ([BitConverter]::ToUInt32($elf,$p) -ne 1) { continue }
        $loads++
        if ([BitConverter]::ToUInt64($elf,$p+48) -lt 16384 -or
            [BitConverter]::ToUInt64($elf,$p+8)%16384 -ne [BitConverter]::ToUInt64($elf,$p+16)%16384) {
            throw 'ARM64 load segment not aligned to 16 KiB'
        }
    }
    if (!$loads) { throw 'Missing ELF load segments' }
    Write-Host "$loads ARM64 ELF segments aligned for 16 KiB pages."
}

Push-Location -LiteralPath $PSScriptRoot
try {
    $apk = if ($Mobile) { (Resolve-Path -LiteralPath '..\mobile\dist\WinTapo-Mobile-v0.6.0-arm64.apk').Path }
           else { (Resolve-Path -LiteralPath 'dist\WinTapo-TV-v0.6.0-arm.apk').Path }
    $bt = $env:ANDROID_BUILD_TOOLS
    $java = Join-Path $env:JAVA_HOME 'bin\java.exe'
    $javac = Join-Path $env:JAVA_HOME 'bin\javac.exe'
    $target = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { Join-Path $PSScriptRoot 'target' }
    $test = Join-Path $PSScriptRoot 'build\jvm-tests'
    New-Item -ItemType Directory -Force -Path $test | Out-Null
    & $java -jar "$bt\lib\apksigner.jar" verify --verbose $apk
    if ($LASTEXITCODE -ne 0) { throw 'APK signature failed' }
    & "$bt\zipalign.exe" -c -P 16 4 $apk
    if ($LASTEXITCODE -ne 0) { throw 'Invalid APK alignment' }
    $actual=(Get-FileHash -LiteralPath $apk -Algorithm SHA256).Hash.ToLowerInvariant()
    $sums=Join-Path (Split-Path -Parent $apk) 'SHA256SUMS.txt'
    if ((Get-Content -LiteralPath $sums -Raw).Trim() -cne ($actual+'  '+[IO.Path]::GetFileName($apk))) { throw 'SHA-256 mismatch' }
    $manifest = & "$bt\aapt2.exe" dump badging $apk
    if ($LASTEXITCODE -ne 0) { throw 'Cannot inspect application manifest' }
    $markers=@("versionCode='6'", "versionName='0.6.0'", "'arm64-v8a'")
    if ($Mobile) {
        $markers+=@("package: name='com.gantech.wintapo.mobile'", "minSdkVersion:'28'", "targetSdkVersion:'36'",
            "launchable-activity: name='com.gantech.wintapo.mobile.PhoneActivity'", "uses-feature: name='android.hardware.touchscreen'")
        if ($manifest -match 'leanback|armeabi-v7a|x86|maxSdkVersion') { throw 'Unexpected device, ABI or maximum SDK requirement' }
    } else {
        $markers+=@("package: name='com.gantech.wintapo.tv'", "minSdkVersion:'24'", "targetSdkVersion:'35'",
            "leanback-launchable-activity: name='io.wintapo.tv.MainActivity'", "uses-feature-not-required: name='android.hardware.touchscreen'",
            "'armeabi-v7a'")
    }
    foreach ($marker in $markers) {
        if (!($manifest -match [regex]::Escape($marker))) { throw "Missing $marker" }
    }
    $perms = @($manifest -match '^uses-permission')
    if ($perms.Count -ne 1 -or $perms[0] -notmatch "name='android.permission.INTERNET'") { throw 'Unexpected permission' }
    foreach ($api in 26,33) {
        $icon=& "$bt\aapt2.exe" dump xmltree $apk --file "res/mipmap-anydpi-v$api/wintapo.xml"
        if ($LASTEXITCODE -ne 0 -or !($icon -match 'E: adaptive-icon') -or !($icon -match 'E: foreground') -or
            !($icon -match 'E: background') -or ($api -eq 33 -and !($icon -match 'E: monochrome'))) {
            throw "Missing adaptive icon layers for API $api"
        }
    }
    Add-Type -AssemblyName System.IO.Compression.FileSystem
    $z=[IO.Compression.ZipFile]::OpenRead($apk)
    try {
        if (!$z.GetEntry('lib/arm64-v8a/libwintapo_tv.so') -or !$z.GetEntry('classes.dex')) { throw 'Missing code' }
        foreach ($resource in 'res/drawable/wintapo_colour.xml','res/drawable/wintapo_mono.xml','res/mipmap-xxxhdpi-v4/wintapo.png') {
            if (!$z.GetEntry($resource)) { throw "Missing launcher artwork $resource" }
        }
        if (!$Mobile -and !$z.GetEntry('res/drawable-xhdpi-v4/banner.png')) { throw 'Missing TV banner' }
        foreach ($asset in 'GoogleSansFlex-Regular.ttf','GoogleSansFlex-SemiBold.ttf','GoogleSansFlex-OFL.txt') {
            $font=$z.GetEntry("assets/$asset")
            if (!$font) { throw "Missing offline typography asset $asset" }
            $original=if ($asset.EndsWith('.ttf')) { "..\assets\fonts\$asset" } else { "..\licenses\$asset" }
            $stream=$font.Open()
            try {
                if ((Get-FileHash -InputStream $stream).Hash -ne (Get-FileHash -LiteralPath $original).Hash) { throw "Asset hash mismatch for $asset" }
            } finally { $stream.Dispose() }
        }
        foreach ($entry in $z.Entries) {
            if ($entry.FullName -match '(?i)(\.p12|\.jks|\.dpapi|\.key|\.keystore|\.log)$') { throw 'Private file in APK' }
            $stream=$entry.Open()
            $buf=[IO.MemoryStream]::new()
            try {
                $stream.CopyTo($buf)
                $bytes=$buf.ToArray()
                $raw=[Text.Encoding]::ASCII.GetString($bytes)
                if ($raw -match '(?i)[A-Z]:[\\/]Users[\\/]|\.sorot-build|-----BEGIN (RSA |EC )?PRIVATE KEY|github_pat_|gh[pousr]_[A-Za-z0-9]{30,}') {
                    throw "Unwanted build data in $($entry.FullName)"
                }
                if ($entry.FullName -eq 'classes.dex') {
                    $dex=Join-Path $test 'verified.dex'
                    [IO.File]::WriteAllBytes($dex,$bytes)
                    $classes=& "$bt\dexdump.exe" $dex
                    if ($LASTEXITCODE -ne 0) { throw 'Cannot inspect DEX classes' }
                    $required=@("Class descriptor  : 'Lio/wintapo/tv/MainActivity;'","Class descriptor  : 'Lio/wintapo/tv/VideoZoom;'",
                        "name          : 'onFrame'","name          : 'onAudio'")
                    if ($Mobile) { $required+=@("Class descriptor  : 'Lcom/gantech/wintapo/mobile/PhoneActivity;'","name          : 'onBackInvoked'",
                        "Class descriptor  : 'Lcom/gantech/wintapo/mobile/ZoomTouch;'",
                        "Class descriptor  : 'Lcom/gantech/wintapo/mobile/CameraOrder;'",
                        "Class descriptor  : 'Lcom/gantech/wintapo/mobile/CameraWall;'","Class descriptor  : 'Lio/wintapo/tv/PreviewStream;'") }
                    elseif ($classes -match 'Lio/wintapo/tv/PreviewStream;|Lcom/gantech/wintapo/mobile/') { throw 'Phone classes in TV package' }
                    foreach ($label in $required) {
                        if (!($classes -match [regex]::Escape($label))) { throw "Missing Android class or method $label" }
                    }
                }
                if ($entry.FullName -like 'lib/*') {
                    $arch=if ($entry.FullName -like 'lib/arm64-v8a/*') {183} else {40}
                    if ($bytes[18] -ne $arch) { throw 'Library architecture mismatch' }
                    if ($arch -eq 183) { Test-Arm64PageAlignment $bytes }
                    elseif ($Mobile) { throw 'Non-ARM64 library in mobile APK' }
                    foreach ($method in 'request','watch','selectStream','listen','selectPreview','stopPreview') {
                        if (!$raw.Contains("Java_io_wintapo_tv_MainActivity_$method")) { throw 'JNI symbol missing' }
                    }
                }
            } finally { $stream.Dispose(); $buf.Dispose() }
        }
    } finally { $z.Dispose() }
    & cargo fmt -p wintapo-tv -- --check
    if ($LASTEXITCODE -ne 0) { throw 'Rust formatting failed' }
    & cargo test --locked --offline --quiet
    if ($LASTEXITCODE -ne 0) { throw 'Native tests failed' }
    & cargo build --locked --offline --quiet
    if ($LASTEXITCODE -ne 0) { throw 'Host JNI build failed' }
    if ($Mobile) {
        & $javac -encoding UTF-8 -d $test ..\mobile\java\PlaybackMath.java ..\mobile\tests\PlaybackTest.java ..\mobile\java\WallState.java ..\mobile\tests\WallStateTest.java ..\mobile\java\CameraOrder.java ..\mobile\tests\CameraOrderTest.java
        if ($LASTEXITCODE -ne 0) { throw 'Mobile test compilation failed' }
        & $java -cp $test com.gantech.wintapo.mobile.PlaybackTest
        if ($LASTEXITCODE -ne 0) { throw 'Mobile tests failed' }
        & $java -cp $test com.gantech.wintapo.mobile.WallStateTest
        if ($LASTEXITCODE -ne 0) { throw 'Mobile grid tests failed' }
        & $java -cp $test com.gantech.wintapo.mobile.CameraOrderTest
        if ($LASTEXITCODE -ne 0) { throw 'Camera order tests failed' }
    }
    & $javac -encoding UTF-8 -d $test java\Screen.java tests\ScreenTest.java java\VideoZoom.java tests\VideoZoomTest.java java\Avc.java java\DemoFrames.java tests\AvcTest.java tests\MainActivity.java
    if ($LASTEXITCODE -ne 0) { throw 'Test compilation failed' }
    & $java -cp $test io.wintapo.tv.VideoZoomTest
    if ($LASTEXITCODE -ne 0) { throw 'Zoom verification failed' }
    & $java -cp $test io.wintapo.tv.ScreenTest
    if ($LASTEXITCODE -ne 0) { throw 'Back routing or stream lifecycle tests failed' }
    & $java -cp $test io.wintapo.tv.AvcTest ..\assets\sd.h264pack ..\assets\hd.h264pack
    if ($LASTEXITCODE -ne 0) { throw 'H.264 samples failed' }
    & $java "-Djava.library.path=$target\debug" -cp $test io.wintapo.tv.MainActivity
    if ($LASTEXITCODE -ne 0) { throw 'JNI test failed' }
    Write-Host 'APK integrity, manifest, ABIs and offline host checks passed.'
} finally { Pop-Location }
