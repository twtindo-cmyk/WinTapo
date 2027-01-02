# Windows build. Dependencies and signing keys stay outside the repository.
[CmdletBinding()]
param([switch]$Offline,[switch]$Mobile)
$ErrorActionPreference = 'Stop'
function Invoke-TvTool {
    param([string]$Program, [string[]]$Params)
    & $Program @Params
    if ($LASTEXITCODE -ne 0) { throw "$Program exited with $LASTEXITCODE" }
}
Push-Location -LiteralPath $PSScriptRoot
try {
    foreach ($name in 'JAVA_HOME','ANDROID_JAR','ANDROID_BUILD_TOOLS','ANDROID_NDK_HOME') {
        if (![Environment]::GetEnvironmentVariable($name)) { throw "Set $name first" }
    }
    if (!$env:CARGO_HOME) { $env:CARGO_HOME=Join-Path $HOME '.cargo' }
    if (!$env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR=Join-Path $PSScriptRoot 'target' }
    $project=if ($Mobile) { (Resolve-Path -LiteralPath '..\mobile').Path } else { $PSScriptRoot }
    $flavour=if ($Mobile) { 'mobile' } else { 'tv' }
    $appName=if ($Mobile) { 'WinTapo Mobile' } else { 'WinTapo TV' }
    $manifest=Join-Path $project 'AndroidManifest.xml'
    $minApi=([xml](Get-Content -Raw -LiteralPath $manifest)).manifest.'uses-sdk'.minSdkVersion
    & .\Native.ps1 -Offline:$Offline -Arm64Only:$Mobile
    $bt=$env:ANDROID_BUILD_TOOLS
    $jar=$env:ANDROID_JAR
    $java=Join-Path $env:JAVA_HOME 'bin\java.exe'
    $javac=Join-Path $env:JAVA_HOME 'bin\javac.exe'
    $out=Join-Path $project ('build\' + [Guid]::NewGuid().ToString('N'))
    foreach ($dir in 'res\drawable-xhdpi','assets','classes','dex','lib\arm64-v8a','lib\armeabi-v7a') {
        New-Item -ItemType Directory -Force -Path (Join-Path $out $dir) | Out-Null
    }
    Copy-Item -LiteralPath 'res' -Destination $out -Recurse -Force
    Invoke-TvTool $java @('-Djava.awt.headless=true','tools\Artwork.java',"$out\res",$flavour)
    foreach ($p in '..\LICENSE','..\assets\sd.h264pack','..\licenses\Tapo-Desktop-MIT.txt','..\licenses\Topo-MIT.txt','THIRD-PARTY.txt',
                    '..\assets\fonts\GoogleSansFlex-Regular.ttf','..\assets\fonts\GoogleSansFlex-SemiBold.ttf','..\licenses\GoogleSansFlex-OFL.txt') {
        Copy-Item -LiteralPath $p -Destination "$out\assets"
    }
    $files=@('lib/arm64-v8a/libwintapo_tv.so','classes.dex')
    Copy-Item -LiteralPath "$env:CARGO_TARGET_DIR\aarch64-linux-android\release\libwintapo_tv.so" -Destination "$out\lib\arm64-v8a"
    if (!$Mobile) {
        $files+='lib/armeabi-v7a/libwintapo_tv.so'
        Copy-Item -LiteralPath "$env:CARGO_TARGET_DIR\armv7-linux-androideabi\release\libwintapo_tv.so" -Destination "$out\lib\armeabi-v7a"
    }
    Invoke-TvTool "$bt\aapt2.exe" @('compile','--dir',"$out\res",'-o',"$out\res.zip")
    Invoke-TvTool "$bt\aapt2.exe" @('link','-I',$jar,'--manifest',$manifest,'-A',"$out\assets",'-o',"$out\base.apk", "$out\res.zip")
    $sources=@(Get-ChildItem -LiteralPath java -File -Filter '*.java' | ForEach-Object { $_.FullName })
    if ($Mobile) { $sources+=@(Get-ChildItem -LiteralPath "$project\java" -File -Filter '*.java' | ForEach-Object { $_.FullName }) }
    Invoke-TvTool $javac (@('-g:none','-source','8','-target','8','-encoding','UTF-8','-bootclasspath',"$bt\core-lambda-stubs.jar;$jar",'-d',"$out\classes")+$sources)
    $classes=@(Get-ChildItem -LiteralPath "$out\classes" -Recurse -File -Filter '*.class' | ForEach-Object { $_.FullName })
    Invoke-TvTool $java (@('-Xmx384m','-cp',"$bt\lib\d8.jar",'com.android.tools.r8.D8','--release','--lib',$jar,'--min-api',$minApi,'--output',"$out\dex")+$classes)
    Add-Type -AssemblyName System.IO.Compression.FileSystem
    $zip=[IO.Compression.ZipFile]::Open("$out\base.apk",'Update')
    try {
        foreach ($name in $files) {
            $file=if ($name -eq 'classes.dex') { "$out\dex\classes.dex" } else { Join-Path $out $name }
            [IO.Compression.ZipFileExtensions]::CreateEntryFromFile($zip,$file,$name) | Out-Null
        }
    } finally { $zip.Dispose() }
    Invoke-TvTool "$bt\zipalign.exe" @('-f','-P','16','4',"$out\base.apk","$out\aligned.apk")
    $dir=Join-Path $env:LOCALAPPDATA 'WinTapo\Signing'
    New-Item -ItemType Directory -Path $dir -Force | Out-Null
    $store=Join-Path $dir "$flavour.p12"
    $cred=Join-Path $dir "$flavour.dpapi"
    $keyAlias="wintapo$flavour"
    Add-Type -AssemblyName System.Security
    $scope=[Security.Cryptography.DataProtectionScope]::CurrentUser
    if (!(Test-Path -LiteralPath $cred) -and !(Test-Path -LiteralPath $store)) {
        $random=New-Object byte[] 32
        $rng=[Security.Cryptography.RandomNumberGenerator]::Create()
        try { $rng.GetBytes($random) } finally { $rng.Dispose() }
        [IO.File]::WriteAllBytes($cred,[Security.Cryptography.ProtectedData]::Protect($random,$null,$scope))
        $env:WT_PASS=[Convert]::ToBase64String($random)
        Invoke-TvTool "$env:JAVA_HOME\bin\keytool.exe" @('-genkeypair','-keystore',$store,'-storetype','PKCS12','-storepass:env','WT_PASS','-alias',$keyAlias,'-dname',"CN=$appName",'-keyalg','RSA','-keysize','3072','-validity','10000')
    }
    if (!(Test-Path -LiteralPath $store) -or !(Test-Path -LiteralPath $cred)) { throw 'Restore the missing signing file before building updates.' }
    $env:WT_PASS=[Convert]::ToBase64String([Security.Cryptography.ProtectedData]::Unprotect([IO.File]::ReadAllBytes($cred),$null,$scope))
    $dist=Join-Path $project 'dist'
    New-Item -ItemType Directory -Force -Path $dist | Out-Null
    $name=if ($Mobile) { 'WinTapo-Mobile-v0.6.0-arm64.apk' } else { 'WinTapo-TV-v0.6.0-arm.apk' }
    $apk=Join-Path $dist $name
    Invoke-TvTool $java @('-jar',"$bt\lib\apksigner.jar",'sign','--ks',$store,'--ks-key-alias',$keyAlias,'--ks-pass','env:WT_PASS','--v4-signing-enabled','false','--out',$apk,"$out\aligned.apk")
    Invoke-TvTool $java @('-jar',"$bt\lib\apksigner.jar",'verify','--verbose','--print-certs',$apk)
    Invoke-TvTool "$bt\zipalign.exe" @('-c','-P','16','4',$apk)
    $sha=(Get-FileHash -LiteralPath $apk -Algorithm SHA256).Hash.ToLowerInvariant()
    Set-Content -LiteralPath (Join-Path $dist 'SHA256SUMS.txt') -Value "$sha  $name" -Encoding Ascii
    Get-Item -LiteralPath $apk | Select-Object FullName,Length
} finally {
    $env:WT_PASS=$null
    Pop-Location
}
