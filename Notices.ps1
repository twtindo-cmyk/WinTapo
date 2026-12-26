# Generate a local index of the packages in the release dependency graph.
# Use the same Cargo home and target as the release build.
[CmdletBinding()]
param([string] $Target = 'x86_64-pc-windows-gnullvm')
$ErrorActionPreference = 'Stop'
Push-Location -LiteralPath $PSScriptRoot
try {
    $md = & cargo metadata --offline --locked --format-version 1 --filter-platform $Target | ConvertFrom-Json
    if ($LASTEXITCODE -ne 0) { throw 'Cargo metadata unavailable.' }
    $ids = & cargo tree --offline --locked --target $Target -e normal --prefix none --format '{p}' |
        ForEach-Object { ($_ -split ' ')[0..1] -join ' ' } | Sort-Object -Unique
    if ($LASTEXITCODE -ne 0) { throw 'Could not resolve runtime dependencies.' }
    $libs = @($md.packages | Where-Object { $_.source -and $ids -contains "$($_.name) v$($_.version)" } | Sort-Object name,version)
    $builder = [Text.StringBuilder]::new()
    $texts = [Collections.Generic.List[string]]::new()
    $index = [Collections.Generic.Dictionary[string,int]]::new([StringComparer]::Ordinal)
    function Add-NoticeFile([string] $FileName) {
        $text = [IO.File]::ReadAllText($FileName).Replace([string][char]13,'').Trim()
        if (!$index.ContainsKey($text)) { $texts.Add($text); $index.Add($text,$texts.Count) }
        return $index[$text]
    }
    $boost = $libs | Where-Object name -EQ 'error-code' | Select-Object -First 1
    $boostFile = Join-Path (Split-Path -Parent $boost.manifest_path) 'LICENSE'
    $apache = $libs | Where-Object name -EQ 'serde' | Select-Object -First 1
    $apacheFile = Join-Path (Split-Path -Parent $apache.manifest_path) 'LICENSE-APACHE'
    [void]$builder.AppendLine("WinTapo - Rust runtime dependency notices ($Target)")
    [void]$builder.AppendLine("Packages in the Windows build graph: $($libs.Count). Identical texts are listed once.")
    [void]$builder.AppendLine("Numbers in square brackets point to the texts after this index.")
    [void]$builder.AppendLine("Separate notices cover Tapo Desktop, Topo, Cisco OpenH264 and the LLVM runtime.")
    foreach ($lib in $libs) {
        $dir = Split-Path -Parent $lib.manifest_path
        $files = @(Get-ChildItem -LiteralPath $dir -File | Where-Object Name -Match '^((UN)?LICEN[SC]E|COPYING|NOTICE|COPYRIGHT)' | Sort-Object Name)
        $refs = @()
        foreach ($file in $files) { $refs += Add-NoticeFile $file.FullName }
        if (!$files.Count) {
            if ($lib.name -eq 'clipboard-win') { $refs += Add-NoticeFile $boostFile }
            elseif ($lib.name -in 'openh264','openh264-sys2') { $refs += Add-NoticeFile (Join-Path $PSScriptRoot 'licenses\OpenH264-Rust-BSD.txt') }
            elseif ($lib.license -match 'Apache-2.0') { $refs += Add-NoticeFile $apacheFile }
            else { throw "Check notice for $($lib.name)" }
        }
        if ($lib.name -eq 'epaint_default_fonts') {
            foreach ($f in Get-ChildItem -LiteralPath (Join-Path $dir 'fonts') -File -Filter '*.txt' | Sort-Object Name) { $refs += Add-NoticeFile $f.FullName }
        }
        $authors = @($lib.authors | ForEach-Object { ($_ -replace '<[^>]*>','').Trim() } | Where-Object { $_ }) -join ', '
        [void]$builder.AppendLine()
        [void]$builder.AppendLine("$($lib.name) $($lib.version)  |  $($lib.license)  |  [$($refs -join ', ')]")
        if ($authors) { [void]$builder.AppendLine($authors) }
        [void]$builder.AppendLine("https://crates.io/crates/$($lib.name)/$($lib.version)")
    }
    for ($i=0; $i -lt $texts.Count; $i++) {
        [void]$builder.AppendLine()
        [void]$builder.AppendLine("========== [$($i+1)] ==========")
        [void]$builder.AppendLine($texts[$i])
    }
    $file = Join-Path $PSScriptRoot 'licenses\Rust-dependencies.txt'
    [IO.File]::WriteAllText($file,$builder.ToString(),[Text.UTF8Encoding]::new($false))
    Get-Item -LiteralPath $file | Select-Object Name,Length
}
finally { Pop-Location }
