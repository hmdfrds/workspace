# Korean and Chinese on the page of the day (#1036), with the input method of Windows. `Keys`: what is typed for the word, `Want`: the word, `On`: the key that switches it on, 0 when it is on.
param([Parameter(Mandatory)][string]$Program, [Parameter(Mandatory)][string]$Keys, [Parameter(Mandatory)][string]$Want, [int]$On = 0, [string]$Out = "$PWD/seen")
$ErrorActionPreference = 'Stop'
if (-not $env:GITHUB_ACTIONS) { throw 'Only on a machine of GitHub: it presses keys.' }
. "$PSScriptRoot/../app/window.ps1"
$Out = (New-Item -ItemType Directory -Force $Out).FullName
[Console]::OutputEncoding = [Text.Encoding]::UTF8
. "$PSScriptRoot/keys.ps1"
$folder = Join-Path ([IO.Path]::GetTempPath()) "other-$PID"
$null = New-Item -ItemType Directory "$folder/Today"
$day = "$folder/Today/$(Get-Day).md"
[IO.File]::WriteAllText($day, "Packing list`n")
@{ window = Get-Place } | ConvertTo-Json | Set-Content "$folder/settings.json"
$env:WORKSPACE_FOLDER = $folder
function Get-File { Start-Sleep 2; [IO.File]::ReadAllText($day).Replace("`r", '').TrimEnd("`n").Replace("`n", '/') }
$process = Start-Process $Program -PassThru
try {
    $window = Wait-Window $process; Start-Sleep 3; Set-Front $window
    Send-Click 400 400; Send-Chord 0x11 0x23
    Get-State $window
    if ($On) { [Trial.Keys]::Press($On); Start-Sleep 1; Get-State $window }
    Send-Keys $Keys.TrimEnd('_', '!'); Start-Sleep 1; Save-Screen 'letters'; "on its way: $(Get-File)"
    Send-Keys $Keys.Substring($Keys.TrimEnd('_', '!').Length); "chosen (wanted: $Want): $(Get-File)"; Save-Screen 'chosen'
    Send-Keys $Keys.TrimEnd('_', '!'); Send-Click 275 176; "a click at the beginning: $(Get-File)"
    Send-Keys $Keys; "and on: $(Get-File)"; Save-Screen 'end'
    Send-Chord 0x11 0x5A; "Ctrl+Z: $(Get-File)"
} finally { Stop-Program $process; Remove-Trial $folder }
