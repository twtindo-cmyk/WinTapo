[CmdletBinding()]
param([switch]$Offline,[switch]$Prepare,[int]$Jobs=2,[switch]$Arm64Only)
$ErrorActionPreference = 'Stop'
$ndk = (Resolve-Path -LiteralPath $env:ANDROID_NDK_HOME).Path
$bin = Join-Path $ndk 'toolchains\llvm\prebuilt\windows-x86_64\bin'
$old=@{}
foreach ($key in 'PATH','CARGO_BUILD_JOBS','CC','CXX','AR','CFLAGS','CARGO_ENCODED_RUSTFLAGS',
         'CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER','CARGO_TARGET_ARMV7_LINUX_ANDROIDEABI_LINKER') {
    $old[$key]=[Environment]::GetEnvironmentVariable($key,'Process')
}
$env:PATH = "$bin;$env:PATH"
$env:CARGO_BUILD_JOBS = "$Jobs"
$env:AR = Join-Path $bin 'llvm-ar.exe'
$env:CC = Join-Path $bin 'clang.exe'
$env:CXX = Join-Path $bin 'clang++.exe'
Push-Location -LiteralPath $PSScriptRoot
try {
    $opts = @('--release')
    if (!$Prepare) { $opts += '--locked' }
    if ($Offline) { $opts += '--offline' }
    $architectures=if ($Arm64Only) { @('aarch64') } else { @('aarch64','armv7') }
    foreach ($arch in $architectures) {
        $target = if ($arch -eq 'aarch64') { 'aarch64-linux-android' } else { 'armv7-linux-androideabi' }
        $clang = if ($arch -eq 'aarch64') { 'aarch64-linux-android24' } else { 'armv7a-linux-androideabi24' }
        $key = 'CARGO_TARGET_' + $target.Replace('-','_').ToUpperInvariant() + '_LINKER'
        [Environment]::SetEnvironmentVariable($key, $env:CC, 'Process')
        $env:CFLAGS = "--target=$clang"
        $env:CARGO_ENCODED_RUSTFLAGS = (@("-Clink-arg=--target=$clang",'-Clink-arg=-Wl,-z,max-page-size=16384',
            "--remap-path-prefix=$env:USERPROFILE=/profile", "--remap-path-prefix=$(Split-Path -Parent $PSScriptRoot)=/wintapo",
            "--remap-path-prefix=$env:CARGO_HOME=/cargo") -join [char]31)
        & cargo build @opts --target $target
        if ($LASTEXITCODE -ne 0) { throw "Rust build failed for $target" }
    }
} finally {
    Pop-Location
    foreach ($key in $old.Keys) { [Environment]::SetEnvironmentVariable($key,$old[$key],'Process') }
}
