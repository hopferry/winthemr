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

$out = Join-Path ([IO.Path]::GetTempPath()) 'winthemr-shaders'
New-Item -ItemType Directory -Force $out | Out-Null
$results = Get-ChildItem "$repo/content/shaders/*.hlsl" | ForEach-Object -ThrottleLimit 4 -Parallel {
  $file = Join-Path $using:out $_.Name
  Set-Content $file ($using:header + "#line 1 `"$($_.Name)`"`n" + (Get-Content -Raw $_.FullName))
  $text = & $using:fxc /nologo /WX /O3 /T ps_5_0 /E main /Fc "$file.asm" $file 2>&1 | Out-String
  $count = if (Test-Path "$file.asm") { [regex]::Match((Get-Content -Raw "$file.asm"), 'Approximately (\d+) instruction').Groups[1].Value }
  [pscustomobject]@{ Name = $_.BaseName; Ok = $LASTEXITCODE -eq 0; Instructions = $count; Output = $text }
}
$results | Sort-Object Name | Format-Table Name, Ok, Instructions
$bad = $results | Where-Object { -not $_.Ok }
$bad | ForEach-Object { Write-Host "::error::$($_.Name): $($_.Output)" }
if (-not $results) { throw 'No shaders were found' }
if ($bad) { exit 1 }
