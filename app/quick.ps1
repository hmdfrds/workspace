# How soon the built program can be written in, and what a letter costs on a long page: the three limits of its speed (#20). It starts it with a made-up
# folder, clicks into the day and types, with messages to that window only. Red when it takes more than the limits. GitHub runs it for every pull request.
# The limits are for GitHub's machine, which draws with the processor. Where they come from stands in docs/design/architecture.md, "How quick it is".
param([string]$Program = "$PSScriptRoot/../target/Workspace/workspace.exe", [int]$Letters = 20, [double]$MostStart = 2, [double]$MostLetter = 15)
$ErrorActionPreference = 'Stop'
. "$PSScriptRoot/window.ps1"

# A folder whose day has so many lines, with so many tasks.
function New-Folder([int]$Lines, [int]$Tasks) {
    $folder = Join-Path ([IO.Path]::GetTempPath()) "quick-$PID-$Lines-$Tasks"
    $null = New-Item -ItemType Directory "$folder/Today", "$folder/Wiki", "$folder/Tasks"
    # With the line ends that the program writes, so that the first new length of the file is that of the letter.
    [IO.File]::WriteAllText("$folder/Today/$(Get-Day).md", (New-Page $Lines))
    for ($n = 0; $n -lt $Tasks; $n++) {
        [IO.File]::WriteAllText("$folder/Tasks/$([datetime]::new(2026, 6, 1).AddMinutes($n).ToString('yyyyMMdd-HHmmss')).md", "# Task $n`n`nwhat has to be done`n")
    }
    @{ window = Get-Place } | ConvertTo-Json | Set-Content "$folder/settings.json"
    $folder
}

# Starts the program, writes a letter as soon as its window is there, and waits until that is in the file. With `Typing` also how much
# the thread of the window works for a letter: it alone lays the page out, and other threads draw where there is no graphics chip. The middle one of all letters counts,
# for now and then something else comes in between. Each letter has the time to be drawn. When they come quicker than that, a slow program leaves pictures out and looks as cheap as a quick one (tried on 29 December 2026, #720).
function Measure-Program([int]$Lines, [int]$Tasks, [switch]$Typing) {
    $folder = New-Folder $Lines $Tasks
    $env:WORKSPACE_FOLDER = $folder
    $file = "$folder/Today/$(Get-Day).md"
    $before = (Get-Item $file).Length
    $watch = [Diagnostics.Stopwatch]::StartNew()
    $process = Start-Process $Program -PassThru
    try {
        $window = Wait-Window $process
        $shown = $watch.Elapsed.TotalSeconds
        Enter-Page $window
        Send-Letter $window 'q'
        while ((Get-Item $file).Length -eq $before) {
            if ($watch.Elapsed.TotalSeconds -gt 60) { throw 'The letter never came into the file' }
            Start-Sleep -Milliseconds 5
        }
        $written = $watch.Elapsed.TotalSeconds
        $letter = 0.0
        $last = 0.0
        if ($Typing) {
            $thread = Open-WindowThread $process
            Start-Sleep 8
            # The letters come behind the first one. No word of the page has a q.
            $page = Read-Page $file
            $typed = -join (0..($Letters - 1) | ForEach-Object { [char](97 + $_ % 26) })
            $all = foreach ($one in $typed.ToCharArray()) {
                $from = [Workspace.Work]::Of($thread)
                Send-Letter $window $one
                Start-Sleep -Milliseconds 500
                [Workspace.Work]::Of($thread) - $from
            }
            $letter = ($all | Sort-Object)[[Math]::Floor($Letters / 2)]
            # The last letter has had its half second before.
            $last = 0.5 + (Wait-Page $file $page.Insert($page.IndexOf('q') + 1, $typed))
        }
        [pscustomobject]@{ Shown = $shown; Written = $written; Letter = $letter; Last = $last }
    } finally {
        Stop-Program $process
        Remove-Trial $folder
    }
}

# A start that took too long is measured once more, and the lower one counts: whatever else runs on the machine only adds to it. In 33 runs of GitHub the start with 1,000 tasks took
# 0.4 s in the middle and once 2.05 s (#1077). A program that is too slow is so both times.
function Measure-Twice([int]$Lines, [int]$Tasks, [switch]$Typing) {
    $one = Measure-Program $Lines $Tasks -Typing:$Typing
    if ($one.Written -le $MostStart) { return $one }
    Write-Host ('{0:n0} lines and {1:n0} tasks: a letter in the file after {2:n2} s, so once more' -f $Lines, $Tasks, $one.Written)
    $two = Measure-Program $Lines $Tasks -Typing:$Typing
    # A late last letter is told from whichever try it was in: it has no limit, and a slow disk is to be seen (#1179).
    $one.Last = $two.Last = [Math]::Max($one.Last, $two.Last)
    if ($two.Written -lt $one.Written) { $two } else { $one }
}

$page = New-Page 10000
$before = [Workspace.Work]::Yardstick($page)
# The first start of a new file does not count: Windows loads and scans it then, which took 2.7 s once in 15 (#837).
$null = Measure-Program 100 0
$short = Measure-Twice 100 0 -Typing
$tasks = Measure-Twice 100 1000
$long = Measure-Twice 10000 0 -Typing
# Whatever else runs on the machine only adds to it, so the lower one is nearer to the truth.
$yard = [Math]::Min($before, [Workspace.Work]::Yardstick($page))
# The first thread draws a part of each picture too, on a short page as on a long one. So the limit is for what the length adds.
$more = ($long.Letter - $short.Letter) / $yard
foreach ($one in @('100 lines', $short), @('1,000 tasks', $tasks), @('10,000 lines', $long)) {
    '{0,-13} window after {1:n2} s, a letter in the file after {2:n2} s, at most {3}' -f $one[0], $one[1].Shown, $one[1].Written, $MostStart
}
'A letter      {0:n1} times the yardstick more on 10,000 lines than on 100, at most {1} ({2:n0} and {3:n0} million steps of the processor, the yardstick {4:n1})' -f $more, $MostLetter, ($long.Letter / 1e6), ($short.Letter / 1e6), ($yard / 1e6)
'The last letter was in the file at most {0:n2} s after it was typed on 100 lines, and {1:n2} s on 10,000 (no limit: a slow disk is not the program)' -f $short.Last, $long.Last
$slowest = ($short, $tasks, $long | Measure-Object Written -Maximum).Maximum
if ($slowest -gt $MostStart -or $more -gt $MostLetter) { throw 'The program is slower than it may be' }
