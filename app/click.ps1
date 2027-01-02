# A click opens the row that was pressed, also when a new row comes above it in that moment (#990; app/hands.blood). Somebody comes back to the window with a click on a task,
# and another program has just written a new one: the window looks at the files while the button is down. The tests of the window play its loop; here it is the real one.
# The letters that are typed afterwards tell which task was opened. Red when they stand in another one or in none. It opens a real window, so GitHub runs it.
param([string]$Program = "$PSScriptRoot/../target/Workspace/workspace.exe", [int]$Rounds = 5)
$ErrorActionPreference = 'Stop'
. "$PSScriptRoot/window.ps1"

$name = "click-$PID"
$folder = Join-Path ([IO.Path]::GetTempPath()) $name
$null = New-Item -ItemType Directory "$folder/Today", "$folder/Tasks"
function New-Task([string]$File, [string]$Title) { [IO.File]::WriteAllText("$folder/Tasks/$File.md", "# $Title`n") }
foreach ($n in 1..4) { New-Task "20260601-10000$n" "Task $n" }
@{ window = Get-Place } | ConvertTo-Json | Set-Content "$folder/settings.json"
$env:WORKSPACE_FOLDER = $folder

function Send-Click([IntPtr]$Window, [int]$At, [int]$Held) {
    Send-Message $Window 0x200 0 $At    # WM_MOUSEMOVE
    Send-Message $Window 7 0 0          # WM_SETFOCUS
    Send-Message $Window 0x201 1 $At    # WM_LBUTTONDOWN
    Start-Sleep -Milliseconds $Held
    Send-Message $Window 0x202 0 $At    # WM_LBUTTONUP
}

# Each task that is there, by its name, with its text. Read so that the program can put a new file in its place meanwhile.
function Read-Tasks {
    $all = [ordered]@{}
    foreach ($file in Get-ChildItem "$folder/Tasks/*.md") {
        $reader = [IO.StreamReader]::new([IO.FileStream]::new($file, 'Open', 'Read', 'ReadWrite, Delete'))
        try { $all[$file.Name] = $reader.ReadToEnd() } finally { $reader.Dispose() }
    }
    $all
}

# Types until the letters stand in a task, and gives back in which ones. The window can need a while to open it and the disk can take seconds to keep it, so a fixed wait
# cannot tell late from lost (#1207). Letters that come before the task is open go nowhere, so they are typed again: every 3 s, as long as one slow write takes in the trial of #1207.
function Send-Typed([IntPtr]$Window, [string]$Letters, [int]$Seconds) {
    $clock = [Diagnostics.Stopwatch]::StartNew()
    do {
        foreach ($letter in $Letters.ToCharArray()) { Send-Letter $Window $letter }
        $again = $clock.Elapsed.TotalSeconds + 3
        do {
            Start-Sleep -Milliseconds 100
            $tasks = Read-Tasks
            $found = $tasks.Keys | Where-Object { $tasks[$_].Contains($Letters) }
        } while (-not $found -and $clock.Elapsed.TotalSeconds -lt $again)
    } while (-not $found -and $clock.Elapsed.TotalSeconds -lt $Seconds)
    $found -join ', '
}

# What a red round says: how long it waited, where the letters stand, and what every file holds.
function Stop-Round([int]$Round, [string]$What, [Diagnostics.Stopwatch]$Clock, [string]$Found) {
    $held = ((Read-Tasks).GetEnumerator() | ForEach-Object { "$($_.Key): $($_.Value)" }) -join "`n"
    throw "Round ${Round}: $What. After $([int]$Clock.Elapsed.TotalSeconds) s what was typed stands in: '$Found'`n$held"
}

$process = Start-Process $Program -PassThru
try {
    $window = Wait-Window $process
    # "Tasks" in the menu, and the first two tasks of the list. The newest stands first.
    $menu, $first, $second = (Get-Point $window 55 55), (Get-Point $window 330 165), (Get-Point $window 330 313)
    $opened = $again = $unclear = 0
    # A round that cannot tell is done once more, with a task and letters of its own (#1244). `$try` counts them all.
    for ($round = $try = 1; $round -le $Rounds; $try++) {
        $newest, $pressed = Get-ChildItem "$folder/Tasks/*.md" | Sort-Object Name -Descending | Select-Object -First 2
        # The window has read the newest one when it can be opened and written in. This click may miss: the task of the round before can still be coming into the list.
        # So it is tried again, and the last line says how often. It is not the click that is tested.
        $clock = [Diagnostics.Stopwatch]::StartNew()
        $found = ''
        $seen = "seen$([char](96 + $try))"
        while ($found -notmatch [regex]::Escape($newest.Name)) {    # a try that missed can have left the letters in another task as well
            if ($clock.Elapsed.TotalSeconds -gt 60) { Stop-Round $round "$($newest.Name) was not opened from the top of the list" $clock $found }
            $opened++
            Send-Click $window $menu 30
            Start-Sleep 1    # for the list to stand there; when that is too short, the click is tried again
            Send-Click $window $first 100
            $found = Send-Typed $window $seen 6    # two times the letters, then the click itself is tried again
        }
        Send-Click $window $menu 30
        Send-Message $window 8 0 0      # WM_KILLFOCUS
        # The window looks at the files when it comes back, but not twice within two seconds.
        Start-Sleep -Milliseconds 2200
        New-Task ('202607{0:d2}-100000' -f $try) "New one $try"
        # So long a finger holds the button.
        Send-Click $window $second 100
        $typed = "typed$([char](96 + $try))"
        $clock = [Diagnostics.Stopwatch]::StartNew()
        $found = Send-Typed $window $typed 30
        # The list has to stand there again within those 2.2 s. On a machine that stands still for longer the press meets the page that is still open, and "typed" stands right
        # behind "seen" in it. It looks the same when the program opens the row above. The machine catches up, and such a program does it each time (#990: 8 of 8).
        if ($found -eq $newest.Name -and (Read-Tasks)[$found].Contains("$seen$typed") -and (++$unclear) -lt 3) { $again++; continue }
        if ($found -ne $pressed.Name) { Stop-Round $round "$($pressed.Name) was pressed" $clock $found }
        $unclear = 0
        $round++
    }
    '{0} times a new task came above the one that was pressed, and each time that one was opened. To see the newest one first took {1} clicks. {2} rounds could not tell and were done again' -f $Rounds, $opened, $again
} finally {
    Stop-Program $process
    # Only the folder that was made above.
    if ((Split-Path $folder -Leaf) -eq $name) { Remove-Trial $folder }
}
