# Optional Windows host rendering and capture tests. No device or Tapo account.
[CmdletBinding()]
param(
    [Parameter(Mandatory)][string]$Tools,
    [Parameter(Mandatory)][string]$Java21,
    [ValidateSet(28,29,30,35,36)][int[]]$Api,
    [switch]$TV
)
$ErrorActionPreference='Stop'
$repo=(Resolve-Path "$PSScriptRoot\..\..\..").Path
$toolsRoot=(Resolve-Path -LiteralPath $Tools).Path
$vm=(Resolve-Path -LiteralPath $Java21).Path
$target=if($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { "$repo\tv\target" }
$sdk=Join-Path $toolsRoot 'android-jvm'
$compileSdk=@(Get-ChildItem -LiteralPath $sdk -Filter 'android-all-instrumented-16-*-i7.jar')
if ($compileSdk.Count -ne 1) { throw 'Provide exactly one API 36 instrumented JAR in android-jvm.' }
if (!(Test-Path -LiteralPath "$target\debug\wintapo_tv.dll")) { throw 'Run Verify-Mobile.ps1 or Verify-TV.ps1 first.' }
$classpath="$toolsRoot\robo\*;$($compileSdk[0].FullName)"
$out=Join-Path $toolsRoot ('results-' + [Guid]::NewGuid().ToString('N'))
$classes=Join-Path $out 'classes'
New-Item -ItemType Directory -Path $classes -Force | Out-Null
if ($TV) {
    if (!$Api) { $Api=@(28,35) }
    if ($Api | Where-Object { $_ -notin 28,35 }) { throw 'Choose 28 or 35 for TV host tests.' }
    $apk="$repo\tv\dist\WinTapo-TV-v0.6.0-arm.apk"
    $dirs=@("$repo\tv\java","$repo\tv\tests\host")
    $tests=@('io.wintapo.tv.TvCatalogueTest')
    $package='com.gantech.wintapo.tv'
} else {
    if (!$Api) { $Api=@(28,29,30,35,36) }
    $apk="$repo\mobile\dist\WinTapo-Mobile-v0.6.0-arm64.apk"
    $dirs=@("$repo\tv\java","$repo\mobile\java",$PSScriptRoot)
    $tests=@('com.gantech.wintapo.mobile.WallRenderTest','io.wintapo.tv.CaptureStoreTest')
    $package='com.gantech.wintapo.mobile'
}
Copy-Item -LiteralPath $apk -Destination "$out\assets.apk"
$sources=@(Get-ChildItem -LiteralPath $dirs -Filter '*.java' -File | ForEach-Object FullName)
if (!$TV) { $sources+="$repo\tv\tests\host\LauncherTest.java" }
$tests+='io.wintapo.tv.LauncherTest'
& "$env:JAVA_HOME\bin\javac.exe" -encoding UTF-8 -cp "$env:ANDROID_JAR;$classpath" -d $classes @sources
if($LASTEXITCODE -ne 0) { throw 'Host Java compilation failed.' }
foreach ($level in $Api) {
    $renders="$out\api-$level"
    New-Item -ItemType Directory -Path $renders -Force | Out-Null
    Write-Host "Testing Android API $level"
    # A fresh VM per SDK keeps JNI library ownership with its Android classloader.
    & $vm '-Xmx780m' "-Djava.library.path=$target\debug" '-Drobolectric.offline=true' `
        "-Drobolectric.enabledSdks=$level" "-Drobolectric.dependency.dir=$sdk" `
        "-Dwintapo.out=$renders" "-Dwintapo.assets=$out\assets.apk" "-Dwintapo.package=$package" -cp "$classes;$classpath" `
        org.junit.runner.JUnitCore @tests
    if($LASTEXITCODE -ne 0) { throw "Android host tests failed on API $level." }
}
Write-Host "Host renders saved in $out"
