# The keys and the mouse of a person, and pictures of the whole screen (#949, #1036). Used by ime.ps1 and word.ps1.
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
public static void Hold(ushort code, bool up) {
    var one = new Input[1];
    one[0].kind = 1; one[0].key.code = code; one[0].key.scan = (ushort)MapVirtualKeyW(code, 0); one[0].key.flags = up ? 2u : 0u;
    if (SendInput(1, one, 40) != 1) throw new Exception("Windows did not take the key: " + Marshal.GetLastWin32Error());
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


# With Ctrl (0x11) or Shift (0x10) held.
function Send-Chord([int[]]$Held, [int]$Key) {
    foreach ($h in $Held) { [Trial.Keys]::Hold($h, $false) }
    [Trial.Keys]::Press($Key)
    foreach ($h in $Held) { [Trial.Keys]::Hold($h, $true) }
    Start-Sleep -Milliseconds 500
}
# A click at a point of the screen.
function Send-Click([int]$X, [int]$Y) {
    $null = [Trial.Keys]::SetCursorPos($X, $Y); Start-Sleep -Milliseconds 150
    [Trial.Keys]::mouse_event(2, 0, 0, 0, [IntPtr]::Zero); Start-Sleep -Milliseconds 60
    [Trial.Keys]::mouse_event(4, 0, 0, 0, [IntPtr]::Zero); Start-Sleep -Milliseconds 500
}
