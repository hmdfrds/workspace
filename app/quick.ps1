# How soon the built program can be written in, and what a letter costs on a long page: the three limits of its speed (#20). It starts it with a made-up
# folder, clicks into the day and types, with messages to that window only. Red when it takes more than the limits. GitHub runs it for every pull request.
# The limits are for GitHub's machine, which draws with the processor. Where they come from stands in docs/design/architecture.md, "How quick it is".
param([string]$Program = "$PSScriptRoot/../target/Workspace/workspace.exe", [int]$Letters = 30, [double]$MostStart = 2, [double]$MostLetter = 75)
$ErrorActionPreference = 'Stop'
. "$PSScriptRoot/window.ps1"

# A folder whose day has so many lines, with so many tasks.
function New-Folder([int]$Lines, [int]$Tasks) {
    $folder = Join-Path ([IO.Path]::GetTempPath()) "quick-$PID-$Lines-$Tasks"
    $null = New-Item -ItemType Directory "$folder/Today", "$folder/Wiki", "$folder/Tasks"
    $words = 'plain words about the shop and how it is paid', 'a line with **bold** words and `code` in it', 'see [the page](../Wiki/a.md) for the #shop', '- [ ] a box that is still open'
    # With the line ends that the program writes, so that the file grows by the letters alone.
    [IO.File]::WriteAllText("$folder/Today/$(Get-Day).md", ((0..($Lines - 1) | ForEach-Object { $words[$_ % 4] }) -join "`n") + "`n")
    for ($n = 0; $n -lt $Tasks; $n++) {
        [IO.File]::WriteAllText("$folder/Tasks/$([datetime]::new(2026, 6, 1).AddMinutes($n).ToString('yyyyMMdd-HHmmss')).md", "# Task $n`n`nwhat has to be done`n")
    }
    @{ window = Get-Place } | ConvertTo-Json | Set-Content "$folder/settings.json"
    $folder
}

function Send-Message([IntPtr]$Window, [int]$Code, [int]$W, [int]$L) {
    if (-not [Workspace.Screen]::PostMessageW($Window, $Code, [IntPtr]$W, [IntPtr]$L)) { throw "The window did not take the message $Code" }
}

function Send-Letter([IntPtr]$Window, [char]$Letter) { Send-Message $Window 0x102 $Letter 1 }   # WM_CHAR

# Starts the program, writes a letter as soon as its window is there, and waits until that is in the file. With `Typing` also how long
# the thread of the window works for a letter: it alone lays the page out, and other threads draw where there is no graphics chip. Each letter has the time to
# be drawn. When they come quicker than that, a slow program leaves pictures out and looks as cheap as a quick one (tried on 29 December 2026, #720).
function Measure-Program([int]$Lines, [int]$Tasks, [switch]$Typing) {
    $folder = New-Folder $Lines $Tasks
    $env:WORKSPACE_FOLDER = $folder
    $file = "$folder/Today/$(Get-Day).md"
    $before = (Get-Item $file).Length
    $watch = [Diagnostics.Stopwatch]::StartNew()
    $process = Start-Process $Program -PassThru
    try {
        while (($window = [Workspace.Screen]::Find($process.Id)) -eq [IntPtr]::Zero) {
            if ($watch.Elapsed.TotalSeconds -gt 60 -or $process.HasExited) { throw 'The program shows no window' }
            Start-Sleep -Milliseconds 5
        }
        $shown = $watch.Elapsed.TotalSeconds
        $at = 250 -shl 16 -bor 400   # into the words of the day
        Send-Message $window 7 0 0          # WM_SETFOCUS
        Send-Message $window 0x200 0 $at    # WM_MOUSEMOVE
        Send-Message $window 0x201 1 $at    # WM_LBUTTONDOWN
        Send-Message $window 0x202 0 $at    # WM_LBUTTONUP
        Send-Letter $window 'q'
        while ((Get-Item $file).Length -eq $before) {
            if ($watch.Elapsed.TotalSeconds -gt 60) { throw 'The letter never came into the file' }
            Start-Sleep -Milliseconds 5
        }
        $written = $watch.Elapsed.TotalSeconds
        $letter = 0.0
        if ($Typing) {
            # The first thread of the program is that of its window.
            $spent = { $process.Refresh(); ($process.Threads | Sort-Object StartTime | Select-Object -First 1).TotalProcessorTime.TotalMilliseconds }
            Start-Sleep 8
            $from = & $spent
            Start-Sleep 3
            $rest = ((& $spent) - $from) / 3000
            $from = & $spent
            $typed = [Diagnostics.Stopwatch]::StartNew()
            for ($n = 0; $n -lt $Letters; $n++) { Send-Letter $window ([char](97 + $n % 26)); Start-Sleep -Milliseconds 500 }
            $letter = ((& $spent) - $from - $rest * $typed.ElapsedMilliseconds) / $Letters
            Start-Sleep 2
            if ((Get-Item $file).Length -ne $before + 1 + $Letters) { throw 'Not every letter came into the file' }
        }
        [pscustomobject]@{ Shown = $shown; Written = $written; Letter = $letter }
    } finally {
        if (-not $process.HasExited) { $process.Kill(); $process.WaitForExit() }
        Remove-Item -Recurse -Force $folder
    }
}

$short = Measure-Program 100 0 -Typing
$tasks = Measure-Program 100 1000
$long = Measure-Program 10000 0 -Typing
# The first thread draws a part of each picture too, on a short page as on a long one. So the limit is for what the length adds.
$more = $long.Letter - $short.Letter
# Whatever else runs on the machine only adds to the work, so of two measurements the lower one is nearer to the truth. On GitHub the same program needed 36 to 87 ms
# in 36 runs (30 December 2026), by the machine and by chance. A program that is really slower is over the limit both times.
if ($more -gt $MostLetter) {
    'A letter      {0:n1} ms more on 10,000 lines is over {1}: measured once more' -f $more, $MostLetter
    $again = (Measure-Program 10000 0 -Typing).Letter - (Measure-Program 100 0 -Typing).Letter
    $more = [Math]::Min($more, $again)
}
foreach ($one in @('100 lines', $short), @('1,000 tasks', $tasks), @('10,000 lines', $long)) {
    '{0,-13} window after {1:n2} s, a letter in the file after {2:n2} s, at most {3}' -f $one[0], $one[1].Shown, $one[1].Written, $MostStart
}
'A letter      {0:n1} ms of work on 100 lines, {1:n1} ms more on 10,000, at most {2}' -f $short.Letter, $more, $MostLetter
$slowest = ($short, $tasks, $long | Measure-Object Written -Maximum).Maximum
if ($slowest -gt $MostStart -or $more -gt $MostLetter) { throw 'The program is slower than it may be' }
