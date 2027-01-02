# The real mouse, a picture of the screen and a wait with an end, for whoever walks through the finished program. `$Out` is where the pictures go.
Add-Type -AssemblyName System.Drawing
Add-Type -Namespace Trial -Name Hand -MemberDefinition @'
public struct Sides { public int Left, Top, Right, Bottom; }
public struct Spot { public int X, Y; }
[DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr window, out Sides to);
[DllImport("user32.dll")] public static extern bool ClientToScreen(IntPtr window, ref Spot at);
[DllImport("user32.dll")] public static extern bool SetCursorPos(int x, int y);
[DllImport("user32.dll")] public static extern void mouse_event(uint how, int x, int y, uint data, UIntPtr more);
'@
function Save-Picture([IntPtr]$Window, [string]$Name) {
    $at = [Trial.Hand+Sides]::new()
    $null = [Trial.Hand]::GetWindowRect($Window, [ref]$at)
    $picture = [Drawing.Bitmap]::new($at.Right - $at.Left, $at.Bottom - $at.Top)
    $draw = [Drawing.Graphics]::FromImage($picture)
    $draw.CopyFromScreen($at.Left, $at.Top, 0, 0, $picture.Size)
    $draw.Dispose(); $picture.Save("$Out/$Name.png"); $picture.Dispose()
    "picture $Name"
}
function Press-At([IntPtr]$Window, [int]$X, [int]$Y) {
    $scale = [Workspace.Screen]::GetDpiForWindow($Window) / 96
    $at = [Trial.Hand+Spot]::new(); $at.X = [int]($X * $scale); $at.Y = [int]($Y * $scale)
    $null = [Trial.Hand]::ClientToScreen($Window, [ref]$at)
    $null = [Trial.Hand]::SetCursorPos($at.X, $at.Y); Start-Sleep -Milliseconds 200
    [Trial.Hand]::mouse_event(2, 0, 0, 0, [UIntPtr]::Zero); Start-Sleep -Milliseconds 80; [Trial.Hand]::mouse_event(4, 0, 0, 0, [UIntPtr]::Zero)
}
function Wait-For([string]$What, [scriptblock]$Is) {
    $clock = [Diagnostics.Stopwatch]::StartNew()
    while (-not (& $Is)) { if ($clock.Elapsed.TotalSeconds -gt 90) { throw "Not after 90 s: $What" }; Start-Sleep -Milliseconds 200 }
    '{0,6:n1} s  {1}' -f $clock.Elapsed.TotalSeconds, $What
}
