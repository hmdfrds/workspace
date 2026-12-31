# The Japanese input method of Windows, as somebody with a keyboard uses it (#949). It opens windows and presses real keys, so only on a machine of GitHub.
# First a plain text box of Windows: when "nihon" does not become Japanese there, the trial says nothing about the program.
param([Parameter(Mandatory)][string]$Program, [string]$Name = "program", [string]$Out = "$PWD/seen")
$ErrorActionPreference = 'Stop'
if (-not $env:GITHUB_ACTIONS) { throw 'Only on a machine of GitHub: it presses keys.' }
. "$PSScriptRoot/../app/window.ps1"
$Out = (New-Item -ItemType Directory -Force $Out).FullName
[Console]::OutputEncoding = [Text.Encoding]::UTF8

Add-Type -Namespace Trial -Name Keys -MemberDefinition @'
[StructLayout(LayoutKind.Sequential)] public struct Key { public ushort code, scan; public uint flags, time; public IntPtr extra; }
[StructLayout(LayoutKind.Explicit, Size = 40)] public struct Input { [FieldOffset(0)] public uint kind; [FieldOffset(8)] public Key key; }
[DllImport("user32.dll", SetLastError = true)] static extern uint SendInput(uint n, Input[] all, int size);
[DllImport("user32.dll")] static extern uint MapVirtualKeyW(uint code, uint how);
[DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr window);
[DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
[DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr window, IntPtr none);
[DllImport("user32.dll")] static extern IntPtr GetKeyboardLayout(uint thread);
[DllImport("imm32.dll")] static extern IntPtr ImmGetDefaultIMEWnd(IntPtr window);
[DllImport("user32.dll")] static extern IntPtr SendMessageTimeoutW(IntPtr window, uint code, IntPtr w, IntPtr l, uint how, uint ms, out IntPtr answer);
[DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
[DllImport("user32.dll")] public static extern bool SetCursorPos(int x, int y);
[DllImport("user32.dll")] public static extern void mouse_event(uint how, int x, int y, uint data, IntPtr extra);
public static void Press(ushort code) {
    ushort scan = (ushort)MapVirtualKeyW(code, 0);
    var all = new Input[2];
    all[0].kind = all[1].kind = 1;
    all[0].key.code = all[1].key.code = code;
    all[0].key.scan = all[1].key.scan = scan;
    all[1].key.flags = 2;
    if (SendInput(2, all, 40) != 2) throw new Exception("Windows did not take the key: " + Marshal.GetLastWin32Error());
}
public static string Layout(IntPtr window) { return ((long)GetKeyboardLayout(GetWindowThreadProcessId(window, IntPtr.Zero)) & 0xFFFFFFFF).ToString("x8"); }
// WM_IME_CONTROL: 5 asks whether it is on, 6 turns it on, 1 asks for the kind of letters, 2 sets it.
public static long Ask(IntPtr window, int what, int value) {
    IntPtr answer;
    SendMessageTimeoutW(ImmGetDefaultIMEWnd(window), 0x283, (IntPtr)what, (IntPtr)value, 2, 2000, out answer);
    return (long)answer;
}
'@
Add-Type -AssemblyName System.Windows.Forms, System.Drawing
$null = [Trial.Keys]::SetProcessDPIAware()

function Save-Screen([string]$Name) {
    $all = [Windows.Forms.SystemInformation]::VirtualScreen
    $picture = [Drawing.Bitmap]::new($all.Width, $all.Height)
    $draw = [Drawing.Graphics]::FromImage($picture)
    $draw.CopyFromScreen($all.Left, $all.Top, 0, 0, $picture.Size)
    $picture.Save("$Out/$Name.png"); $draw.Dispose(); $picture.Dispose()
}
function Get-State([IntPtr]$Window) {
    "in front: $([Trial.Keys]::GetForegroundWindow() -eq $Window), layout $([Trial.Keys]::Layout($Window)), on $([Trial.Keys]::Ask($Window, 5, 0)), letters 0x$('{0:x}' -f [Trial.Keys]::Ask($Window, 1, 0))"
}
function Set-Front([IntPtr]$Window) {
    foreach ($n in 1..20) { if ([Trial.Keys]::GetForegroundWindow() -eq $Window) { return }; [Trial.Keys]::Press(0x12); $null = [Trial.Keys]::SetForegroundWindow($Window); Start-Sleep -Milliseconds 200 }
    throw 'The window does not come to the front'
}
# Letters, "_" is the space bar and "!" is Enter.
function Send-Keys([string]$Keys, [int]$Gap = 120) {
    foreach ($k in $Keys.ToUpper().ToCharArray()) {
        [Trial.Keys]::Press($(if ($k -eq '_') { 0x20 } elseif ($k -eq '!') { 0x0D } else { [int]$k }))
        if ($Gap) { Start-Sleep -Milliseconds $Gap }
    }
}
# On, with the letters of Hiragana.
function Set-Japanese([IntPtr]$Window) { $null = [Trial.Keys]::Ask($Window, 6, 1); $null = [Trial.Keys]::Ask($Window, 2, 0x19); Start-Sleep -Milliseconds 300 }

if ($Name -eq 'before') {
"--- a plain text box"
$box = Start-Process powershell -PassThru -ArgumentList '-NoProfile', '-Command', @"
Add-Type -AssemblyName System.Windows.Forms; `$f = [Windows.Forms.Form]::new(); `$f.Text = 'box'; `$t = [Windows.Forms.TextBox]::new(); `$t.Multiline = `$true; `$t.Dock = 'Fill'; `$t.ImeMode = 'On'
`$t.add_TextChanged({ [IO.File]::WriteAllText('$Out/box.txt', `$t.Text) }); `$f.Controls.Add(`$t); `$f.TopMost = `$true; `$null = `$f.ShowDialog()
"@
$window = Wait-Window $box
Start-Sleep 3
Set-Front $window; Set-Japanese $window
Get-State $window
Send-Keys 'ka!'; Send-Keys 'nihon_!'
Start-Sleep 1
Save-Screen 'box'
$got = if (Test-Path "$Out/box.txt") { [IO.File]::ReadAllText("$Out/box.txt") } else { '' }
"the box has: $got"
Stop-Program $box
if ($got -ne 'か日本') { "THE TRIAL ITSELF IS NOT SOUND" }
}

"--- the program, $Name"
$folder = Join-Path ([IO.Path]::GetTempPath()) "ime-$PID"
$null = New-Item -ItemType Directory "$folder/Today", "$folder/Tasks"
$file = "$folder/Today/$(Get-Day).md"
[IO.File]::WriteAllText($file, '')
[IO.File]::WriteAllText("$folder/Tasks/20260601-120000.md", "# Order two trays`n")
@{ window = Get-Place } | ConvertTo-Json | Set-Content "$folder/settings.json"
$env:WORKSPACE_FOLDER = $folder
$ws = Join-Path (Split-Path $Program) 'ws.exe'
$process = Start-Process $Program -PassThru
try {
    $window = Wait-Window $process
    Start-Sleep 3
    Set-Front $window
    Enter-Page $window
    Start-Sleep 1
    $before = ''
    # What is new in the file of the day, with "/" for a new line.
    function Get-New {
        Start-Sleep 2
        $now = [IO.File]::ReadAllText($file).Replace("`r", '').TrimEnd("`n")
        $new = $now.Substring([Math]::Min($now.Length, $script:before.Length)).Replace("`n", '/')
        $script:before = $now
        $new
    }
    # The keys that a person has for it: "on" of Windows, Hiragana, Kanji, half and full width.
    $on = $false
    foreach ($key in 0x16, 0xF2, 0x19, 0xF3, 0xF4) {
        [Trial.Keys]::Press($key); Start-Sleep -Milliseconds 700
        Send-Keys 'ka!'; $new = Get-New
        "the key 0x$('{0:x}' -f $key), then ka and Enter: $new | $(Get-State $window)"
        Save-Screen "$Name-key-$('{0:x}' -f $key)"
        if ($new -like '*か*') { $on = $true; break }
        Send-Keys '!'; $null = Get-New
    }
    if (-not $on) { 'THE INPUT METHOD DOES NOT COME ON' }
    Send-Keys 'nihon_'; Start-Sleep 1; Save-Screen "$Name-choosing"; Send-Keys '!'; "the page, nihon, space and Enter (wanted: 日本): $(Get-New)"
    foreach ($gap in 120, 0, 120, 0) {
        Start-Sleep -Milliseconds 1500
        $said = & $ws show 'Tasks/20260601-120000.md'
        if ("$said" -notlike 'On the screen:*') { throw "Nothing covered the page: $said" }
        Start-Sleep -Milliseconds 700
        Save-Screen "$Name-covered-$gap"
        Send-Keys 'ka' $gap; Start-Sleep -Milliseconds 400; Save-Screen "$Name-typed-$gap"; Send-Keys '!'
        "Lead's page over it, ka and Enter, $gap ms between them (wanted: か): $(Get-New)"
        Send-Keys 'sushi!'; "and then sushi (wanted: すし): $(Get-New)"
    }
    # A page of Lead that is left by the person: the field has the keys again and the input method works on.
    Start-Sleep -Milliseconds 1500
    $said = & $ws show 'Tasks/20260601-120000.md'; Start-Sleep -Milliseconds 700
    [Trial.Keys]::Press(0x1B); Start-Sleep -Milliseconds 700; Save-Screen "$Name-escape"
    Send-Keys 'ka!'; "Escape over Lead's page, then ka and Enter (wanted: か): $(Get-New)"
    'the whole day:'
    [IO.File]::ReadAllText($file)
} finally { Stop-Program $process; Remove-Trial $folder }
