# A click opens the row that was pressed, also when a new row comes above it in that moment (#990; app/hands.blood). Somebody comes back to the window with a click on a task,
# and another program writes a new one while the button is down. The tests of the window play its loop; here it is the real one.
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

# `$Meanwhile` is done while the button is down. The focus tells the window to look at the files, so it comes last: a window that begins the look under the click finds what `$Meanwhile`
# wrote and moves the row, as before #990. Windows gives the focus first. Then the answer can be there before the press whenever this script is held up between the two, the row has moved
# already, the one above is opened rightly, and the build is red (#1244). A machine that stands still for half a second while the button is down is still red: that long a press is no click
# any more (app/hands.blood). Not met here: an answer that is on its way already when the button goes down.
function Send-Click([IntPtr]$Window, [int]$At, [int]$Held, [scriptblock]$Meanwhile = {}) {
    Send-Message $Window 0x200 0 $At    # WM_MOUSEMOVE
    Send-Message $Window 0x201 1 $At    # WM_LBUTTONDOWN
    & $Meanwhile
    Send-Message $Window 7 0 0          # WM_SETFOCUS
    Start-Sleep -Milliseconds $Held
    Send-Message $Window 0x202 0 $At    # WM_LBUTTONUP
}

# Each task that is there, by its name, with its text.
function Read-Tasks {
    $all = [ordered]@{}
    foreach ($file in Get-ChildItem "$folder/Tasks/*.md") { $all[$file.Name] = Read-Shared $file }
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
    $opened = 0
    foreach ($round in 1..$Rounds) {
        $newest, $pressed = Get-ChildItem "$folder/Tasks/*.md" | Sort-Object Name -Descending | Select-Object -First 2
        # The window has read the newest one when it can be opened and written in. This click may miss: the task of the round before can still be coming into the list.
        # So it is tried again, and the last line says how often. It is not the click that is tested.
        $clock = [Diagnostics.Stopwatch]::StartNew()
        $found = ''
        while ($found -notmatch [regex]::Escape($newest.Name)) {    # a try that missed can have left the letters in another task as well
            if ($clock.Elapsed.TotalSeconds -gt 60) { Stop-Round $round "$($newest.Name) was not opened from the top of the list" $clock $found }
            $opened++
            Send-Click $window $menu 30
            Start-Sleep 1    # for the list to stand there; when that is too short, the click is tried again
            Send-Click $window $first 100
            $found = Send-Typed $window "seen$([char](96 + $round))" 6    # two times the letters, then the click itself is tried again
        }
        Send-Click $window $menu 30
        Send-Message $window 8 0 0      # WM_KILLFOCUS
        # The window looks at the files when it comes back, but not twice within two seconds. The list has to stand there again by then too.
        Start-Sleep -Milliseconds 2200
        Send-Click $window $second 100 { New-Task "2026070$round-100000" "New one $round" }
        $typed = "typed$([char](96 + $round))"
        $clock = [Diagnostics.Stopwatch]::StartNew()
        $found = Send-Typed $window $typed 30
        if ($found -ne $pressed.Name) { Stop-Round $round "$($pressed.Name) was pressed" $clock $found }
    }
    '{0} times a new task came above the one that was pressed, and each time that one was opened. To see the newest one first took {1} clicks' -f $Rounds, $opened
} finally {
    Stop-Program $process
    # Only the folder that was made above.
    if ((Split-Path $folder -Leaf) -eq $name) { Remove-Trial $folder }
}
