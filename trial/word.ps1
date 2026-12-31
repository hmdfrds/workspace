# Every place of the program with the real Japanese input method (#1036): the word while it is not finished, the one that was chosen, and what becomes of it when something else is done.
param([Parameter(Mandatory)][string]$Program, [string]$Out = "$PWD/seen")
$ErrorActionPreference = 'Stop'
if (-not $env:GITHUB_ACTIONS) { throw 'Only on a machine of GitHub: it presses keys.' }
. "$PSScriptRoot/../app/window.ps1"
$Out = (New-Item -ItemType Directory -Force $Out).FullName
[Console]::OutputEncoding = [Text.Encoding]::UTF8
. "$PSScriptRoot/keys.ps1"

$folder = Join-Path ([IO.Path]::GetTempPath()) "word-$PID"
$null = New-Item -ItemType Directory "$folder/Today", "$folder/Tasks", "$folder/Wiki"
$day = "$folder/Today/$(Get-Day).md"; $task = "$folder/Tasks/20260601-120000.md"; $wiki = "$folder/Wiki/Packing.md"
[IO.File]::WriteAllText($day, "Packing list`nsecond`n")
[IO.File]::WriteAllText($task, "# Order two trays`n")
[IO.File]::WriteAllText($wiki, "# Packing`n")
# A project for the map, beside the folder of the program.
$code = "$folder-code"
$null = New-Item -ItemType Directory "$code/shop/src"
[IO.File]::WriteAllText("$code/shop/src/orders.js", "export const VAT = 0.2`n")
git -C "$code/shop" init -q -b main
git -C "$code/shop" add -A
git -C "$code/shop" -c user.name=Ana -c user.email=ana@example.org commit -qm 'The tax'
if ($LASTEXITCODE -ne 0) { throw 'No project was made' }
@{ window = Get-Place; projects = @($code) } | ConvertTo-Json | Set-Content "$folder/settings.json"
$env:WORKSPACE_FOLDER = $folder
$ws = Join-Path (Split-Path $Program) 'ws.exe'
$script:wrong = 0
function Get-File([string]$File) { Start-Sleep 2; [IO.File]::ReadAllText($File).Replace("`r", '').TrimEnd("`n").Replace("`n", '/') }
function Compare-Page([string]$What, [string]$File, [string]$Want) {
    $got = Get-File $File
    if ($got -ne $Want) { $script:wrong++; "WRONG $What`n   wanted $Want`n   got    $got"; Save-Screen "wrong-$script:wrong" } else { "ok    $What`: $got" }
}
$process = Start-Process $Program -PassThru
try {
    $window = Wait-Window $process
    Start-Sleep 3
    Set-Front $window
    Send-Click 400 300                      # below the words: the caret goes to the end
    Send-Chord 0x11 0x23                    # Ctrl+End
    Send-Keys '!'
    # The keys that a person has for it.
    foreach ($key in 0x16, 0xF2, 0x19, 0xF3, 0xF4) {
        [Trial.Keys]::Press($key); Start-Sleep -Milliseconds 700
        Send-Keys 'ka!'
        if ((Get-File $day) -like '*か*') { "on with 0x$('{0:x}' -f $key)"; break }
        foreach ($n in 1..3) { [Trial.Keys]::Press(8) }; Send-Keys '!'
    }
    Compare-Page 'ka' $day 'Packing list/second//か'
    Send-Keys 'nihon'; Start-Sleep 1; Save-Screen 'day-letters'
    Compare-Page 'the word is not finished, and not in the file' $day 'Packing list/second//か'
    Send-Keys '_'; Start-Sleep 1; Send-Keys '_'; Start-Sleep 1; Save-Screen 'day-choosing'
    [Trial.Keys]::Press(0x1B); [Trial.Keys]::Press(0x1B); [Trial.Keys]::Press(0x1B); Start-Sleep 1; Save-Screen 'day-escape'
    Compare-Page 'Escape until it is gone' $day 'Packing list/second//か'
    Send-Keys 'nihon_!'
    Compare-Page 'chosen' $day 'Packing list/second//か日本'
    Send-Chord 0x11 0x5A
    Compare-Page 'Ctrl+Z takes back one word' $day 'Packing list/second//か'
    Send-Chord 0x11 0x59
    Send-Keys 'nihon_sushi_!'
    Compare-Page 'the next word begins while the last one is chosen' $day 'Packing list/second//か日本日本寿司'

    # Something else is done while the word is not finished.
    Send-Keys 'sora'; Send-Click 275 176; Save-Screen 'day-clicked'
    Send-Keys 'ka!'
    Compare-Page 'a click at the beginning of the page, and on' $day 'かPacking list/second//か日本日本寿司そら'
    Send-Chord 0x11 0x23
    Send-Keys 'umi'; Send-Click 103 155     # Tasks
    Compare-Page 'another place' $day 'かPacking list/second//か日本日本寿司そらうみ'
    Send-Click 100 124; Send-Click 400 400; Send-Chord 0x11 0x23
    Send-Keys 'yama'; Start-Sleep 1; $null = & $ws show 'Tasks/20260601-120000.md'
    Compare-Page 'a word is on its way, and Lead waits' $day 'かPacking list/second//か日本日本寿司そらうみ'
    $box = Start-Process notepad -PassThru; Start-Sleep 4
    Compare-Page 'another window is in front' $day 'かPacking list/second//か日本日本寿司そらうみやま'
    Stop-Process $box; Start-Sleep 1; Set-Front $window
    # At once somewhere else on the page.
    Send-Click 275 176; Send-Keys 'ka!'; Save-Screen 'day-back'
    Compare-Page 'back, a click elsewhere, and on' $day 'かかPacking list/second//か日本日本寿司そらうみやま'
    Save-Screen 'day-end'

    # The other pages.
    Send-Click 103 155; Start-Sleep 1; Save-Screen 'tasks'; Send-Click 400 176; Start-Sleep 1; Save-Screen 'task'
    Send-Click 400 500; Send-Chord 0x11 0x23; Send-Keys 'ka!'; Send-Keys 'nihon_!'; Save-Screen 'task-written'
    Compare-Page 'the task' $task '# Order two trays/か日本' 
    Send-Click 100 279; Start-Sleep 1; Save-Screen 'wiki'; Send-Click 500 500; Send-Chord 0x11 0x23; Send-Keys 'ka!'; Send-Keys 'nihon_!'; Save-Screen 'wiki-written'
    Compare-Page 'the wiki' $wiki '# Packing/か日本' 
    Send-Chord 0x11, 0x10 0x4E; Send-Keys 'ka!'; Send-Keys 'nihon_'; Start-Sleep 1; Save-Screen 'note'; Send-Keys '!'; Start-Sleep 1; Save-Screen 'note-chosen'; Send-Keys '!'
    "the day with the note: $(Get-File $day)"

    # A note of the map: "n" takes the tool, a click says where.
    Send-Click 100 248; Start-Sleep 6; Save-Screen 'map'; Send-Keys 'n'; Send-Click 426 400; Start-Sleep 1; Send-Keys 'ka!'; Send-Keys 'nihon_'; Start-Sleep 1; Save-Screen 'map-choosing'; Send-Keys '!'; Send-Keys '!'; Start-Sleep 1; Save-Screen 'map-chosen'
    $notes = "$folder/Map/Notes.md"
    if (-not (Test-Path $notes)) { $script:wrong++; 'WRONG the map: no note was written' } else {
        $got = Get-File $notes
        if ($got -match ': か日本$') { "ok    the map: $got" } else { $script:wrong++; "WRONG the map: $got" }
    }
    Send-Click 100 124

    # opencode: the chat, and its own screen.
    Send-Click 764 407; Start-Sleep 25; Save-Screen 'chat'
    [Trial.Keys]::Press(0x75); Start-Sleep 1; Send-Keys 'ka!'; Send-Keys 'nihon'; Start-Sleep 1; Save-Screen 'chat-letters'; Send-Keys '_'; Start-Sleep 1; Send-Keys '_'; Start-Sleep 1; Save-Screen 'chat-choosing'; Send-Keys '!'; Start-Sleep 1; Save-Screen 'chat-chosen'
    Send-Click 107 186; Start-Sleep 12; Save-Screen 'agents'
    Send-Click 600 400; Send-Keys 'ka!'; Send-Keys 'nihon'; Start-Sleep 1; Save-Screen 'agents-letters'; Send-Keys '_'; Start-Sleep 1; Send-Keys '_'; Start-Sleep 1; Save-Screen 'agents-choosing'; Send-Keys '!'; Start-Sleep 1; Save-Screen 'agents-chosen'

    # The cross.
    Send-Click 100 124; Send-Click 400 400; Send-Chord 0x11 0x23; $was = Get-File $day
    Send-Keys 'sora'; Send-Click 909 45; Start-Sleep 3
    "ended: $($process.HasExited)"
    Compare-Page 'the cross' $day "$($was)そら"
    "wrong: $script:wrong"
} finally { if (-not $process.HasExited) { Stop-Program $process }; Get-Process opencode -ErrorAction SilentlyContinue | Stop-Process; Remove-Trial $folder; Remove-Trial $code }
