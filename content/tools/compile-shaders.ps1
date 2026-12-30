# Compiles every built-in shader the way the engine does: the documented header
# in front, then ps_5_0. Fails on errors and on warnings, so problems show early.
$ErrorActionPreference = 'Stop'
$repo = Resolve-Path "$PSScriptRoot/../.."
$fxc = Get-ChildItem "${env:ProgramFiles(x86)}/Windows Kits/10/bin/10.*/x64/fxc.exe" | Sort-Object FullName | Select-Object -Last 1
if (-not $fxc) { throw 'fxc.exe was not found' }

# The header has one source of truth: shader.rs.
$rust = Get-Content -Raw "$repo/crates/theme/src/shader.rs"
if ($rust -notmatch '(?s)HEADER: &str = "\\\r?\n(.*?)";') { throw 'The header was not found in shader.rs' }
$header = $Matches[1]
# Ways for windows to open have a header, tools and an ending of their own.
$rust = Get-Content -Raw "$repo/crates/theme/src/moves.rs"
$part = { param($name) if ($rust -notmatch "(?s)$name`: &str = `"(?:\\\r?\n)?(.*?)`";") { throw "$name was not found in moves.rs" }; $Matches[1] }
$moves = (& $part 'HEADER') + (& $part 'TOOLS'); $ending = & $part 'FOOTER'

$out = Join-Path ([IO.Path]::GetTempPath()) 'winthemr-shaders'
New-Item -ItemType Directory -Force $out | Out-Null
$results = Get-ChildItem "$repo/content/shaders/*.hlsl", "$repo/content/moves/*.hlsl" | ForEach-Object -ThrottleLimit 4 -Parallel {
  $file = Join-Path $using:out $_.Name
  $front, $end = if ($_.Directory.Name -eq 'moves') { $using:moves, $using:ending } else { $using:header, '' }
  Set-Content $file ($front + "#line 1 `"$($_.Name)`"`n" + (Get-Content -Raw $_.FullName) + $end)
  $text = & $using:fxc /nologo /WX /O3 /T ps_5_0 /E main /Fc "$file.asm" $file 2>&1 | Out-String
  $count = if (Test-Path "$file.asm") { [regex]::Match((Get-Content -Raw "$file.asm"), 'Approximately (\d+) instruction').Groups[1].Value }
  [pscustomobject]@{ Name = $_.BaseName; Ok = $LASTEXITCODE -eq 0; Instructions = $count; Output = $text }
}
$results | Sort-Object Name | Format-Table Name, Ok, Instructions
$bad = $results | Where-Object { -not $_.Ok }
$bad | ForEach-Object { Write-Host "::error::$($_.Name): $($_.Output)" }
if (-not $results) { throw 'No shaders were found' }
if ($bad) { exit 1 }
