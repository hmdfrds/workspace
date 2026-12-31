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

$process = Start-Process $Program -PassThru
try {
    $window = Wait-Window $process
    Start-Sleep 3
    # "Tasks" in the menu, and the second task of the list.
    $menu, $second = (Get-Point $window 55 94), (Get-Point $window 330 313)
    foreach ($round in 1..$Rounds) {
        Send-Click $window $menu 30
        Start-Sleep 1
        # The newest stands first.
        $pressed = (Get-ChildItem "$folder/Tasks/*.md" | Sort-Object Name -Descending)[1]
        Send-Message $window 8 0 0      # WM_KILLFOCUS
        # The window looks at the files when it comes back, but not twice within two seconds.
        Start-Sleep -Milliseconds 2200
        New-Task "2026070$round-100000" "New one $round"
        # So long a finger holds the button.
        Send-Click $window $second 100
        Start-Sleep 1
        $typed = "typed$([char](96 + $round))"
        foreach ($letter in $typed.ToCharArray()) { Send-Letter $window $letter }
        Start-Sleep 2
        $found = @(Get-ChildItem "$folder/Tasks/*.md" | Where-Object { [IO.File]::ReadAllText($_).Contains($typed) } | ForEach-Object Name) -join ', '
        if ($found -ne $pressed.Name) { throw "Round ${round}: $($pressed.Name) was pressed, and what was typed then stands in: '$found'" }
    }
    '{0} times a new task came above the one that was pressed, and each time that one was opened' -f $Rounds
} finally {
    if (-not $process.HasExited) { $process.Kill(); $process.WaitForExit() }
    # Only the folder that was made above.
    if ((Split-Path $folder -Leaf) -eq $name) { Remove-Item -Recurse -Force -LiteralPath $folder }
}
