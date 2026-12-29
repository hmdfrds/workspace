# What the built program takes while nobody touches it (#20, #644): starts it with a made-up folder, lets it come to rest, and counts for a while. Whatever it
# has started counts too. Red when it takes more than the limits, or when its window does not come and go as it should (#421). It opens a real window, so GitHub runs it, and nobody has to on their own screen.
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

# The input indicator can be a visible window of this process too (#692).
# Exactly one visible, unminimised window must have a maximise button.
Add-Type -Namespace Workspace -Name Screen -MemberDefinition @'
private delegate bool Visit(IntPtr window, IntPtr data);
[DllImport("user32.dll")] private static extern bool EnumWindows(Visit visit, IntPtr data);
[DllImport("user32.dll")] private static extern uint GetWindowThreadProcessId(IntPtr window, out uint process);
[DllImport("user32.dll")] private static extern bool IsWindowVisible(IntPtr window);
[DllImport("user32.dll")] private static extern bool IsIconic(IntPtr window);
[DllImport("user32.dll")] private static extern int GetWindowLongW(IntPtr window, int index);
[DllImport("user32.dll")] public static extern bool ShowWindow(IntPtr window, int how);
[DllImport("user32.dll")] public static extern bool PostMessageW(IntPtr window, uint code, IntPtr w, IntPtr l);

[DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
[DllImport("user32.dll")] public static extern IntPtr OpenInputDesktop(uint flags, bool inherit, uint access);
[DllImport("user32.dll")] public static extern bool CloseDesktop(IntPtr desktop);

public static IntPtr Find(uint process) {
    const int GWL_STYLE = -16, WS_MAXIMIZEBOX = 0x10000;
    IntPtr found = IntPtr.Zero;
    bool one = EnumWindows(delegate(IntPtr window, IntPtr data) {
        uint pid;
        GetWindowThreadProcessId(window, out pid);
        if (pid != process || !IsWindowVisible(window) || IsIconic(window) ||
            (GetWindowLongW(window, GWL_STYLE) & WS_MAXIMIZEBOX) == 0) return true;
        if (found != IntPtr.Zero) return false;
        found = window;
        return true;
    }, IntPtr.Zero);
    return one ? found : IntPtr.Zero;
}
'@

function Get-ProgramWindow([System.Diagnostics.Process]$Process, [string]$At) {
    $Process.Refresh()
    if ($Process.HasExited) { throw "The program ended before the $At sample with $($Process.ExitCode)" }
    $handle = [Workspace.Screen]::Find($Process.Id)
    if ($handle -eq [IntPtr]::Zero) { throw "Could not identify one visible program window at the $At sample" }
    $handle
}

# Inside of GitHub's small screen, or Windows would make it smaller.
$place = [pscustomobject]@{ left = 40; top = 30; right = 940; bottom = 690; maximised = $false }
$folder = Join-Path ([IO.Path]::GetTempPath()) "quiet-$PID"
$null = New-Item -ItemType Directory "$folder/Today", "$folder/Wiki"
1..60 | ForEach-Object { "- line $_ about #shop and a [page](../Wiki/p$($_ % 20).md)" } | Set-Content "$folder/Today/$(Get-Date -Format yyyy-MM-dd).md"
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
    # Draft only, after both readings. No key, mouse or focus change (#127).
    if ($env:GITHUB_ACTIONS -eq 'true') {
        $front = [Workspace.Screen]::GetForegroundWindow() -eq $second
        $inputDesk = [Workspace.Screen]::OpenInputDesktop(0, $false, 1)
        $access = $inputDesk -ne [IntPtr]::Zero
        if ($access) { $null = [Workspace.Screen]::CloseDesktop($inputDesk) }
        Write-Output "Window trial same=$($first -eq $second) input=$access foreground=$front"
    }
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
'At rest for {0:n0} s, {1} program(s)' -f $time, $to.Count
'  processor  {0:n2} % of one core, at most {1}' -f $processor, $MostProcessor
'  Windows    {0:n0} calls a second, at most {1}' -f $calls, $MostCalls
'  memory     {0:n0} MB of its own, at most {1}' -f $to.Memory, $MostMemory
if ($processor -gt $MostProcessor -or $calls -gt $MostCalls -or $to.Memory -gt $MostMemory) { throw 'The program takes more at rest than it may' }
