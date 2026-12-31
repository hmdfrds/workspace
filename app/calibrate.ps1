# Temporary (#921).
$ErrorActionPreference = 'Stop'
. "$PSScriptRoot/window.ps1"
$temp = [IO.Path]::GetTempPath()

Add-Type -Namespace Workspace -Name Memory -UsingNamespace System.Collections.Generic, System.Linq -MemberDefinition @'
[DllImport("kernel32.dll")] private static extern bool QueryThreadCycleTime(IntPtr thread, out ulong cycles);
[DllImport("kernel32.dll")] private static extern IntPtr GetCurrentThread();
private static double Now() { ulong c; QueryThreadCycleTime(GetCurrentThread(), out c); return c; }
private class Thing { public string Path; public string Sha; public long At; }
// Looks each of many things up by its name, in an order that has nothing to do with where they lie, and holds what was found against it.
public static double Look(int many) {
    var random = new Random(7);
    var things = Enumerable.Range(0, many).Select(n => new Thing { Path = "Wiki/a" + n / 100 + "/p" + n + ".md", Sha = (n * 7919L).ToString("x40"), At = n }).OrderBy(x => random.Next()).ToArray();
    var known = things.OrderBy(x => random.Next()).ToDictionary(x => new string(x.Path.ToCharArray()), x => new Thing { Path = x.Path, Sha = new string(x.Sha.ToCharArray()), At = x.At });
    var all = new List<double>();
    int same = 0;
    for (int n = 0; n < 60; n++) {
        double from = Now();
        foreach (var t in things) { Thing k; if (known.TryGetValue(t.Path, out k) && k.At == t.At && k.Sha == t.Sha) same++; }
        if (n >= 20) all.Add(Now() - from);
    }
    if (same != 60 * many) throw new Exception("not all found");
    return all.OrderBy(x => x).ElementAt(20);
}
'@

# A file that was written just now is read twice (`Stamp.settled`), and after three years hardly one was.
function Write-Old([string]$Path, [string]$Text) {
    [IO.File]::WriteAllText($Path, $Text)
    [IO.File]::SetLastWriteTimeUtc($Path, [datetime]::UtcNow.AddHours(-1))
}

function New-Years([double]$Share) {
    $folder = Join-Path $temp "years-$PID"
    $null = New-Item -ItemType Directory "$folder/Today", "$folder/Tasks"
    $page = New-Page 60
    for ($n = 0; $n -lt 5000 * $Share; $n++) {
        $part = "$folder/Wiki/a$([Math]::Floor($n / 100))"
        if ($n % 100 -eq 0) { $null = New-Item -ItemType Directory $part }
        Write-Old "$part/p$n.md" "# Page $n`n`n$page"
    }
    $today = (Get-Date).Date
    $page = New-Page 12
    for ($n = 0; $n -lt 1100 * $Share; $n++) { Write-Old "$folder/Today/$($today.AddDays(-$n).ToString('yyyy-MM-dd')).md" "$page- [x] done $n`n" }
    for ($n = 0; $n -lt 2000 * $Share; $n++) {
        Write-Old "$folder/Tasks/$([datetime]::new(2024, 1, 1).AddHours($n).ToString('yyyyMMdd-HHmmss')).md" "# Task $n`n`nwhat has to be done`n"
    }
    # Each line has a commit that is on the main line: they are what the window goes through.
    $line = '{"number":NUMBER,"day":"DAY","words":"- [ ] do the thing NUMBER in the shop, and look at the parcel","word":"Landed","id":"msg_NUMBER","made":[{"number":NUMBER,"helper":"ses_x","path":"C:/work/shop","name":"shop","sha":"SHA","title":"Thing NUMBER","who":"Ana","at":1700000000,"day":"DAY","hour":9,"minute":5,"merge":false,"far":"Main","lines":["main"],"was":"","stuck":"","proved":null,"answer":"msg_aNUMBER","must":null,"store_id":""}]}'
    $lines = for ($n = [int](7500 * $Share); $n -gt 0; $n--) { $line.Replace('NUMBER', "$n").Replace('DAY', $today.AddDays(-[Math]::Floor($n / 10)).ToString('yyyy-MM-dd')).Replace('SHA', ($n * 7919).ToString('x40')) }
    Write-Old "$folder/conversations.json" ('{"next":99999,"here":{"source":{"chat":"ses_1","linux":""},"seen":"","lines":[' + ($lines -join ',') + '],"pending":[]},"parked":[],"torn":[]}')
    @{ window = Get-Place } | ConvertTo-Json | Set-Content "$folder/settings.json"
    $folder
}

# What the program has done so far: the thread of its window, and all of it on the disk.
function Get-Done([System.Diagnostics.Process]$Process, [IntPtr]$Thread) {
    $all = Get-CimInstance Win32_Process -Filter "ProcessId = $($Process.Id)"
    [pscustomobject]@{ Work = [Workspace.Work]::Of($Thread); Reads = [double]$all.ReadOperationCount; Read = [double]$all.ReadTransferCount; Processor = ($all.KernelModeTime + $all.UserModeTime) / 1e7; Memory = $all.PrivatePageCount / 1MB }
}

$page = New-Page 10000
function Show-Yards { 'YARD walk {0:n2} look9k {1:n2} look100k {2:n2}' -f ([Workspace.Work]::Yardstick($page) / 1e6), ([Workspace.Memory]::Look(9000) / 1e6), ([Workspace.Memory]::Look(100000) / 1e6) }
Show-Yards
foreach ($round in 1, 2) { foreach ($name in 'before', 'now') { foreach ($share in 1, 0.5) {
    $env:WORKSPACE_FOLDER = New-Years $share
    $process = Start-Process "$PWD/$name/workspace.exe" -PassThru
    try {
        $null = Wait-Window $process
        $thread = Open-WindowThread $process
        Start-Sleep 10
        $last = [Workspace.Work]::Of($thread)
        # Four looks, second by second: which work belongs to a look, and how much they differ.
        $all = for ($n = 0; $n -lt 80; $n++) { Start-Sleep 1; $new = [Workspace.Work]::Of($thread); [Math]::Round(($new - $last) / 1e6, 1); $last = $new }
        $null = Get-ProgramWindow $process 'last'
        "STEPS $name $share $round $($all -join ' ')"
    } finally {
        if (-not $process.HasExited) { $process.Kill(); $process.WaitForExit() }
        Remove-Item -Recurse -Force "$temp/years-$PID"
    }
} } }
Show-Yards
