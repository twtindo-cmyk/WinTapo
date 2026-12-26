$ErrorActionPreference='Stop'
$meta = & cargo metadata --locked --offline --format-version 1 --filter-platform aarch64-linux-android | ConvertFrom-Json
if ($LASTEXITCODE -ne 0) { throw 'Run the native build first.' }
$packages = @($meta.packages | Where-Object source | Sort-Object name,version)
$generic = Join-Path (Split-Path ($packages | Where-Object name -eq 'serde' | Select-Object -First 1).manifest_path) 'LICENSE-APACHE'
$texts = [Collections.Generic.List[string]]::new()
$index = [Text.StringBuilder]::new()
[void]$index.AppendLine('WinTapo TV and Mobile - Rust dependencies. Numbers refer to the licence texts below.')
foreach ($pkg in $packages) {
    $files = @(Get-ChildItem -LiteralPath (Split-Path $pkg.manifest_path) -File | Where-Object Name -Match '^(LICENSE|LICENCE|COPYING|NOTICE)' | Sort-Object Name)
    if (!$files.Count -and $pkg.license -match 'Apache-2.0') { $files = @(Get-Item -LiteralPath $generic) }
    if (!$files.Count) { throw "No notice for $($pkg.name)" }
    $ids = foreach ($file in $files) {
        $str=[IO.File]::ReadAllText($file.FullName).Replace([string][char]13,'').Trim()
        if (!$texts.Contains($str)) { $texts.Add($str) }
        $texts.IndexOf($str)+1
    }
    [void]$index.AppendLine("$($pkg.name) $($pkg.version)  $($pkg.license)  [$($ids -join ', ')]")
}
for ($i=0; $i -lt $texts.Count; $i++) {
    [void]$index.AppendLine("=== [$($i+1)] ===")
    [void]$index.AppendLine($texts[$i])
}
[IO.File]::WriteAllText((Join-Path $PSScriptRoot 'THIRD-PARTY.txt'), $index.ToString(), [Text.UTF8Encoding]::new($false))
