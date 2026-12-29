# What the built program takes while nobody touches it (#20, #644): starts it with a made-up folder, lets it come to rest, and counts for a while. Whatever it
# has started counts too. Red when it takes more than the limits. It opens a real window, so GitHub runs it, and nobody has to on their own screen.
# 20 seconds, for that is how often the program looks at its files: one such look is always in it.
# The limits are for GitHub's machine, and where they come from stands in docs/design/architecture.md, "At rest".
param([string]$Program = "$PSScriptRoot/../target/Workspace/workspace.exe", [int]$Settle = 15, [int]$Seconds = 20,
    [double]$MostProcessor = 5.0, [int]$MostCalls = 100, [int]$MostMemory = 160)
$ErrorActionPreference = 'Stop'

# The program and everything below it, added up.
function Measure-Family([int]$Id) {
    $all = Get-CimInstance Win32_Process
    $ids = @($Id)
    do {
        $before = $ids.Count
        $ids += @($all | Where-Object { $_.ParentProcessId -in $ids -and $_.ProcessId -notin $ids } | ForEach-Object { $_.ProcessId })
    } while ($ids.Count -gt $before)
    $sum = [pscustomobject]@{ At = [datetime]::UtcNow; Count = 0; Processor = 0.0; Calls = 0.0; Memory = 0.0 }
    foreach ($one in $all | Where-Object { $_.ProcessId -in $ids }) {
        $sum.Count++
        $sum.Processor += ($one.KernelModeTime + $one.UserModeTime) / 1e7
        $sum.Calls += $one.ReadOperationCount + $one.WriteOperationCount + $one.OtherOperationCount
        $sum.Memory += $one.PrivatePageCount / 1MB
    }
    $sum
}

$folder = Join-Path ([IO.Path]::GetTempPath()) "quiet-$PID"
$null = New-Item -ItemType Directory "$folder/Today", "$folder/Wiki"
1..60 | ForEach-Object { "- line $_ about #shop and a [page](../Wiki/p$($_ % 20).md)" } | Set-Content "$folder/Today/$(Get-Date -Format yyyy-MM-dd).md"
0..19 | ForEach-Object { "- [Page $_](p$_.md)" } | Set-Content "$folder/Wiki/SUMMARY.md"
foreach ($n in 0..19) { "# Page $n`n" + ("words of a page about #shop`n" * 200) | Set-Content "$folder/Wiki/p$n.md" }
$env:WORKSPACE_FOLDER = $folder
$window = Start-Process $Program -PassThru
try {
    Start-Sleep $Settle
    $from = Measure-Family $window.Id
    Start-Sleep $Seconds
    $to = Measure-Family $window.Id
    if ($window.HasExited) { throw "The program ended by itself with $($window.ExitCode)" }
} finally {
    if (-not $window.HasExited) { $window.Kill(); $window.WaitForExit() }
    Remove-Item -Recurse -Force $folder
}

$time = ($to.At - $from.At).TotalSeconds
$processor = 100 * ($to.Processor - $from.Processor) / $time
$calls = ($to.Calls - $from.Calls) / $time
'At rest for {0:n0} s, {1} program(s)' -f $time, $to.Count
'  processor  {0:n2} % of one core, at most {1}' -f $processor, $MostProcessor
'  Windows    {0:n0} calls a second, at most {1}' -f $calls, $MostCalls
'  memory     {0:n0} MB of its own, at most {1}' -f $to.Memory, $MostMemory
if ($processor -gt $MostProcessor -or $calls -gt $MostCalls -or $to.Memory -gt $MostMemory) { throw 'The program takes more at rest than it may' }
