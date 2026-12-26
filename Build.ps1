# Run from this project with PowerShell on Windows x64.
# The adjacent portable toolchain is optional. No machine settings are changed.
[CmdletBinding()]
param(
    [switch] $Test,
    [switch] $OnlineCheck,
    [switch] $Offline,
    [switch] $Setup,
    [string] $Toolchain = (Join-Path (Split-Path -Parent $PSScriptRoot) '.sorot-build')
)
$ErrorActionPreference = 'Stop'
$names = @('PATH','CARGO_HOME','CARGO_TARGET_DIR','CARGO_BUILD_JOBS','CC','CXX','AR','CXXFLAGS','WINTAPO_MINGW','SOROT_MINGW','CARGO_ENCODED_RUSTFLAGS')
$old = @{}
foreach ($name in $names) { $old[$name] = [Environment]::GetEnvironmentVariable($name, 'Process') }
Push-Location -LiteralPath $PSScriptRoot
try {
    if (Test-Path -LiteralPath (Join-Path $Toolchain 'rust\bin\cargo.exe')) {
        $Toolchain = (Resolve-Path -LiteralPath $Toolchain).Path
        $env:PATH = "$Toolchain\rust\bin;$Toolchain\llvm\bin;$Toolchain\nasm;$env:PATH"
        $env:CARGO_HOME = Join-Path $Toolchain 'cargo'
        $env:CARGO_TARGET_DIR = Join-Path $Toolchain 'target'
        $env:CC = 'clang'
        $env:CXX = 'clang++'
        $env:AR = 'llvm-ar'
        $env:CXXFLAGS = '-O2'
        $env:WINTAPO_MINGW = Join-Path $Toolchain 'llvm'
        $env:SOROT_MINGW = Join-Path $Toolchain 'llvm'
    }
    $env:CARGO_BUILD_JOBS = '2'
    # Rust panic messages can retain absolute source paths even after stripping.
    # Use Cargo's argument separator so directories with spaces remain intact.
    $opts = @()
    if ($env:CARGO_ENCODED_RUSTFLAGS) { $opts += $env:CARGO_ENCODED_RUSTFLAGS }
    elseif ($env:RUSTFLAGS) { $opts += $env:RUSTFLAGS.Trim() -split '\s+' }
    foreach ($dir in @($env:USERPROFILE,$Toolchain,$env:CARGO_HOME,$PSScriptRoot)) {
        if ($dir -and [IO.Path]::IsPathRooted($dir)) { $opts += "--remap-path-prefix=$dir=/build" }
    }
    $env:CARGO_ENCODED_RUSTFLAGS = $opts -join [char]31
    $flags = @('--locked', '--release')
    if ($Offline) { $flags += '--offline' }
    if ($Test) {
        & cargo fmt --all -- --check
        if ($LASTEXITCODE -ne 0) { throw 'Formatting check failed.' }
        & cargo test @flags --workspace
        if ($LASTEXITCODE -ne 0) { throw 'Tests failed.' }
    }
    if ($OnlineCheck) {
        # HEAD only at the two public login origins. No credentials.
        & cargo test @flags --workspace public_login_transport -- --ignored --nocapture
        if ($LASTEXITCODE -ne 0) { throw 'HTTPS check failed.' }
    }
    & cargo build @flags --bin WinTapo
    if ($LASTEXITCODE -ne 0) { throw 'Release build failed.' }
    $target = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { Join-Path $PSScriptRoot 'target' }
    Get-Item -LiteralPath (Join-Path $target 'release\WinTapo.exe') | Select-Object FullName,Length,LastWriteTime
    if ($Setup) {
        Add-Type -AssemblyName System.IO.Compression.FileSystem
        $version = (Get-Content -LiteralPath 'Cargo.toml' -Raw) -split '\[package\]' | Select-Object -Last 1
        if ($version -notmatch '(?m)^version = "([0-9.]+)"') { throw 'Missing application version.' }
        $base = "WinTapo-v$($Matches[1])-Windows-x64"
        $dist = Join-Path $PSScriptRoot 'dist'
        $stage = Join-Path $dist 'WinTapo-Windows-x64-Portable'
        New-Item -ItemType Directory -Force -Path (Join-Path $stage 'licenses') | Out-Null
        $files = @('WinTapo.exe','UserGuide.html','LICENSE','licenses/LLVM.txt',
            'licenses/OpenH264-BSD.txt','licenses/OpenH264-Rust-BSD.txt',
            'licenses/Rust-dependencies.txt','licenses/Tapo-Desktop-MIT.txt','licenses/Topo-MIT.txt')
        foreach ($name in $files) {
            $src = if ($name -eq 'WinTapo.exe') { Join-Path $target 'release\WinTapo.exe' } else { Join-Path $PSScriptRoot $name }
            Copy-Item -LiteralPath $src -Destination (Join-Path $stage $name) -Force
        }
        $sums = foreach ($name in $files) {
            (Get-FileHash -LiteralPath (Join-Path $stage $name) -Algorithm SHA256).Hash.ToLowerInvariant() + "  $name"
        }
        Set-Content -LiteralPath (Join-Path $stage 'SHA256SUMS.txt') -Value $sums -Encoding Ascii
        & cargo build @flags --bin wintapo-setup --features setup
        if ($LASTEXITCODE -ne 0) { throw 'Setup installer build failed.' }
        $installer = Join-Path $dist "$base-Setup.exe"
        Copy-Item -LiteralPath (Join-Path $target 'release\wintapo-setup.exe') -Destination $installer -Force
        $portable = Join-Path $dist "$base-Portable.zip"
        $zipTmp = "$portable.$PID.tmp"
        $zip = [IO.Compression.ZipFile]::Open($zipTmp, 'Create')
        try {
            foreach ($name in ($files + 'SHA256SUMS.txt')) {
                [IO.Compression.ZipFileExtensions]::CreateEntryFromFile($zip, (Join-Path $stage $name), $name) | Out-Null
            }
        } finally { $zip.Dispose() }
        Move-Item -LiteralPath $zipTmp -Destination $portable -Force
        $checksums = foreach ($path in @($installer,$portable)) {
            (Get-FileHash -LiteralPath $path -Algorithm SHA256).Hash.ToLowerInvariant() + '  ' + [IO.Path]::GetFileName($path)
        }
        Set-Content -LiteralPath (Join-Path $dist 'SHA256SUMS.txt') -Value $checksums -Encoding Ascii
        Get-Item -LiteralPath $installer,$portable | Select-Object FullName,Length,LastWriteTime
    }
}
finally {
    Pop-Location
    foreach ($name in $names) { [Environment]::SetEnvironmentVariable($name, $old[$name], 'Process') }
}
