# How soon the built program can be written in, and what a letter costs on a long page: the three limits of its speed (#20). It starts it with a made-up
# folder, clicks into the day and types, with messages to that window only. Red when it takes more than the limits. GitHub runs it for every pull request.
# The limits are for GitHub's machine, which draws with the processor. Where they come from stands in docs/design/architecture.md, "How quick it is".
param([string]$Program = "$PSScriptRoot/../target/Workspace/workspace.exe", [int]$Letters = 20, [double]$MostStart = 2, [double]$MostLetter = 13)
$ErrorActionPreference = 'Stop'
. "$PSScriptRoot/window.ps1"

# What a thread has worked, exactly: the times of Windows go in steps of 15.6 ms. And a fixed piece of work, the yardstick: GitHub gives six kinds of processors, on which
# the same program needs up to twice as long (#837). It does what laying out a page does, it walks through 10,000 lines and their words and keeps something of each.
Add-Type -Namespace Workspace -Name Work -UsingNamespace System.Collections.Generic, System.Linq -MemberDefinition @'
[DllImport("kernel32.dll")] private static extern IntPtr OpenThread(uint access, bool inherit, uint id);
[DllImport("kernel32.dll")] private static extern bool QueryThreadCycleTime(IntPtr thread, out ulong cycles);
[DllImport("kernel32.dll")] private static extern IntPtr GetCurrentThread();

public static IntPtr Open(uint id) {
    const uint THREAD_QUERY_INFORMATION = 0x40;
    return OpenThread(THREAD_QUERY_INFORMATION, false, id);
}

public static double Of(IntPtr thread) {
    ulong cycles;
    if (!QueryThreadCycleTime(thread, out cycles)) throw new Exception("Windows does not say what the thread has worked");
    return cycles;
}

private static int Walk(string text) {
    int all = 0;
    var seen = new Dictionary<string, int>();
    foreach (string line in text.Split('\n')) {
        foreach (string word in line.Split(' ')) { int n; seen.TryGetValue(word, out n); seen[word] = n + 1; all += word.Length; }
        all += new List<char>(line).Count;
    }
    return all;
}

public static double Yardstick(string text) {
    // Until .NET has made its quickest code of it.
    for (int n = 0; n < 30; n++) Walk(text);
    var all = new List<double>();
    for (int n = 0; n < 60; n++) { double from = Of(GetCurrentThread()); Walk(text); all.Add(Of(GetCurrentThread()) - from); }
    return all.OrderBy(x => x).ElementAt(30);
}
'@

$words = 'plain words about the shop and how it is paid', 'a line with **bold** words and `code` in it', 'see [the page](../Wiki/a.md) for the #shop', '- [ ] a box that is still open'
function New-Page([int]$Lines) { ((0..($Lines - 1) | ForEach-Object { $words[$_ % 4] }) -join "`n") + "`n" }

# A folder whose day has so many lines, with so many tasks.
function New-Folder([int]$Lines, [int]$Tasks) {
    $folder = Join-Path ([IO.Path]::GetTempPath()) "quick-$PID-$Lines-$Tasks"
    $null = New-Item -ItemType Directory "$folder/Today", "$folder/Wiki", "$folder/Tasks"
    # With the line ends that the program writes, so that the file grows by the letters alone.
    [IO.File]::WriteAllText("$folder/Today/$(Get-Day).md", (New-Page $Lines))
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
            $process.Refresh()
            $thread = [Workspace.Work]::Open(($process.Threads | Sort-Object StartTime | Select-Object -First 1).Id)
            Start-Sleep 8
            $all = for ($n = 0; $n -lt $Letters; $n++) {
                $from = [Workspace.Work]::Of($thread)
                Send-Letter $window ([char](97 + $n % 26))
                Start-Sleep -Milliseconds 500
                [Workspace.Work]::Of($thread) - $from
            }
            $letter = ($all | Sort-Object)[[Math]::Floor($Letters / 2)]
            Start-Sleep 2
            if ((Get-Item $file).Length -ne $before + 1 + $Letters) { throw 'Not every letter came into the file' }
        }
        [pscustomobject]@{ Shown = $shown; Written = $written; Letter = $letter }
    } finally {
        if (-not $process.HasExited) { $process.Kill(); $process.WaitForExit() }
        Remove-Item -Recurse -Force $folder
    }
}

$page = New-Page 10000
$before = [Workspace.Work]::Yardstick($page)
# The first start of a new file does not count: Windows loads and scans it then, which took 2.7 s once in 15 (#837).
$null = Measure-Program 100 0
$short = Measure-Program 100 0 -Typing
$tasks = Measure-Program 100 1000
$long = Measure-Program 10000 0 -Typing
# Whatever else runs on the machine only adds to it, so the lower one is nearer to the truth.
$yard = [Math]::Min($before, [Workspace.Work]::Yardstick($page))
# The first thread draws a part of each picture too, on a short page as on a long one. So the limit is for what the length adds.
$more = ($long.Letter - $short.Letter) / $yard
foreach ($one in @('100 lines', $short), @('1,000 tasks', $tasks), @('10,000 lines', $long)) {
    '{0,-13} window after {1:n2} s, a letter in the file after {2:n2} s, at most {3}' -f $one[0], $one[1].Shown, $one[1].Written, $MostStart
}
'A letter      {0:n1} times the yardstick more on 10,000 lines than on 100, at most {1} ({2:n0} and {3:n0} million steps of the processor, the yardstick {4:n1})' -f $more, $MostLetter, ($long.Letter / 1e6), ($short.Letter / 1e6), ($yard / 1e6)
$slowest = ($short, $tasks, $long | Measure-Object Written -Maximum).Maximum
if ($slowest -gt $MostStart -or $more -gt $MostLetter) { throw 'The program is slower than it may be' }
