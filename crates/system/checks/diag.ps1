# TEMPORARY: which ways change the icon of folders and .url files.
param([string]$Out)
$ErrorActionPreference = 'Continue'
. "$PSScriptRoot\windows.ps1"
. "$PSScriptRoot\..\..\..\scripts\ci\desktop.ps1"
function Check { }
$desk = [Environment]::GetFolderPath('Desktop')
$t = Join-Path $env:RUNNER_TEMP 'diag'; [void](New-Pack $t)
$ico = (Get-ChildItem "$env:RUNNER_TEMP\winthemr-data\applied\*.ico" | Select-Object -First 1).FullName
$bmp = New-Object Drawing.Bitmap "$t\assets\music.png"; $i = [Drawing.Icon]::FromHandle((New-Object Drawing.Bitmap $bmp, 48, 48).GetHicon())
$ico = "$t\m.ico"; $s = [IO.File]::Create($ico); $i.Save($s); $s.Close()
Write-Host "DIAG ico $ico"
[IO.File]::WriteAllText("$desk\u1.url", "[InternetShortcut]`r`nURL=https://example.org/`r`nIconFile=$ico`r`nIconIndex=0`r`n")
[IO.File]::WriteAllText("$desk\u2.url", "[InternetShortcut]`r`nIconFile=$ico`r`nIconIndex=0`r`nURL=https://example.org/`r`n")
[IO.File]::WriteAllText("$desk\u3.url", "[InternetShortcut]`r`nURL=spotify:album`r`nIconFile=$ico`r`nIconIndex=0`r`n")
[IO.File]::WriteAllText("$desk\u4.url", "[InternetShortcut]`r`nURL=steam://rungameid/400`r`nIconFile=$ico`r`nIconIndex=0`r`n")
[IO.File]::WriteAllText("$desk\u5.url", "[InternetShortcut]`r`nURL=https://example.org/`r`n")
New-Item -ItemType Directory -Force "$desk\Ini" | Out-Null
[IO.File]::WriteAllText("$desk\Ini\desktop.ini", "[.ShellClassInfo]`r`nIconResource=$ico,0`r`n"); (Get-Item "$desk\Ini\desktop.ini" -Force).Attributes = 'Hidden,System'; (Get-Item "$desk\Ini").Attributes = 'ReadOnly,Directory'
Clear-Desktop; Update-Shell; Start-Sleep 4; Save-Screenshot "$Out\d0-start.png"
# Changing a file that is already shown.
[IO.File]::WriteAllText("$desk\u5.url", "[InternetShortcut]`r`nURL=https://example.org/`r`nIconFile=$ico`r`nIconIndex=0`r`n"); Update-Shell; Start-Sleep 4; Save-Screenshot "$Out\d1-changed.png"
$ways = [ordered]@{
  folderclass = @('HKCU:\Software\Classes\Folder\DefaultIcon', '(default)'); shellicons3 = @('HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\Shell Icons', '3')
  directory = @('HKCU:\Software\Classes\Directory\DefaultIcon', '(default)')
}
foreach ($name in $ways.Keys) {
  $key, $value = $ways[$name]
  New-Item -Force $key | Out-Null; Set-ItemProperty $key $value "$ico,0"
  Update-Shell; Start-Sleep 4; Save-Screenshot "$Out\d2-$name.png"
  Stop-Process -Name explorer -Force; Start-Sleep 8; Save-Screenshot "$Out\d3-$name-restarted.png"
  Remove-Item $key -Recurse -Force; Update-Shell
}
