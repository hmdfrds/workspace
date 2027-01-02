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
    # Blood's own function that writes the report is in every one.
    if (-not ($report -match '__blood_win_unhandled_exception')) { throw 'The report has numbers in place of names' }
} finally {
    Stop-Program $process
    Remove-Trial $folder
}
