# Builds setup exes 0.1.0 and 0.2.0 around stand-in programs, the way a release does.
# Needs a release build of winthemr-dummy.
param([Parameter(Mandatory)][ValidateSet('x64', 'arm64')][string]$Arch, [string]$Out = 'setups')
$ErrorActionPreference = 'Stop'
$root = (Resolve-Path "$PSScriptRoot/../../..").Path
New-Item -ItemType Directory -Force $Out | Out-Null
foreach ($version in '0.1.0', '0.2.0') {
  $payload = Join-Path ([IO.Path]::GetTempPath()) "payload-$version"
  New-Item -ItemType Directory -Force "$payload/extra" | Out-Null
  foreach ($name in 'WinThemr', 'winthemr-engine', 'winthemr-hook') { Copy-Item "$root/apps/setup/src-tauri/target/release/winthemr-dummy.exe" "$payload/$name.exe" }
  # A real DLL, so that a test can load it and keep it in use.
  Copy-Item "$env:SystemRoot/System32/version.dll" "$payload/winthemr_shell.dll"
  Set-Content "$payload/extra/only-in-$version.txt" $version
  & "$root/scripts/ci/package.ps1" -Payload $payload -Arch $Arch -Version $version -Out "$Out/setup-$version.exe" -SkipBuild:($version -ne '0.1.0')
}
