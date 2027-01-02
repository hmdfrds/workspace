# The finished program with a page on the screen: pictures of it, and what its window takes meanwhile. Somebody presses in the menu, in the list and in the page with the real mouse.
param([string]$Program = "$PSScriptRoot/../../target/Workspace/workspace.exe", [string]$Out = "$PSScriptRoot/../../pictures")
$ErrorActionPreference = 'Stop'
. "$PSScriptRoot/../../app/window.ps1"
Add-Type -AssemblyName System.Drawing
Add-Type -Namespace Trial -Name Hand -MemberDefinition @'
public struct Sides { public int Left, Top, Right, Bottom; }
public struct Spot { public int X, Y; }
[DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr window, out Sides to);
[DllImport("user32.dll")] public static extern bool ClientToScreen(IntPtr window, ref Spot at);
[DllImport("user32.dll")] public static extern bool SetCursorPos(int x, int y);
[DllImport("user32.dll")] public static extern void mouse_event(uint how, int x, int y, uint data, UIntPtr more);
'@
$null = New-Item -ItemType Directory -Force $Out
$ws = Join-Path (Split-Path $Program) 'ws.exe'
$top = Join-Path ([IO.Path]::GetTempPath()) "shows-$PID"
$folder, $shop = "$top/workspace", "$top/code/shop"
$null = New-Item -ItemType Directory "$folder/Custom/branches", "$folder/Custom/guests", $shop
function Git-Shop { git -C $shop -c user.name=Ana -c user.email=ana@example.org @args; if ($LASTEXITCODE -ne 0) { throw "git $args" } }
git init -q -b main $shop
Set-Content "$shop/cart.js" 'export const VAT = 0.2'
Git-Shop add -A
Git-Shop commit -qm 'The tax'
foreach ($name in '12-sign-in', '31-late-cards', '40-vat-by-country') {
    Git-Shop checkout -qb $name
    Add-Content "$shop/cart.js" "// $name"
    Git-Shop commit -qam "Work on $name"
    Git-Shop checkout -q main
    Git-Shop merge -q --no-ff -m "Merge $name" $name
}
[IO.File]::WriteAllText("$folder/Custom/branches/actions.ts", @'
import { writeFileSync } from 'node:fs'
export default {
  about: 'Branches that are merged and can go',
  asks: {
    merged: {
      about: 'The branches that main has already',
      takes: { project: 'text' },
      async run({ project }, ws) {
        const r = await ws.run(['git', 'branch', '--merged', 'main', '--format=%(refname:short)|%(committerdate:short)'], { in: project })
        if (r.code !== 0) throw new Error(r.errors)
        return r.text.trim().split('\n').map(l => l.split('|')).filter(([name]) => name !== 'main').map(([name, day]) => ({ name, day }))
      },
    },
  },
  acts: {
    drawn: { about: 'Writes down where the page has its field and its button', takes: { at: 'text' }, run({ at }, ws) { writeFileSync(ws.here + '/drawn.json', at) } },
    delete: {
      about: 'Deletes a branch that is merged',
      takes: { project: 'text', name: 'text', why: 'text?' },
      async run({ project, name, why }, ws) {
        const r = await ws.run(['git', 'branch', '-d', name], { in: project })
        if (r.code !== 0) throw new Error(r.errors)
        return 'Deleted ' + name + (why ? ': ' + why : '')
      },
    },
  },
}
'@)
[IO.File]::WriteAllText("$folder/Custom/branches/page.html", @'
<!doctype html>
<h1>Merged branches of shop</h1>
<p><small>main has all of their work. What is deleted here is still in the history.</small></p>
<table><thead><tr><th>Branch</th><th>Last commit</th><th>Why it goes</th><th></th></tr></thead><tbody></tbody></table>
<p id="none" hidden>Nothing to clean up.</p>
<script>
let told = ''
const spot = e => { const r = e.getBoundingClientRect(); return [Math.round(r.x + 20), Math.round(r.y + r.height / 2)] }
const tell = () => {
  const row = document.querySelector('tbody tr'), at = JSON.stringify({ rows: document.querySelectorAll('tbody tr').length, field: spot(row.querySelector('input')), button: spot(row.querySelector('button')), typed: row.querySelector('input').value })
  if (at !== told) { told = at; return ws.do('drawn', { at }) }
}
addEventListener('input', tell)
ws.live(async () => {
  const all = await ws.ask('merged', { project: 'shop' })
  document.querySelector('#none').hidden = all.length > 0
  document.querySelector('tbody').replaceChildren(...all.map(b => {
    const row = document.createElement('tr'), field = document.createElement('input'), button = document.createElement('button')
    field.name = 'why-' + b.name; field.placeholder = 'optional'; button.textContent = 'Delete'
    button.onclick = () => ws.do('delete', { project: 'shop', name: b.name, why: field.value })
    for (const part of [b.name, b.day, field, button]) { const cell = document.createElement('td'); cell.append(part); row.append(cell) }
    return row
  }))
  await new Promise(r => setTimeout(r))
  await tell()
})
</script>
'@)
[IO.File]::WriteAllText("$folder/Custom/guests/actions.ts", "export default { about: 'Who comes to the party', asks: { all: { about: 'All of them', run: async (_, ws) => (await ws.read()).who ?? [] } } }`n")
$place = Get-Place; $place.right = 1480; $place.bottom = 930
@{ window = $place; projects = @("$top/code") } | ConvertTo-Json | Set-Content "$folder/settings.json"
$env:WORKSPACE_FOLDER = $folder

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

function Get-Browser { @(Get-CimInstance Win32_Process -Filter "Name = 'msedgewebview2.exe'") }
if ((Get-Browser).Count -ne 0) { throw 'A browser part that is not ours runs here already, so nothing could be counted' }
$process = Start-Process $Program -PassThru
try {
    $window = Wait-Window $process
    [Workspace.Screen]::Press(0x12)    # Only who has just been pressed in may come to the front.
    Set-Front $window
    Wait-For 'the project is known' { (& $ws projects 2>&1 | Out-String) -like '*shop*' }
    & $ws pages use branches 'Old branches pile up'
    if ($LASTEXITCODE -ne 0) { throw 'use' }
    & $ws pages ask branches merged project=shop
    Press-At $window 55 $(24 + 31 * 6)
    Start-Sleep 2
    Save-Picture $window '1-list'
    Press-At $window 600 128
    Start-Sleep -Milliseconds 300
    Save-Picture $window '2-opens'
    # The page says where its parts are. It begins right of the menu and below its line, in the client area of the window.
    $left, $top_ = 209, 44
    function Get-Drawn { if (Test-Path "$folder/Custom/branches/drawn.json") { try { Get-Content -Raw "$folder/Custom/branches/drawn.json" | ConvertFrom-Json } catch { } } }
    Wait-For 'the page is drawn, the first one since Windows started' { (Get-Drawn).rows -eq 3 }
    Start-Sleep 1
    Save-Picture $window '3-page'
    [Workspace.Screen]::WatchPauses($window)
    $at = Get-Drawn
    Press-At $window ($left + $at.field[0]) ($top_ + $at.field[1])
    Start-Sleep 1
    foreach ($key in 0x44, 0x4F, 0x4E, 0x45) { [Workspace.Screen]::Press($key) }
    Wait-For 'the word is in the field' { (Get-Drawn).typed -eq 'done' }
    Save-Picture $window '4-typed'
    Press-At $window ($left + $at.button[0]) ($top_ + $at.button[1])
    Wait-For 'the branch is gone, and the page shows it' { (Get-Drawn).rows -eq 2 }
    Start-Sleep 1
    Save-Picture $window '5-deleted'
    # Elsewhere and back: now the browser part is known to Windows.
    Press-At $window 55 24
    Wait-For 'the browser is gone' { (Get-Browser).Count -eq 0 }
    Remove-Item "$folder/Custom/branches/drawn.json"
    Press-At $window 55 $(24 + 31 * 6)
    Wait-For 'the page is drawn again' { (Get-Drawn).rows -eq 2 }
    '{0:n0} ms  the longest pause of the window meanwhile' -f [Workspace.Screen]::LongestPause()
    & $ws pages about branches
    git -C $shop branch
    if (@(git -C $shop branch).Count -ne 3) { throw 'Not one branch was deleted' }
    # What a page costs, as long as it is there: memory of its own, added up, and the processor at rest.
    function Add-Up($All) { $sum = 0.0; foreach ($one in $All) { $sum += $one.PrivatePageCount / 1MB }; $sum }
    function Add-Time($All) { $sum = 0.0; foreach ($one in $All) { $sum += ($one.KernelModeTime + $one.UserModeTime) / 1e7 }; $sum }
    Start-Sleep 5
    $first = Get-Browser; Start-Sleep 20; $second = Get-Browser
    '{0,6:n0} MB in {1} processes of the browser, and {2:n2} % of one core at rest' -f (Add-Up $second), $second.Count, (5 * ((Add-Time $second) - (Add-Time $first)))
    '{0,6:n0} MB in the program' -f (Add-Up (Get-CimInstance Win32_Process -Filter "ProcessId = $($process.Id)"))
    if ($second.Count -eq 0) { throw 'No browser was counted, so nothing is known' }
    # Today: the page goes, and the whole browser with it.
    Press-At $window 55 24
    Wait-For 'the browser is gone' { (Get-Browser).Count -eq 0 }
    Save-Picture $window '6-today'
} finally {
    Stop-Program $process
    if ((Split-Path $top -Leaf) -eq "shows-$PID") { Remove-Trial $top }
}
