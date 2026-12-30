# What the built program takes while nobody touches it (#20, #644): starts it with a made-up folder, lets it come to rest, and counts for a while. Whatever it
# has started counts too. Red when it takes more than the limits, or when its window does not come and go as it should (#421). It opens a real window, so GitHub runs it, and nobody has to on their own screen.
# 20 seconds, for that is how often the program looks at its files: one such look is always in it.
# The limits are for GitHub's machine, and where they come from stands in docs/design/architecture.md, "At rest".
param([string]$Program = "$PSScriptRoot/../target/Workspace/workspace.exe", [int]$Settle = 15, [int]$Seconds = 20,
    [double]$MostProcessor = 5.0, [int]$MostCalls = 100, [int]$MostMemory = 160)
$ErrorActionPreference = 'Stop'

# The program and everything below it, out of a list of all programs. Windows gives the number of an ended program to a new one, which would then
# inherit the children of the old one: 120 programs were counted once (#785). So a child counts only if it is not older than its parent, as in psutil.
function Select-Family($All, [int]$Id) {
    $family = @($All | Where-Object { $_.ProcessId -eq $Id })
    for ($n = 0; $n -lt $family.Count; $n++) {
        $parent = $family[$n]
        $family += @($All | Where-Object { $_.ParentProcessId -eq $parent.ProcessId -and $_.CreationDate -ge $parent.CreationDate -and $_.ProcessId -notin $family.ProcessId })
    }
    $family
}

# A list whose answer is known: 10 is ours, with 11 below it and 12 below that. 20 and 21 had an older program 10 as their parent, and 30 an older 11.
$made = foreach ($one in (10, 1, 5), (11, 10, 6), (12, 11, 7), (20, 10, 2), (21, 20, 8), (30, 11, 5), (40, 1, 9)) {
    [pscustomobject]@{ ProcessId = $one[0]; ParentProcessId = $one[1]; CreationDate = [datetime]::new(2026, 1, 1, 0, 0, $one[2]) }
}
$counted = (Select-Family $made 10).ProcessId -join ' '
if ($counted -ne '10 11 12') { throw "The programs are counted wrongly: $counted in place of 10 11 12" }

# All of them, added up.
function Measure-Family([int]$Id) {
    $family = @(Select-Family (Get-CimInstance Win32_Process) $Id)
    $sum = [pscustomobject]@{ At = [datetime]::UtcNow; Names = $family.Name; Processor = 0.0; Calls = 0.0; Memory = 0.0 }
    foreach ($one in $family) {
        $sum.Processor += ($one.KernelModeTime + $one.UserModeTime) / 1e7
        $sum.Calls += $one.ReadOperationCount + $one.WriteOperationCount + $one.OtherOperationCount
        $sum.Memory += $one.PrivatePageCount / 1MB
    }
    $sum
}

. "$PSScriptRoot/window.ps1"

$place = Get-Place
$folder = Join-Path ([IO.Path]::GetTempPath()) "quiet-$PID"
$null = New-Item -ItemType Directory "$folder/Today", "$folder/Wiki"
1..60 | ForEach-Object { "- line $_ about #shop and a [page](../Wiki/p$($_ % 20).md)" } | Set-Content "$folder/Today/$(Get-Day).md"
0..19 | ForEach-Object { "- [Page $_](p$_.md)" } | Set-Content "$folder/Wiki/SUMMARY.md"
foreach ($n in 0..19) { "# Page $n`n" + ("words of a page about #shop`n" * 200) | Set-Content "$folder/Wiki/p$n.md" }
@{ window = $place } | ConvertTo-Json | Set-Content "$folder/settings.json"
$env:WORKSPACE_FOLDER = $folder
$window = Start-Process $Program -PassThru
try {
    Start-Sleep $Settle
    $first = Get-ProgramWindow $window 'first'
    $from = Measure-Family $window.Id
    Start-Sleep $Seconds
    $to = Measure-Family $window.Id
    $second = Get-ProgramWindow $window 'second'
    if ($second -ne $first) { throw 'The program window changed by the second sample' }
    # Maximise the measured window and close it (SW_MAXIMIZE, WM_CLOSE).
    $null = [Workspace.Screen]::ShowWindow($second, 3)
    Start-Sleep 1
    if (-not [Workspace.Screen]::PostMessageW($second, 0x10, [IntPtr]::Zero, [IntPtr]::Zero)) { throw 'Could not close the measured window' }
    if (-not $window.WaitForExit(20000)) { throw 'The program does not end when its window is closed' }
    $kept = (Get-Content -Raw "$folder/settings.json" | ConvertFrom-Json).window
    $place.maximised = $true
    'The place of its window: {0}' -f ($kept | ConvertTo-Json -Compress)
    if (($kept | ConvertTo-Json -Compress) -ne ($place | ConvertTo-Json -Compress)) { throw "Its window was given another place: $($place | ConvertTo-Json -Compress)" }
} finally {
    if (-not $window.HasExited) { $window.Kill(); $window.WaitForExit() }
    Remove-Item -Recurse -Force $folder
}

$time = ($to.At - $from.At).TotalSeconds
$processor = 100 * ($to.Processor - $from.Processor) / $time
$calls = ($to.Calls - $from.Calls) / $time
'At rest for {0:n0} s: {1}' -f $time, ($to.Names -join ', ')
'  processor  {0:n2} % of one core, at most {1}' -f $processor, $MostProcessor
'  Windows    {0:n0} calls a second, at most {1}' -f $calls, $MostCalls
'  memory     {0:n0} MB of its own, at most {1}' -f $to.Memory, $MostMemory
if ($processor -gt $MostProcessor -or $calls -gt $MostCalls -or $to.Memory -gt $MostMemory) { throw 'The program takes more at rest than it may' }
