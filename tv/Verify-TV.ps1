# Offline verification. Does not install onto, or require, a connected device.
$ErrorActionPreference='Stop'
Push-Location -LiteralPath $PSScriptRoot
try {
    $apk = (Resolve-Path -LiteralPath 'dist\WinTapo-TV-v0.1.0-alpha.1-arm.apk').Path
    $bt = $env:ANDROID_BUILD_TOOLS
    $java = Join-Path $env:JAVA_HOME 'bin\java.exe'
    $javac = Join-Path $env:JAVA_HOME 'bin\javac.exe'
    $target = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { Join-Path $PSScriptRoot 'target' }
    $test = Join-Path $PSScriptRoot 'build\jvm-tests'
    New-Item -ItemType Directory -Force -Path $test | Out-Null
    & $java -jar "$bt\lib\apksigner.jar" verify --verbose $apk
    if ($LASTEXITCODE -ne 0) { throw 'APK signature failed' }
    & "$bt\zipalign.exe" -c 4 $apk
    if ($LASTEXITCODE -ne 0) { throw 'Invalid APK alignment' }
    $actual=(Get-FileHash -LiteralPath $apk -Algorithm SHA256).Hash.ToLowerInvariant()
    if ((Get-Content -LiteralPath dist\SHA256SUMS.txt -Raw).Trim() -cne ($actual+'  '+[IO.Path]::GetFileName($apk))) { throw 'SHA-256 mismatch' }
    $manifest = & "$bt\aapt2.exe" dump badging $apk
    if ($LASTEXITCODE -ne 0) { throw 'Cannot inspect application manifest' }
    foreach ($marker in @("package: name='io.wintapo.tv'", "minSdkVersion:'24'", "targetSdkVersion:'35'",
        "leanback-launchable-activity: name='io.wintapo.tv.MainActivity'", "uses-feature-not-required: name='android.hardware.touchscreen'",
        "'arm64-v8a'", "'armeabi-v7a'")) {
        if (!($manifest -match [regex]::Escape($marker))) { throw "Missing $marker" }
    }
    $perms = @($manifest -match '^uses-permission')
    if ($perms.Count -ne 1 -or $perms[0] -notmatch "name='android.permission.INTERNET'") { throw 'Unexpected permission' }
    Add-Type -AssemblyName System.IO.Compression.FileSystem
    $z=[IO.Compression.ZipFile]::OpenRead($apk)
    try {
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
                if ($entry.FullName -like 'lib/*') {
                    $arch=if ($entry.FullName -like 'lib/arm64-v8a/*') {183} else {40}
                    if ($bytes[18] -ne $arch) { throw 'Library architecture mismatch' }
                    foreach ($method in 'request','watch','selectStream') {
                        if (!$raw.Contains("Java_io_wintapo_tv_MainActivity_$method")) { throw 'JNI symbol missing' }
                    }
                }
            } finally { $stream.Dispose(); $buf.Dispose() }
        }
    } finally { $z.Dispose() }
    & cargo fmt --all -- --check
    if ($LASTEXITCODE -ne 0) { throw 'Rust formatting failed' }
    & cargo test --locked --offline --quiet
    if ($LASTEXITCODE -ne 0) { throw 'Native tests failed' }
    & cargo build --locked --offline --quiet
    if ($LASTEXITCODE -ne 0) { throw 'Host JNI build failed' }
    & $javac -d $test java\Avc.java tests\AvcTest.java tests\MainActivity.java
    if ($LASTEXITCODE -ne 0) { throw 'Test compilation failed' }
    & $java -cp $test io.wintapo.tv.AvcTest ..\assets\sd.h264pack ..\assets\hd.h264pack
    if ($LASTEXITCODE -ne 0) { throw 'H.264 samples failed' }
    & $java "-Djava.library.path=$target\debug" -cp $test io.wintapo.tv.MainActivity
    if ($LASTEXITCODE -ne 0) { throw 'JNI test failed' }
    Write-Host 'APK integrity, manifest, ABIs and offline host checks passed.'
} finally { Pop-Location }
