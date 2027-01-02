# When the finished program dies of a fault in its memory, the report has to say which version it was and name the functions (#1159; pkg/desktop/crash.blood). Nothing in the program can
# be asked to die, so a thread is started in it that begins at address 1, where no program has anything. It opens a real window, so GitHub runs it.
param([string]$Program = "$PSScriptRoot/../target/Workspace/workspace.exe")
$ErrorActionPreference = 'Stop'
. "$PSScriptRoot/window.ps1"
Add-Type -Namespace Workspace -Name Fault -MemberDefinition '[DllImport("kernel32.dll", SetLastError = true)] public static extern IntPtr CreateRemoteThread(IntPtr process, IntPtr security, IntPtr stack, IntPtr start, IntPtr with, uint how, out uint id);'

$folder = Join-Path ([IO.Path]::GetTempPath()) "fault-$PID"
$null = New-Item -ItemType Directory $folder
$env:WORKSPACE_FOLDER = $folder
$process = Start-Process $Program -PassThru
try {
    $null = Wait-Window $process
    $id = 0
    if ([Workspace.Fault]::CreateRemoteThread($process.Handle, 0, 0, 1, 0, 0, [ref]$id) -eq [IntPtr]::Zero) { throw 'Windows starts no thread in the program' }
    if (-not $process.WaitForExit(30000)) { throw 'The program lives on after a fault in its memory' }
    $report = Get-Content "$folder/Crashes/last.log"
    $report
    $version = "Workspace $((Get-Content (Join-Path (Split-Path $Program) 'version.txt')).Trim())"
    if ($report[0] -cne $version) { throw "The report does not begin with '$version'" }
    if (-not ($report -match '^blood crash: exception 0xc0000005')) { throw 'The report does not name the fault' }
    # When Windows loads a library in the moment of the fault, Blood gets no names, and the report has numbers (#1327). That is no fault of ours, and names.ps1 finds the names from them.
    # So that this way is tried with each build, the second line is made a number again when it has its name: it is Blood's own function that writes the report, in every one. The first line has
    # a place both ways, in the program and in memory.
    if ($report[3] -notmatch '^  #0 workspace\.exe\+0x([0-9a-f]+) \(0x([0-9a-f]+)\)$') { throw 'The report does not say where the program was' }
    $begin = [Convert]::ToInt64($Matches[2], 16) - [Convert]::ToInt64($Matches[1], 16)
    if ($report[4] -match '^  #1 __blood_win_unhandled_exception \+ 0x[0-9a-f]+ \(0x([0-9a-f]+)\)$') { $report[4] = '  #1 workspace.exe+0x{0:x} (0x{1})' -f ([Convert]::ToInt64($Matches[1], 16) - $begin), $Matches[1] }
    Set-Content "$folder/numbers.log" $report
    $named = @(& "$PSScriptRoot/names.ps1" -Report "$folder/numbers.log" -Program $Program)
    if ($report[4] -notmatch '^  #1 workspace\.exe\+0x' -or $named[4] -notmatch '^  #1 __blood_win_unhandled_exception \+ 0x') { throw "The report has neither names nor numbers that lead to them: '$($report[4])', '$($named[4])'" }
} finally {
    Stop-Program $process
    Remove-Trial $folder
}
