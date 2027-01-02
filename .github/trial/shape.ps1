# The shape of the mouse over the built program, asked of Windows (GetCursorInfo) while the real mouse lies on a button, on a field, on a page and on an empty place (#1347).
# Blood's own loop sets the shape by itself since 0.0.29 (pkg/ui/window/run.blood:89), and ours has to keep the one it sets (app/main.blood). So each place is asked at once, after two
# seconds of rest, and after the window was drawn again. Red when a place has another shape than it should. Only on a machine where nobody sits: it moves the mouse.
param([Parameter(Mandatory)][string]$Program, [Parameter(Mandatory)][string]$Out)
$ErrorActionPreference = 'Stop'
if (-not $env:GITHUB_ACTIONS) { throw 'Only on a machine of GitHub: it moves the mouse.' }
. "$PSScriptRoot/../../app/window.ps1"
Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes
Add-Type -Namespace Trial -Name Mouse -MemberDefinition @'
[StructLayout(LayoutKind.Sequential)] public struct Info { public int Size, Flags; public IntPtr Shape; public int X, Y; }
[DllImport("user32.dll")] static extern bool GetCursorInfo(ref Info i);
[DllImport("user32.dll")] static extern IntPtr LoadCursorW(IntPtr none, IntPtr id);
[DllImport("user32.dll")] public static extern bool SetCursorPos(int x, int y);
[DllImport("user32.dll")] public static extern void mouse_event(uint how, int x, int y, uint data, UIntPtr more);
[DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
[DllImport("user32.dll")] public static extern bool SetWindowPos(IntPtr window, IntPtr after, int x, int y, int w, int h, uint how);
public static string Shape() {
    Info i = new Info(); i.Size = Marshal.SizeOf(typeof(Info));
    if (!GetCursorInfo(ref i)) return "Windows does not say";
    if ((i.Flags & 1) == 0) return "hidden";
    foreach (var one in new[] { new { Id = 32512, Name = "arrow" }, new { Id = 32513, Name = "beam" }, new { Id = 32649, Name = "hand" }, new { Id = 32644, Name = "size we" }, new { Id = 32645, Name = "size ns" }, new { Id = 32514, Name = "wait" } })
        if (LoadCursorW(IntPtr.Zero, (IntPtr)one.Id) == i.Shape) return one.Name;
    return "another one";
}
'@
$null = [Trial.Mouse]::SetProcessDPIAware()
function Move-Mouse([int]$X, [int]$Y) {
    $null = [Trial.Mouse]::SetCursorPos($X - 2, $Y); Start-Sleep -Milliseconds 60
    [Trial.Mouse]::mouse_event(1, 2, 0, 0, [UIntPtr]::Zero); Start-Sleep -Milliseconds 400
}
function Get-Parts([IntPtr]$Window) {
    $root = [Windows.Automation.AutomationElement]::FromHandle($Window)
    $root.FindAll([Windows.Automation.TreeScope]::Descendants, [Windows.Automation.Condition]::TrueCondition) | ForEach-Object { $_.Current } | Where-Object { $_.BoundingRectangle.Width -gt 0 }
}
function Find-Part([IntPtr]$Window, [string]$Name, [string]$Kind) {
    $clock = [Diagnostics.Stopwatch]::StartNew()
    while ($true) {
        $all = @(Get-Parts $Window)
        $one = $all | Where-Object { $_.Name -like $Name -and $_.ControlType.ProgrammaticName -eq "ControlType.$Kind" } | Select-Object -First 1
        if ($one) { return $one.BoundingRectangle }
        if ($clock.Elapsed.TotalSeconds -gt 20) { throw "No $Kind '$Name'. There is: $(($all | ForEach-Object { "$($_.ControlType.ProgrammaticName -replace '.*\.') '$($_.Name)'" }) -join ', ')" }
        Start-Sleep -Milliseconds 300
    }
}
$bad = 0
function Test-Shape([IntPtr]$Window, [string]$What, [int]$X, [int]$Y, [string]$Want) {
    Move-Mouse $X $Y
    $now = [Trial.Mouse]::Shape()
    Start-Sleep 2
    $rest = [Trial.Mouse]::Shape()
    # A little higher and back: the window lays out and draws all anew under a mouse that lies still. (To take the front away is another thing: then the arrow is right until the mouse moves, with both.)
    foreach ($more in 24, 0) { $null = [Trial.Mouse]::SetWindowPos($Window, [IntPtr]::Zero, 0, 0, 900, 660 + $more, 0x16); Start-Sleep -Milliseconds 500 }
    $drawn = [Trial.Mouse]::Shape()
    $well = $now -eq $Want -and $rest -eq $Want -and $drawn -eq $Want
    if (-not $well) { $script:bad++ }
    '{0,-34} wanted {1,-6} at once {2,-6} after 2 s {3,-6} drawn again {4,-6} {5}' -f $What, $Want, $now, $rest, $drawn, $(if ($well) { 'ok' } else { 'WRONG' })
}
function Save-Screen([string]$Name) {
    Add-Type -AssemblyName System.Windows.Forms, System.Drawing
    $b = [Windows.Forms.Screen]::PrimaryScreen.Bounds
    $p = [Drawing.Bitmap]::new($b.Width, $b.Height); $g = [Drawing.Graphics]::FromImage($p); $g.CopyFromScreen(0, 0, 0, 0, $b.Size); $p.Save("$Out/$Name.png"); $g.Dispose(); $p.Dispose()
}
$null = New-Item -ItemType Directory -Force $Out
$Out = (Resolve-Path $Out).Path
$folder = Join-Path ([IO.Path]::GetTempPath()) "shape-$PID"
$null = New-Item -ItemType Directory "$folder/Today", "$folder/Tasks"
[IO.File]::WriteAllText("$folder/Today/$(Get-Day).md", ("Plain words about the shop and how it is paid`n" * 6))
[IO.File]::WriteAllText("$folder/Tasks/20260601-100001.md", "# Task 1`n")
@{ window = Get-Place } | ConvertTo-Json | Set-Content "$folder/settings.json"
$env:WORKSPACE_FOLDER = $folder
$process = Start-Process $Program -PassThru
try {
    $window = Wait-Window $process
    Start-Sleep 3
    Set-Front $window
    Get-Content (Join-Path (Split-Path $Program) 'version.txt')
    $r = Find-Part $window 'Tasks*' 'Button'
    Test-Shape $window 'the button Tasks in the menu' ($r.X + $r.Width / 2) ($r.Y + $r.Height / 2) 'hand'
    # The largest gap between two buttons of the menu.
    $menu = @(Get-Parts $window | Where-Object { $_.ControlType.ProgrammaticName -eq 'ControlType.Button' -and $_.BoundingRectangle.Left -lt $r.Right -and $_.BoundingRectangle.Right -gt $r.Left -and $_.BoundingRectangle.Top -ge $r.Top } | ForEach-Object { $_.BoundingRectangle } | Sort-Object Top)
    $gap = 0
    foreach ($n in 1..($menu.Count - 1)) { $one = $menu[$n].Top - $menu[$n - 1].Bottom; if ($one -gt $gap) { $gap = $one; $at = $menu[$n - 1].Bottom + $one / 2 } }
    "the gap is $gap high"
    Test-Shape $window 'an empty place in the menu' ($r.X + $r.Width / 2) $at 'arrow'
    $inside = [Workspace.Screen]::GetDpiForWindow($window) / 96
    Test-Shape $window 'the words of the page' (40 + 300 * $inside) (30 + 260 * $inside) 'beam'
    Move-Mouse ($r.X + $r.Width / 2) ($r.Y + $r.Height / 2)
    [Trial.Mouse]::mouse_event(2, 0, 0, 0, [UIntPtr]::Zero); Start-Sleep -Milliseconds 60; [Trial.Mouse]::mouse_event(4, 0, 0, 0, [UIntPtr]::Zero)
    Start-Sleep 2
    $f = Find-Part $window '*' 'Edit'
    Test-Shape $window 'the field of a new task' ($f.X + $f.Width / 2) ($f.Y + $f.Height / 2) 'beam'
    Save-Screen 'field'
    # Words are pulled out of the field with the button down: beside it, below it, and over a button of the menu.
    foreach ($to in @(('beside the field', ($f.Right + 30), ($f.Y + $f.Height / 2)), ('below the field', ($f.X + $f.Width / 2), ($f.Bottom + 60)), ('over the button Tasks', ($r.X + $r.Width / 2), ($r.Y + $r.Height / 2)))) {
        Move-Mouse ($f.X + 20) ($f.Y + $f.Height / 2)
        [Trial.Mouse]::mouse_event(2, 0, 0, 0, [UIntPtr]::Zero); Start-Sleep -Milliseconds 100
        foreach ($part in 1..8) { $null = [Trial.Mouse]::SetCursorPos([int]($f.X + 20 + ($to[1] - $f.X - 20) * $part / 8), [int]($f.Y + $f.Height / 2 + ($to[2] - $f.Y - $f.Height / 2) * $part / 8)); Start-Sleep -Milliseconds 40 }
        Move-Mouse $to[1] $to[2]
        $held = [Trial.Mouse]::Shape()
        [Trial.Mouse]::mouse_event(4, 0, 0, 0, [UIntPtr]::Zero); Start-Sleep -Milliseconds 400
        $null = [Trial.Mouse]::SetCursorPos([int]$to[1] + 1, [int]$to[2]); Start-Sleep -Milliseconds 400
        if ($held -ne 'beam') { $bad++ }
        '{0,-34} wanted beam   while it is pulled {1,-6} and let go {2,-6} {3}' -f "pulled $($to[0])", $held, [Trial.Mouse]::Shape(), $(if ($held -eq 'beam') { 'ok' } else { 'WRONG' })
    }
    Test-Shape $window 'the button Tasks, in Tasks' ($r.X + $r.Width / 2) ($r.Y + $r.Height / 2) 'hand'
    Save-Screen 'button'
} finally {
    Stop-Program $process
    if ((Split-Path $folder -Leaf) -eq "shape-$PID") { Remove-Trial $folder }
}
if ($bad) { throw "$bad places have another shape" }
