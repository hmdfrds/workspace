# When the finished program dies of a fault in its memory, the report has to say which version it was and name the functions (#1159; pkg/desktop/crash.blood). Nothing in the program can
# be asked to die, so a thread is started in it that begins at address 1, where no program has anything. It opens a real window, so GitHub runs it.
# The names have to come from names.ps1 too, when a report has only numbers (#1327).
param([string]$Program = "$PSScriptRoot/../target/Workspace/workspace.exe")
$ErrorActionPreference = 'Stop'
. "$PSScriptRoot/window.ps1"
Add-Type -Namespace Workspace -Name Fault -MemberDefinition @'
[DllImport("kernel32.dll", SetLastError = true)] public static extern IntPtr CreateRemoteThread(IntPtr process, IntPtr security, IntPtr stack, IntPtr start, IntPtr with, uint how, out uint id);
private delegate bool Visit(IntPtr symbol, uint size, IntPtr with);
[DllImport("dbghelp.dll", CharSet = CharSet.Unicode, SetLastError = true)] private static extern bool SymInitializeW(IntPtr of, string path, bool all);
[DllImport("dbghelp.dll", CharSet = CharSet.Unicode, SetLastError = true)] private static extern ulong SymLoadModuleExW(IntPtr of, IntPtr file, string image, string name, ulong at, uint size, IntPtr data, uint how);
[DllImport("dbghelp.dll", CharSet = CharSet.Unicode, SetLastError = true)] private static extern bool SymEnumSymbolsW(IntPtr of, ulong at, string mask, Visit visit, IntPtr with);
[DllImport("dbghelp.dll")] private static extern bool SymCleanup(IntPtr of);

// Where each function of a package of ours begins in the program.
public static ulong[] Begins(string program, string package) {
    IntPtr session = new IntPtr(0x1328);
    var all = new System.Collections.Generic.List<ulong>();
    if (!SymInitializeW(session, System.IO.Path.GetDirectoryName(program), false)) throw new System.ComponentModel.Win32Exception();
    try {
        ulong at = SymLoadModuleExW(session, IntPtr.Zero, program, null, 0, 0, IntPtr.Zero, 0);
        // SYMBOL_INFOW has its `Address` at 56.
        if (at == 0 || !SymEnumSymbolsW(session, at, "*blood$" + package + "_*", delegate(IntPtr symbol, uint size, IntPtr with) { all.Add((ulong)Marshal.ReadInt64(symbol, 56) - at); return true; }, IntPtr.Zero)) throw new System.ComponentModel.Win32Exception();
    } finally { SymCleanup(session); }
    return all.ToArray();
}
'@
$Program = (Resolve-Path -LiteralPath $Program).Path
$beside = Split-Path $Program
$version = "Workspace $((Get-Content (Join-Path $beside 'version.txt')).Trim())"
$folder = Join-Path ([IO.Path]::GetTempPath()) "fault-$PID"
$null = New-Item -ItemType Directory $folder
$own = '^(  #\d+ )__blood_win_unhandled_exception \+ 0x[0-9a-f]+ \(0x[0-9a-f]+\)$'   # Blood's function that writes the report stands in every one

# One death: the lines of its report, and where the program lay in memory. Each report has to say all but the names.
function Get-Death([int]$Time) {
    $env:WORKSPACE_FOLDER = Join-Path $folder $Time
    $null = New-Item -ItemType Directory $env:WORKSPACE_FOLDER
    $process = Start-Process $Program -PassThru
    try {
        $null = Wait-Window $process
        $module = $process.MainModule
        $id = 0
        if ([Workspace.Fault]::CreateRemoteThread($process.Handle, 0, 0, 1, 0, 0, [ref]$id) -eq [IntPtr]::Zero) { throw 'Windows starts no thread in the program' }
        if (-not $process.WaitForExit(30000)) { throw 'The program lives on after a fault in its memory' }
        $report = @(Get-Content "$env:WORKSPACE_FOLDER/Crashes/last.log")
        $report | Out-Host
        if ($report[0] -cne $version) { throw "The report does not begin with '$version'" }
        if (-not ($report -match '^blood crash: exception 0xc0000005')) { throw 'The report does not name the fault' }
        if (-not ($report -match '^  #\d+ ')) { throw 'The report does not say where the program was' }
        @{ Report = $report; Begin = $module.BaseAddress.ToInt64(); Size = $module.ModuleMemorySize }
    } finally { Stop-Program $process }
}

try {
    $death = Get-Death 1
    # Now and then Windows gives Blood no names (#1327), and that is no fault of ours. Twice in a row is no chance any more: after the window was there, 1 of 960 reports had only numbers.
    if (-not ($death.Report -match $own)) {
        'This report has only numbers, so the program dies once more:'
        $death = Get-Death 2
    }
    $report = $death.Report
    if (-not ($report -match $own)) { throw 'The report does not name our functions, twice in a row' }

    # Each name in the program is made a number again, and names.ps1 has to find the very names that Blood wrote, and no other.
    $numbers = $report | ForEach-Object {
        $place = if ($_ -match '^(  #\d+ ).* \+ 0x[0-9a-f]+( \(0x([0-9a-f]+)\))$') { [Convert]::ToInt64($Matches[3], 16) - $death.Begin } else { -1 }
        if ($place -ge 0 -and $place -lt $death.Size) { '{0}workspace.exe+0x{1:x}{2}' -f $Matches[1], $place, $Matches[2] } else { $_ }
    }
    Set-Content "$folder/numbers.log" $numbers
    $named = @(& "$PSScriptRoot/names.ps1" -Report "$folder/numbers.log" -Program $Program)
    if (Compare-Object $report $named -SyncWindow 0 -CaseSensitive) { throw "names.ps1 finds other names than Blood:`n$($named -join "`n")" }

    # The thread of this fault ran nothing of ours. So a made report goes through each function of a package, also those that Windows' table does not have.
    $begins = [Workspace.Fault]::Begins($Program, 'look')
    if ($begins.Count -lt 100) { throw "The program has only $($begins.Count) functions of pkg/look" }
    # Two lines more hold where a function begins: once as the place that failed, and once as a place to come back to, which belongs to the call before it and not to that function.
    # An older crash stands before it, as in a file that could not be put away (pkg/desktop/crash.blood).
    $places = @($begins[0], $begins[1]) + @($begins | ForEach-Object { $_ + 1 })
    $n = 0
    Set-Content "$folder/made.log" (@($version, 'blood crash: exception 0xc0000005 pc=0x1', ('blood crash: exception 0xc0000005 pc=0x{0:x}' -f ($death.Begin + $begins[0]))) + @($places | ForEach-Object { '  #{0} workspace.exe+0x{1:x} (0x{2:x})' -f $n++, $_, ($death.Begin + $_) }))
    $null, $null, $null, $failed, $back, $made = & "$PSScriptRoot/names.ps1" -Report "$folder/made.log" -Program $Program
    if ($failed -cnotmatch '^  #0 look[^$+]+ \+ 0x0 \(') { throw "names.ps1 does not name the function that failed at its beginning: '$failed'" }
    if ($back -cmatch ' \+ 0x0 \(') { throw "names.ps1 takes the function behind a call for the one that called: '$back'" }
    $wrong = @($made -cnotmatch '^  #\d+ [^$+]+ \+ 0x1 \(0x[0-9a-f]+\)$')
    "$($made.Count) functions of pkg/look, $($wrong.Count) without their name"
    if ($made.Count -ne $begins.Count -or $wrong) { throw "names.ps1 does not find: $($wrong | Select-Object -First 5)" }

    # And a workspace.pdb of another program is said, for its names would be wrong or none.
    $other = Join-Path $folder 'other'
    $null = New-Item -ItemType Directory $other
    Copy-Item $Program, (Join-Path $beside 'version.txt') $other
    Set-Content "$other/workspace.pdb" 'of another program'
    $said = 'nothing'
    try { $null = & "$PSScriptRoot/names.ps1" -Report "$folder/numbers.log" -Program "$other/workspace.exe" } catch { $said = "$_" }
    if ($said -notmatch 'does not belong to the program') { throw "names.ps1 takes a workspace.pdb of another program: '$said'" }
} finally {
    Remove-Trial $folder
}
