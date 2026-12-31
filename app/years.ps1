# What the built program does while nobody touches it, in a workspace after three years (#921): 5,000 pages, 1,100 days, 2,000 tasks and 7,500 lines for the AI.
# No small folder shows it: there each look at the files, every 20 seconds, once took the window 140 ms and read 4 MB. Red when a look takes more than the limits.
# None of them is a time, for the disk alone can take seconds. They are for GitHub's machine, whose .NET gives another yardstick than Windows PowerShell. Where they come from stands in docs/design/architecture.md, "After three years".
param([string]$Program = "$PSScriptRoot/../target/Workspace/workspace.exe", [int]$Settle = 10, [int]$Looks = 2,
    [double]$MostWork = 26, [int]$MostReads = 100, [double]$MostRead = 1)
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
    $line = '{"number":NUMBER,"day":"DAY","words":"- [ ] do the thing NUMBER in the shop, and look at the parcel","word":"Landed","id":"msg_NUMBER","made":[{"number":NUMBER,"helper":"ses_x","path":"C:/work/shop","name":"shop","sha":"SHA","title":"Thing NUMBER","who":"Ana","at":1700000000,"day":"DAY","hour":9,"minute":5,"merge":false,"far":"Main","lines":["main"],"was":"","stuck":"","proved":null,"answer":"msg_aNUMBER","must":null,"store_id":""}]}'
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

$page = New-Page 10000
$before = [Workspace.Work]::Yardstick($page)
$env:WORKSPACE_FOLDER = New-Years
$watch = [Diagnostics.Stopwatch]::StartNew()
$process = Start-Process $Program -PassThru
try {
    $null = Wait-Window $process
    $shown = $watch.Elapsed.TotalSeconds
    $thread = Open-WindowThread $process
    # It reads everything once.
    Start-Sleep $Settle
    $from = Get-Done $process $thread
    Start-Sleep (20 * $Looks)
    $null = Get-ProgramWindow $process 'last'
    $to = Get-Done $process $thread
} finally {
    if (-not $process.HasExited) { $process.Kill(); $process.WaitForExit() }
    Remove-Item -Recurse -Force "$temp/years-$PID"
}
# Whatever else runs on the machine only adds to it, so the lower one is nearer to the truth.
$yard = [Math]::Min($before, [Workspace.Work]::Yardstick($page))
$work = ($to.Work - $from.Work) / $yard / $Looks
$reads = ($to.Reads - $from.Reads) / $Looks
$read = ($to.Read - $from.Read) / 1MB / $Looks
'After three years: window after {0:n2} s, {1:n0} MB of its own. Every 20 seconds, at rest:' -f $shown, $to.Memory
'  window     {0:n1} times the yardstick, at most {1} (the yardstick {2:n1} million steps of the processor)' -f $work, $MostWork, ($yard / 1e6)
'  disk       {0:n0} reads of {1:n1} MB, at most {2} of {3}' -f $reads, $read, $MostReads, $MostRead
'  processor  {0:n2} s, all threads' -f (($to.Processor - $from.Processor) / $Looks)
if ($work -gt $MostWork -or $reads -gt $MostReads -or $read -gt $MostRead) { throw 'A workspace of three years takes more at rest than it may' }
