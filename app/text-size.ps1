# The window follows the text size of Windows, at the start and while it is open, and a click still lands on the letter that was clicked (#1160; pkg/desktop/letters.blood). A page is clicked
# at 100 percent in a small window. Then the size is another one, the window larger by as much, and the same place is clicked: what is typed has to stand in the same place. Red when it does
# not, when the window grows by itself, when the line that one reads goes away, or when a maximised, a snapped or a full window is laid out for another size than it has. It changes a setting of Windows and opens a real window, so GitHub runs it; the setting is put back.
param([string]$Program = "$PSScriptRoot/../target/Workspace/workspace.exe", [string]$Pictures = '')
$ErrorActionPreference = 'Stop'
. "$PSScriptRoot/window.ps1"
Add-Type -Namespace Workspace -Name Sides -MemberDefinition @'
[StructLayout(LayoutKind.Sequential)] public struct Rect { public int Left, Top, Right, Bottom; }
[DllImport("user32.dll")] private static extern bool GetWindowRect(IntPtr window, out Rect rect);
[DllImport("user32.dll")] private static extern bool GetClientRect(IntPtr window, out Rect rect);
[DllImport("user32.dll")] public static extern bool SetWindowPos(IntPtr window, IntPtr after, int x, int y, int w, int h, uint how);
[DllImport("user32.dll")] public static extern bool PrintWindow(IntPtr window, IntPtr to, uint how);
[DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
[DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr window);
[DllImport("user32.dll")] public static extern bool IsWindowArranged(IntPtr window);
[DllImport("user32.dll")] private static extern void keybd_event(byte key, byte scan, uint how, UIntPtr more);
// The key of Windows and the arrow to the left, which snap the window in front to the left half.
public static void Snap() { foreach (var k in new[] { new[] { 0x5B, 1 }, new[] { 0x25, 1 }, new[] { 0x25, 3 }, new[] { 0x5B, 3 } }) { keybd_event((byte)k[0], 0, (uint)k[1], UIntPtr.Zero); System.Threading.Thread.Sleep(50); } }
public static string Of(IntPtr window) { Rect r; GetWindowRect(window, out r); return r.Left + " " + r.Top + " " + r.Right + " " + r.Bottom; }
public static int[] Inside(IntPtr window) { Rect r, i; GetWindowRect(window, out r); GetClientRect(window, out i); return new int[] { i.Right, i.Bottom, r.Right - r.Left - i.Right, r.Bottom - r.Top - i.Bottom }; }
'@

$key = 'HKCU:\Software\Microsoft\Accessibility'
function Set-TextSize([int]$Percent) {
    if (-not (Test-Path $key)) { $null = New-Item $key }
    Set-ItemProperty $key TextScaleFactor $Percent -Type DWord
}

# Windows itself reads the same number (UISettings). Only the older PowerShell can ask it.
function Get-TextSize {
    [int](powershell.exe -NoProfile -Command '$null = [Windows.UI.ViewManagement.UISettings, Windows.UI.ViewManagement, ContentType = WindowsRuntime]; [int](100 * [Windows.UI.ViewManagement.UISettings]::new().TextScaleFactor)')
}

function Save-Picture([IntPtr]$Window, [string]$As) {
    if (-not $Pictures) { return }
    Add-Type -AssemblyName System.Drawing
    $null = New-Item -ItemType Directory -Force $Pictures
    $room = [Workspace.Sides]::Inside($Window)
    $picture = [Drawing.Bitmap]::new($room[0], $room[1])
    $on = [Drawing.Graphics]::FromImage($picture)
    $to = $on.GetHdc()
    $null = [Workspace.Sides]::PrintWindow($Window, $to, 3)   # PW_CLIENTONLY, PW_RENDERFULLCONTENT
    $on.ReleaseHdc($to)
    $picture.Save((Join-Path $Pictures "$As.png"))
    $on.Dispose(); $picture.Dispose()
}

$name = "text-size-$PID"
$folder = Join-Path ([IO.Path]::GetTempPath()) $name
$null = New-Item -ItemType Directory "$folder/Today"
$file = "$folder/Today/$(Get-Day).md"
$page = (1..400 | ForEach-Object { "Line $_ with words that are long enough" }) -join "`n"
[IO.File]::WriteAllText($file, $page)
@{ window = [pscustomobject]@{ left = 10; top = 10; right = 650; bottom = 450; maximised = $false } } | ConvertTo-Json | Set-Content "$folder/settings.json"
$env:WORKSPACE_FOLDER = $folder
$before = (Get-ItemProperty $key -ErrorAction SilentlyContinue).TextScaleFactor

# Where the sign stands in the page, as soon as it does, or -1 when it is gone again. A disk can take seconds to keep it (#1179).
function Wait-Sign([IntPtr]$Window, [string]$Sign, [bool]$There) {
    $clock = [Diagnostics.Stopwatch]::StartNew()
    while ((($place = (Read-Shared $file).IndexOf($Sign)) -ge 0) -ne $There) {
        if ($clock.Elapsed.TotalSeconds -gt 60) { Save-Picture $Window 'the sign'; throw "The sign $Sign $(if ($There) { 'never came into' } else { 'never went out of' }) the file" }
        Start-Sleep -Milliseconds 100
    }
    $place
}

# `Behind`: the window does not hear that it has the keys, for another one is in front.
function Send-Press([IntPtr]$Window, [int]$At, [switch]$Behind) {
    if (-not $Behind) { Send-Message $Window 7 0 0 }   # WM_SETFOCUS
    Send-Message $Window 0x200 0 $At    # WM_MOUSEMOVE
    Send-Message $Window 0x201 1 $At    # WM_LBUTTONDOWN
    Send-Message $Window 0x202 0 $At    # WM_LBUTTONUP
    Start-Sleep 1
}

# Clicks a place as the program counts it, types a sign there, and tells where in the page it came.
function Find-Click([IntPtr]$Window, [string]$Sign, [double]$Letters, [int]$Down = 260, [switch]$Behind) {
    Send-Press $Window (Get-Point $Window 245 $Down $Letters) -Behind:$Behind    # in the page, which is narrow between the menu and the chat
    Send-Letter $Window $Sign
    $place = Wait-Sign $Window $Sign $true
    Send-Key $Window 8                  # Backspace
    $null = Wait-Sign $Window $Sign $false
    $place
}

# The chat is at the right edge of the window, as it is now: a click there does not come into the page. Before the sign is looked for, another one is typed in the page, and the file has that one.
function Test-Chat([IntPtr]$Window, [double]$Letters, [string]$When) {
    $null = Find-Click $Window '~' $Letters
    $was = Read-Shared $file
    $scale = [Workspace.Screen]::GetDpiForWindow($Window) / 96 * $Letters
    Send-Press $Window (Get-Point $Window ([Workspace.Sides]::Inside($Window)[0] / $scale - 60) 330 $Letters)
    Send-Letter $Window '^'
    $null = Find-Click $Window '~' $Letters
    if ((Read-Shared $file) -cne $was) { Save-Picture $Window "no chat, $When"; throw "${When}: where the chat has to be there is the page" }
}

# At the start, and then while it is open. 200 is more than the window can do, and gives 160.
$process = $null
$other = $null
try {
    Set-TextSize 100
    $process = Start-Process $Program -PassThru
    $window = Wait-Window $process
    Start-Sleep 3
    $want = Find-Click $window '~' 1.0
    $room = [Workspace.Sides]::Inside($window)
    Save-Picture $window '100'
    foreach ($percent in 150, 200, 100) {
        $letters = [Math]::Min($percent, 160) / 100
        $stood = [Workspace.Sides]::Of($window)
        Set-TextSize $percent
        if ((Get-TextSize) -ne $percent) { throw "Windows says $(Get-TextSize) and not $percent" }
        # Somebody comes back from the settings of Windows.
        Send-Message $window 8 0 0
        Send-Message $window 7 0 0
        Start-Sleep 2
        if (($now = [Workspace.Sides]::Of($window)) -ne $stood) { throw "At $percent percent the window went from $stood to $now" }
        Save-Picture $window "$percent in the same window"
        $null = [Workspace.Sides]::SetWindowPos($window, [IntPtr]::Zero, 0, 0, $room[0] * $letters + $room[2], $room[1] * $letters + $room[3], 6)   # SWP_NOMOVE, SWP_NOZORDER
        Start-Sleep 2
        if (($found = Find-Click $window '~' $letters) -ne $want) { throw "At $percent percent the click came to letter $found of the page, and at 100 to $want" }
        Save-Picture $window "$percent"
        "$percent percent: the same place is the same letter, $found"
    }
    # Mostly somebody moves the slider in the settings of Windows, and this window stands behind them.
    $other = Start-Process notepad.exe -PassThru
    $front = Wait-Window $other
    $null = [Workspace.Sides]::SetForegroundWindow($front)
    Start-Sleep 1
    if ([Workspace.Sides]::GetForegroundWindow() -ne $front) { throw 'The other window did not come to the front' }
    Set-TextSize 150
    Start-Sleep 2
    Save-Picture $window 'behind another window'
    $null = [Workspace.Sides]::SetWindowPos($window, [IntPtr]::Zero, 0, 0, $room[0] * 1.5 + $room[2], $room[1] * 1.5 + $room[3], 22)   # SWP_NOACTIVATE too
    Start-Sleep 2
    if (($found = Find-Click $window '~' 1.5 -Behind) -ne $want) { throw "Behind another window the click came to letter $found of the page at 150 percent, and at 100 to $want" }
    if ([Workspace.Sides]::GetForegroundWindow() -ne $front) { throw 'The other window was not in front any more' }
    "behind another window the same place is the same letter at 150 percent, $found"
    Stop-Program $other
    $other = $null
    Set-TextSize 100
    Send-Message $window 7 0 0
    Start-Sleep 2
    # Far down in the page, the uppermost line is still there when the letters grow. Those below it need more rows by then. As large as GitHub's screen allows, or there is no room for a page at 150.
    $null = [Workspace.Sides]::SetWindowPos($window, [IntPtr]::Zero, 0, 0, 1000, 700, 6)
    Start-Sleep 1
    foreach ($n in 1..6) { Send-Key $window 0x22; Start-Sleep -Milliseconds 200 }   # Page Down
    Start-Sleep 1
    function Get-Line([int]$Place) { $page.Substring(0, $Place).Split("`n").Count }
    $line = Get-Line (Find-Click $window '~' 1.0 14)
    if ($line -lt 20) { throw "The page was not turned, line $line is at the top" }
    Set-TextSize 150
    Send-Message $window 7 0 0
    Start-Sleep 2
    Save-Picture $window 'the line one reads'
    $now = Get-Line (Find-Click $window '~' 1.5 14)
    if ([Math]::Abs($now - $line) -gt 1) { throw "Line $line was at the top, and with larger letters it is line $now" }
    "line $line was at the top, and with larger letters it is line $now"
    Set-TextSize 100
    Send-Message $window 7 0 0
    Start-Sleep 2
    # Maximised, filling the screen by F11, and snapped to the left half, it stays as it is, and the page is laid out for the points that it has now. There and back.
    foreach ($how in 'snapped', 'maximised', 'full screen') {
        if ($how -eq 'maximised') { $null = [Workspace.Screen]::ShowWindow($window, 3) } elseif ($how -eq 'full screen') { Send-Key $window 0x7A } else {
            $null = [Workspace.Sides]::SetForegroundWindow($window)
            Start-Sleep 1
            [Workspace.Sides]::Snap()
            Start-Sleep 2
            if (-not [Workspace.Sides]::IsWindowArranged($window)) { throw 'The window could not be snapped' }
        }
        Start-Sleep 1
        $stood = [Workspace.Sides]::Of($window)
        foreach ($percent in 150, 100) {
            Set-TextSize $percent
            Send-Message $window 7 0 0
            Start-Sleep 2
            if (($now = [Workspace.Sides]::Of($window)) -ne $stood) { throw "$how at $percent percent, the window went from $stood to $now" }
            Save-Picture $window "$how $percent"
            # In the half of GitHub's small screen there is no room for a page at 150.
            if ($how -ne 'snapped') { Test-Chat $window ($percent / 100) "$how at $percent percent" }
            "$how at $percent percent: $now, arranged $([Workspace.Sides]::IsWindowArranged($window))"
        }
    }
    Set-TextSize 150
    Stop-Program $process
    # Started with larger letters, it stands where it stood.
    @{ window = [pscustomobject]@{ left = 10; top = 10; right = 810; bottom = 560; maximised = $false } } | ConvertTo-Json | Set-Content "$folder/settings.json"
    $process = Start-Process $Program -PassThru
    $window = Wait-Window $process
    Start-Sleep 3
    if (($now = [Workspace.Sides]::Of($window)) -ne '10 10 810 560') { throw "Started at 150 percent, the window stands at $now" }
    $room = [Workspace.Sides]::Inside($window)
    Save-Picture $window 'started at 150'
    'maximised and after a start with 150 percent the window is as large as before'
} finally {
    foreach ($open in $process, $other) { if ($open) { Stop-Program $open } }
    if ($null -eq $before) { Remove-ItemProperty $key TextScaleFactor -ErrorAction SilentlyContinue } else { Set-TextSize $before }
    # Only the folder that was made above.
    if ((Split-Path $folder -Leaf) -eq $name) { Remove-Trial $folder }
}
