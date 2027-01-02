# What the built program does while nobody touches it, in a workspace after three years (#921): 5,000 pages, 1,100 days, 2,000 tasks and 7,500 lines for the AI.
# No small folder shows it: there each look at the files, every 20 seconds, once took the window 140 ms and read 4 MB. Red when a look takes more than the limits.
# None of them is a time, for the disk alone can take seconds. The work is counted in million steps of the processor. The limits are for GitHub's machines; where they come from stands in docs/design/architecture.md, "After three years".
param([string]$Program = "$PSScriptRoot/../target/Workspace/workspace.exe", [int]$Settle = 25, [int]$Looks = 2,
    [double]$MostWork = 160, [double]$MostRest = 12, [int]$MostReads = 100, [double]$MostRead = 1)
$ErrorActionPreference = 'Stop'
. "$PSScriptRoot/window.ps1"

$temp = [IO.Path]::GetTempPath()

# A file that was written just now is read twice (`Stamp.settled`), and after three years hardly one was.
function Write-Old([string]$Path, [string]$Text) {
    [IO.File]::WriteAllText($Path, $Text)
    [IO.File]::SetLastWriteTimeUtc($Path, [datetime]::UtcNow.AddHours(-1))
}

function New-Years {
    $folder = Join-Path $temp "years-$PID"
    $null = New-Item -ItemType Directory "$folder/Today", "$folder/Tasks"
    $page = New-Page 60
    for ($n = 0; $n -lt 5000; $n++) {
        $part = "$folder/Wiki/a$([Math]::Floor($n / 100))"
        if ($n % 100 -eq 0) { $null = New-Item -ItemType Directory $part }
        Write-Old "$part/p$n.md" "# Page $n`n`n$page"
    }
    $today = (Get-Date).Date
    $page = New-Page 12
    for ($n = 0; $n -lt 1100; $n++) { Write-Old "$folder/Today/$($today.AddDays(-$n).ToString('yyyy-MM-dd')).md" "$page- [x] done $n`n" }
    for ($n = 0; $n -lt 2000; $n++) {
        Write-Old "$folder/Tasks/$([datetime]::new(2024, 1, 1).AddHours($n).ToString('yyyyMMdd-HHmmss')).md" "# Task $n`n`nwhat has to be done`n"
    }
    # Each line has a commit that is on the main line: they are what the window goes through.
    $line = '{"number":NUMBER,"day":"DAY","words":"- [ ] do the thing NUMBER in the shop, and look at the parcel","word":"Landed","told":"in main","id":"msg_NUMBER","made":[{"number":NUMBER,"helper":"ses_x","path":"C:/work/shop","name":"shop","sha":"SHA","title":"Thing NUMBER","who":"Ana","at":1700000000,"day":"DAY","hour":9,"minute":5,"merge":false,"kept":"Server","told":"in main","was":"","stuck":"","proved":null,"answer":"msg_aNUMBER","must":null,"store_id":""}]}'
    $lines = for ($n = 7500; $n -gt 0; $n--) { $line.Replace('NUMBER', "$n").Replace('DAY', $today.AddDays(-[Math]::Floor($n / 10)).ToString('yyyy-MM-dd')).Replace('SHA', ($n * 7919).ToString('x40')) }
    Write-Old "$folder/conversations.json" ('{"next":7501,"here":{"source":{"chat":"ses_1","linux":""},"seen":"","lines":[' + ($lines -join ',') + '],"pending":[]},"parked":[],"torn":[]}')
    @{ window = Get-Place } | ConvertTo-Json | Set-Content "$folder/settings.json"
    $folder
}

# What the program has done so far: the thread of its window, and all of it on the disk.
function Get-Done([System.Diagnostics.Process]$Process, [IntPtr]$Thread) {
    $all = Get-CimInstance Win32_Process -Filter "ProcessId = $($Process.Id)"
    [pscustomobject]@{ Work = [Workspace.Work]::Of($Thread); Reads = [double]$all.ReadOperationCount; Read = [double]$all.ReadTransferCount; Processor = ($all.KernelModeTime + $all.UserModeTime) / 1e7; Memory = $all.PrivatePageCount / 1MB }
}

$env:WORKSPACE_FOLDER = New-Years
$watch = [Diagnostics.Stopwatch]::StartNew()
$process = Start-Process $Program -PassThru
try {
    $null = Wait-Window $process
    $shown = $watch.Elapsed.TotalSeconds
    $thread = Open-WindowThread $process
    # It reads everything once, and the first look, 20 s after the start, costs more than each one behind it.
    Start-Sleep $Settle
    $from = Get-Done $process $thread
    $last = $from.Work
    $seconds = @()
    $each = @()
    # Whatever else runs on the machine only adds to a look, so the lowest one is nearest to the truth. One that is over the limit is looked at as many times again before it says red.
    while ($each.Count -lt $Looks -or ($each.Count -lt 2 * $Looks -and ($each | Measure-Object -Minimum).Minimum -gt $MostWork)) {
        $these = for ($n = 0; $n -lt 20; $n++) { Start-Sleep 1; $new = [Workspace.Work]::Of($thread); $new - $last; $last = $new }
        $seconds += $these
        # The look alone, and by itself what the window does in every second: that differs four times from machine to machine, and 20 seconds of it would hide a dear look.
        $rest = ($seconds | Sort-Object)[[Math]::Floor($seconds.Count / 2)] / 1e6
        $each += ($these | Measure-Object -Sum).Sum / 1e6 - 20 * $rest
    }
    $null = Get-ProgramWindow $process 'last'
    $to = Get-Done $process $thread
} finally {
    Stop-Program $process
    Remove-Trial "$temp/years-$PID"
}
$work = ($each | Measure-Object -Minimum).Minimum
$reads = ($to.Reads - $from.Reads) / $each.Count
$read = ($to.Read - $from.Read) / 1MB / $each.Count
'After three years: window after {0:n2} s, {1:n0} MB of its own. Every 20 seconds, at rest:' -f $shown, $to.Memory
'  window     {0:n0} million steps of the processor, at most {1} (each look: {2}), and between two looks {3:n1} a second, at most {4}' -f $work, $MostWork, (($each | ForEach-Object { $_.ToString('n0') }) -join ', '), $rest, $MostRest
'  disk       {0:n0} reads of {1:n1} MB, at most {2} of {3}' -f $reads, $read, $MostReads, $MostRead
'  processor  {0:n2} s, all threads' -f (($to.Processor - $from.Processor) / $each.Count)
# A program that does not look any more would seem to be the cheapest of all.
if ($work -lt 10) { throw 'The window did not look at its files' }
if ($work -gt $MostWork -or $rest -gt $MostRest -or $reads -gt $MostReads -or $read -gt $MostRead) { throw 'A workspace of three years takes more at rest than it may' }
