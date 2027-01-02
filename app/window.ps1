# What the scripts that measure the built program share: its window, the place they give it, and the page it opens with, and how much a thread has worked
# (`git grep window.ps1` names them).
# The input indicator can be a visible window of this process too (#692).
# Exactly one visible, unminimised window must have a maximise button.
Add-Type -Namespace Workspace -Name Screen -MemberDefinition @'
private delegate bool Visit(IntPtr window, IntPtr data);
[DllImport("user32.dll")] private static extern bool EnumWindows(Visit visit, IntPtr data);
[DllImport("user32.dll")] private static extern uint GetWindowThreadProcessId(IntPtr window, out uint process);
[DllImport("user32.dll")] private static extern bool IsIconic(IntPtr window);
[DllImport("user32.dll")] private static extern int GetWindowLongW(IntPtr window, int index);
[DllImport("user32.dll")] public static extern uint GetDpiForWindow(IntPtr window);
[DllImport("user32.dll")] public static extern bool ShowWindow(IntPtr window, int how);
[DllImport("user32.dll")] public static extern bool PostMessageW(IntPtr window, uint code, IntPtr w, IntPtr l);
[DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
[DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr window);
[DllImport("user32.dll")] private static extern void keybd_event(byte key, byte scan, uint how, UIntPtr more);
[DllImport("user32.dll")] private static extern IntPtr SendMessageTimeoutW(IntPtr window, uint code, IntPtr w, IntPtr l, uint how, uint most, out IntPtr result);

// Real keys, held together, for the window in front: a message says nothing of Ctrl or of the key of Windows. Only on a machine where nobody sits.
public static void Press(params byte[] keys) {
    for (int n = 0; n < keys.Length; n++) { keybd_event(keys[n], 0, 1, UIntPtr.Zero); System.Threading.Thread.Sleep(50); }
    for (int n = keys.Length - 1; n >= 0; n--) { keybd_event(keys[n], 0, 3, UIntPtr.Zero); System.Threading.Thread.Sleep(50); }
}

// The longest time in ms that the window did not answer between WatchPauses and LongestPause. A thread of its own asks, so nothing that is begun meanwhile is missed. WM_NULL does nothing, and its
// answer comes when the thread of the window is free.
private static System.Threading.Thread watcher;
private static volatile bool watching;
private static double longest;
public static void WatchPauses(IntPtr window) {
    longest = 0;
    watching = true;
    watcher = new System.Threading.Thread(() => {
        while (watching) {
            IntPtr result;
            var one = System.Diagnostics.Stopwatch.StartNew();
            SendMessageTimeoutW(window, 0, IntPtr.Zero, IntPtr.Zero, 0, 10000, out result);
            longest = System.Math.Max(longest, one.Elapsed.TotalMilliseconds);
            System.Threading.Thread.Sleep(1);
        }
    });
    watcher.IsBackground = true;
    watcher.Start();
}
public static double LongestPause() { watching = false; watcher.Join(); return longest; }

public static IntPtr Find(uint process) {
    // Its own bit and not IsWindowVisible, which says no to every window on a desktop that nobody sees.
    const int GWL_STYLE = -16, WS_SHOWN = 0x10010000;   // WS_VISIBLE, WS_MAXIMIZEBOX
    IntPtr found = IntPtr.Zero;
    bool one = EnumWindows(delegate(IntPtr window, IntPtr data) {
        uint pid;
        GetWindowThreadProcessId(window, out pid);
        if (pid != process || IsIconic(window) || (GetWindowLongW(window, GWL_STYLE) & WS_SHOWN) != WS_SHOWN) return true;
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

function Get-Day { (Get-Date).ToString('yyyy-MM-dd') }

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

# Brings a window to the front, where real keys go.
function Set-Front([IntPtr]$Window) {
    $null = [Workspace.Screen]::SetForegroundWindow($Window)
    Start-Sleep 1
    if ([Workspace.Screen]::GetForegroundWindow() -ne $Window) { throw 'The window did not come to the front' }
}

# Where the messages of the mouse are, for a place as the program counts it: on a screen with larger letters that is another point, and with a larger text size (text-size.ps1) too.
function Get-Point([IntPtr]$Window, [int]$X, [int]$Y, [double]$Letters = 1.0) {
    $scale = [Workspace.Screen]::GetDpiForWindow($Window) / 96 * $Letters
    ([int]($Y * $scale) -shl 16) -bor [int]($X * $scale)
}

# The left margin of Today, between the menu and the words. A click
# among the words can hit a link or a tag while the first page appears.
function Get-Margin([IntPtr]$Window) { Get-Point $Window 216 250 }

# A click there gives the page the keys.
function Enter-Page([IntPtr]$Window) {
    $at = Get-Margin $Window
    Send-Message $Window 7 0 0          # WM_SETFOCUS
    Send-Message $Window 0x200 0 $at    # WM_MOUSEMOVE
    Send-Message $Window 0x201 1 $at    # WM_LBUTTONDOWN
    Send-Message $Window 0x202 0 $at    # WM_LBUTTONUP
}

# A file as it is now, read so that the program can put a new one in its place meanwhile: an ordinary reading refuses that, and is refused itself while the program does it.
function Open-Shared([string]$File) { [IO.StreamReader]::new([IO.FileStream]::new($File, 'Open', 'Read', 'ReadWrite, Delete')) }
function Read-Shared([string]$File) {
    $reader = Open-Shared $File
    try { $reader.ReadToEnd() } finally { $reader.Dispose() }
}

# A page without the way that its lines end.
function Read-Page([string]$File) { (Read-Shared $File).Replace("`r", '').TrimEnd("`n") }

# Waits until exactly these words are in the file, and gives back after how many seconds they were. After 60 s it is a fault, and it says from which letter on the file is another one:
# a slow disk is late, and only a letter that never comes is lost (#1179). The page is read only when its file is a new one, for the long one has 10,000 lines. Tried by late.ps1.
function Wait-Page([string]$File, [string]$Typed, [double]$Most = 60) {
    $clock = [Diagnostics.Stopwatch]::StartNew()
    $last = $null
    $there = ''
    while ($true) {
        $state = Get-Item -LiteralPath $File
        $now = "$($state.Length) $($state.LastWriteTimeUtc.Ticks)"
        if ($now -ne $last) {
            $there = Read-Page $File
            $last = $now
            if ($there -ceq $Typed) { return $clock.Elapsed.TotalSeconds }
        }
        if ($clock.Elapsed.TotalSeconds -gt $Most) { break }
        Start-Sleep -Milliseconds 20
    }
    # What both begin and end with says nothing. With more than one loss all between the first and the last one is left, so only its beginning is told.
    $both = [Math]::Min($there.Length, $Typed.Length)
    $a = 0
    while ($a -lt $both -and $there[$a] -ceq $Typed[$a]) { $a++ }
    $z = 0
    while ($z -lt $both - $a -and $there[$there.Length - 1 - $z] -ceq $Typed[$Typed.Length - 1 - $z]) { $z++ }
    $parts = foreach ($text in $Typed, $there) {
        $part = $text.Substring($a, $text.Length - $a - $z)
        if ($part.Length -gt 20) { $part.Substring(0, 20) + '...' } else { $part }
    }
    throw ("After {0} s the page has other letters than were typed: {1} of {2}. The first other one is number {3}. Typed from there: '{4}'. In the file: '{5}'." -f $Most, $there.Length,
        $Typed.Length, ($a + 1), $parts[0], $parts[1])
}

# What a thread has worked, exactly: the times of Windows go in steps of 15.6 ms. And a fixed piece of work, the yardstick: GitHub gives six kinds of processors, on which
# the same program needs up to twice as long (#837). It does what laying out a page does, it walks through 10,000 lines and their words and keeps something of each.
Add-Type -Namespace Workspace -Name Work -UsingNamespace System.Collections.Generic, System.Linq -MemberDefinition @'
[DllImport("kernel32.dll")] private static extern IntPtr OpenThread(uint access, bool inherit, uint id);
[DllImport("kernel32.dll")] private static extern bool QueryThreadCycleTime(IntPtr thread, out ulong cycles);
[DllImport("kernel32.dll")] private static extern IntPtr GetCurrentThread();

public static IntPtr Open(uint id) {
    const uint THREAD_QUERY_INFORMATION = 0x40;
    return OpenThread(THREAD_QUERY_INFORMATION, false, id);
}

public static double Of(IntPtr thread) {
    ulong cycles;
    if (!QueryThreadCycleTime(thread, out cycles)) throw new Exception("Windows does not say what the thread has worked");
    return cycles;
}

private static int Walk(string text) {
    int all = 0;
    var seen = new Dictionary<string, int>();
    foreach (string line in text.Split('\n')) {
        foreach (string word in line.Split(' ')) { int n; seen.TryGetValue(word, out n); seen[word] = n + 1; all += word.Length; }
        all += new List<char>(line).Count;
    }
    return all;
}

public static double Yardstick(string text) {
    // Until .NET has made its quickest code of it.
    for (int n = 0; n < 30; n++) Walk(text);
    var all = new List<double>();
    for (int n = 0; n < 60; n++) { double from = Of(GetCurrentThread()); Walk(text); all.Add(Of(GetCurrentThread()) - from); }
    return all.OrderBy(x => x).ElementAt(30);
}
'@

# The first thread of the program is that of its window.
function Open-WindowThread([System.Diagnostics.Process]$Process) {
    $Process.Refresh()
    [Workspace.Work]::Open(($Process.Threads | Sort-Object StartTime | Select-Object -First 1).Id)
}

$words = 'plain words about the shop and how it is paid', 'a line with **bold** words and `code` in it', 'see [the page](../Wiki/a.md) for the #shop', '- [ ] a box that is still open'
function New-Page([int]$Lines) { ((0..($Lines - 1) | ForEach-Object { $words[$_ % 4] }) -join "`n") + "`n" }

# With what it started: a git that still writes into the folder of the trial keeps that from being cleared.
function Stop-Program([System.Diagnostics.Process]$Process) {
    if (-not $Process.HasExited) { $Process.Kill($true); $Process.WaitForExit() }
}

# Clears the folder of a trial. A program that was ended is gone at once, but a git that it had started can hold a file for a moment longer: seen on GitHub with a pack of the
# history, 1 January 2027. So it is tried again, and after 20 s it is a fault.
function Remove-Trial([string]$Folder) {
    $clock = [Diagnostics.Stopwatch]::StartNew()
    while (Test-Path -LiteralPath $Folder) {
        # Git makes its files read-only.
        try { Remove-Item -Recurse -Force -LiteralPath $Folder -ErrorAction Stop } catch { if ($clock.Elapsed.TotalSeconds -gt 20) { throw }; Start-Sleep -Milliseconds 100 }
    }
}
