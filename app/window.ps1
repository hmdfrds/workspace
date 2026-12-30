# What the scripts that measure the built program share: its window, the place they give it, and the page it opens with (quiet.ps1, quick.ps1).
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
