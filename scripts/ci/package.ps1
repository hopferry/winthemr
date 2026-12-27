<#
.SYNOPSIS
  Puts a folder of built programs into one WinThemr setup exe.
.EXAMPLE
  scripts/ci/package.ps1 -Payload payload -Arch x64 -Version 0.1.0 -Out WinThemr-Setup.exe
.NOTES
  The payload needs WinThemr.exe, winthemr-engine.exe, winthemr-hook.exe and winthemr_shell.dll;
  anything else in the folder is installed too. The icon of .winthemr files and the licence are added here.
  Run it on a PC of the same architecture. The empty setup exe is built first unless -SkipBuild is given.
#>
param(
  [Parameter(Mandatory)][string]$Payload,
  [Parameter(Mandatory)][ValidateSet('x64', 'arm64')][string]$Arch,
  [string]$Version,
  [string]$Out = 'WinThemr-Setup.exe',
  [switch]$SkipBuild
)
$ErrorActionPreference = 'Stop'
$root = (Resolve-Path "$PSScriptRoot/../..").Path
$setup = "$root/apps/setup"
if (-not $Version) { $Version = [regex]::Match((Get-Content "$root/Cargo.toml" -Raw), '(?m)^version = "([^"]+)"').Groups[1].Value }
if ($Version -notmatch '^\d+\.\d+\.\d+([-+].+)?$') { throw "'$Version' is not a version" }
foreach ($name in 'WinThemr.exe', 'winthemr-engine.exe', 'winthemr-hook.exe', 'winthemr_shell.dll') {
  if (-not (Test-Path "$Payload/$name" -PathType Leaf)) { throw "The payload has no $name" }
}

function Invoke-Checked { param([string]$Exe, [string[]]$Arguments) & $Exe @Arguments; if ($LASTEXITCODE) { throw "$Exe failed with code $LASTEXITCODE" } }

if (-not $SkipBuild) {
  Invoke-Checked npm @('--prefix', $setup, 'ci', '--no-fund', '--no-audit')
  Invoke-Checked npm @('--prefix', $setup, 'run', 'build')
  # Gives the exe itself the right version under Properties > Details.
  $env:TAURI_CONFIG = @{ version = $Version } | ConvertTo-Json -Compress
  try { Invoke-Checked cargo @('build', '--release', '--locked', '--manifest-path', "$setup/src-tauri/Cargo.toml", '-p', 'winthemr-setup', '-p', 'winthemr-setup-core') }
  finally { Remove-Item Env:TAURI_CONFIG }
}

$stage = Join-Path ([IO.Path]::GetTempPath()) "winthemr-stage-$PID"
try {
  Copy-Item $Payload $stage -Recurse
  Copy-Item "$root/assets/brand/theme-file.ico" $stage
  Copy-Item "$root/LICENSE" "$stage/LICENSE.txt"
  $bin = "$setup/src-tauri/target/release"
  Invoke-Checked "$bin/winthemr-pack.exe" @("$bin/winthemr-setup.exe", $stage, $Version, $Arch, $Out)
} finally { Remove-Item $stage -Recurse -Force -ErrorAction SilentlyContinue }
Get-Item $Out | Select-Object Name, @{ n = 'MB'; e = { [math]::Round($_.Length / 1MB, 1) } } | Format-Table | Out-String | Write-Host
