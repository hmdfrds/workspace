# What the scripts that measure the built program share: its window, the place they give it, and the page it opens with (quiet.ps1, quick.ps1, letters.ps1).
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
function Get-Place { [pscustomobject]@{ left = 40; top = 30; right = 940; bottom = 690; maximised = $false } }

# The program's day begins at half past six.
function Get-Day { (Get-Date).AddMinutes(-390).ToString('yyyy-MM-dd') }

# The window of a program that was just started, as soon as it is there.
function Wait-Window([System.Diagnostics.Process]$Process) {
    $watch = [Diagnostics.Stopwatch]::StartNew()
    while (($window = [Workspace.Screen]::Find($Process.Id)) -eq [IntPtr]::Zero) {
        if ($watch.Elapsed.TotalSeconds -gt 60 -or $Process.HasExited) { throw 'The program shows no window' }
        Start-Sleep -Milliseconds 5
    }
    $window
}

# Keys and clicks go to that window only, as messages.
function Send-Message([IntPtr]$Window, [int]$Code, [int]$W, [int]$L) {
    if (-not [Workspace.Screen]::PostMessageW($Window, $Code, [IntPtr]$W, [IntPtr]$L)) { throw "The window did not take the message $Code" }
}

function Send-Letter([IntPtr]$Window, [char]$Letter) { Send-Message $Window 0x102 $Letter 1 }   # WM_CHAR

function Send-Key([IntPtr]$Window, [int]$Key) { Send-Message $Window 0x100 $Key 1 }   # WM_KEYDOWN

# A click into the words of the day, which then has the keys.
function Enter-Page([IntPtr]$Window) {
    $at = 250 -shl 16 -bor 400
    Send-Message $Window 7 0 0          # WM_SETFOCUS
    Send-Message $Window 0x200 0 $at    # WM_MOUSEMOVE
    Send-Message $Window 0x201 1 $at    # WM_LBUTTONDOWN
    Send-Message $Window 0x202 0 $at    # WM_LBUTTONUP
}
