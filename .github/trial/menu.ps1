# The pages in the menu of the finished program (#1352): pictures of both forms, one press that opens a page, one page taken out by a button and one by an agent, and what 30 pages with libraries cost while files change.
param([string]$Program = "$PSScriptRoot/../../target/Workspace/workspace.exe", [string]$Out = "$PSScriptRoot/../../pictures")
$ErrorActionPreference = 'Stop'
. "$PSScriptRoot/../../app/window.ps1"
. "$PSScriptRoot/hands.ps1"
$null = New-Item -ItemType Directory -Force $Out
$ws = Join-Path (Split-Path $Program) 'ws.exe'
$top = Join-Path ([IO.Path]::GetTempPath()) "menu-$PID"
$folder, $shop = "$top/workspace", "$top/code/shop"
$null = New-Item -ItemType Directory "$folder/Custom/branches", $shop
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
  icon: 'branch',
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

$others = [ordered]@{ guests = 'people', 'Who comes to the party'; numbers = 'chart', 'What the shop sold this week'; releases = 'release', 'What is in which release'; 'shop-server' = 'power', 'Starts and stops the shop' ; today = '', 'A page with the name of a place' }
foreach ($name in $others.Keys) {
    $null = New-Item -ItemType Directory "$folder/Custom/$name"
    $icon, $about = $others[$name]
    [IO.File]::WriteAllText("$folder/Custom/$name/actions.ts", "export default { about: '$about'$(if ($icon) { ", icon: '$icon'" }), asks: { all: { about: 'All of them', run: () => [] } } }`n")
    [IO.File]::WriteAllText("$folder/Custom/$name/page.html", "<!doctype html><h1>$about</h1>")
}
$place = Get-Place; $place.right = 1480; $place.bottom = 930
function Write-Settings([string]$Folder) { @{ window = $place; projects = @("$top/code") } | ConvertTo-Json | Set-Content "$Folder/settings.json" }
Write-Settings $folder
# Where the entries stand: eight places of 31 points under an edge of 8, then the heading of 42.
function Get-EntryY([int]$Nr) { 8 + 31 * 8 + 42 + 31 * $Nr + 15 }

# Which names this computer asks for, by the log of Windows itself: 3006 is asked by a program, 3010 went to a server of names. First 30 s without our program, then with it.
$log = [Diagnostics.Eventing.Reader.EventLogConfiguration]::new('Microsoft-Windows-DNS-Client/Operational'); $log.IsEnabled = $true; $log.MaximumSizeInBytes = 64MB; $log.SaveChanges()
function Show-Names([string]$What, [datetime]$Since) {
    "names, $What"
    Get-WinEvent -FilterHashtable @{ LogName = 'Microsoft-Windows-DNS-Client/Operational'; Id = 3006, 3010; StartTime = $Since } -ErrorAction SilentlyContinue |
        ForEach-Object { [pscustomobject]@{ Id = $_.Id; Name = $_.Properties[0].Value; By = if ($_.Id -eq 3006) { (Get-Process -Id $_.ProcessId -ErrorAction SilentlyContinue).Name } else { 'sent out' } } } |
        Group-Object Id, Name, By | ForEach-Object { "  $($_.Count) x $($_.Name)" }
}
$since = Get-Date; Start-Sleep 30; Show-Names 'before' $since
Clear-DnsClientCache; $since = Get-Date
$env:WORKSPACE_FOLDER = $folder
$process = Start-Process $Program -PassThru
try {
    $window = Wait-Window $process
    [Workspace.Screen]::Press(0x12)    # Only who has just been pressed in may come to the front.
    Set-Front $window
    Wait-For 'the project is known' { (& $ws projects 2>&1 | Out-String) -like '*shop*' }
    foreach ($name in @('branches') + $others.Keys) { & $ws pages use $name 'To see it in the menu' | Select-Object -First 1; if ($LASTEXITCODE -ne 0) { throw "use $name" } }
    Start-Sleep 2
    Save-Picture $window '1-wide'
    Press-At $window 55 (Get-EntryY 0)
    Start-Sleep 9
    Save-Picture $window '2-open'
    & $ws pages menu guests no
    Press-At $window 55 $(24 + 31 * 6)
    Start-Sleep 2
    Save-Picture $window '3-list'
    [Workspace.Screen]::Press(0x11, 0x10, 0x42)
    Start-Sleep 2
    Save-Picture $window '4-strip'
    [Workspace.Screen]::Press(0x11, 0x10, 0x42)
    (Get-ChildItem "$folder/Custom" -Recurse -Filter menu-entry.json).FullName.Replace($top, '')
    Show-Names 'with the program, and one page opened' $since
    Get-ItemProperty 'HKCU:/Software/Microsoft/Windows/CurrentVersion/Internet Settings' | Select-Object ProxyEnable, AutoDetect, AutoConfigURL | Format-List | Out-String
} finally { Stop-Program $process }

# Thirty pages, each with a library of 400 KB in it, against none: how long the start takes, and what the program works while a file changes each second.
$library = ('function a(b,c){return b+c};var x="text";' + "`n") * 10000
foreach ($many in 0, 30, 0, 30) {
    $here = "$top/many-$many-$([Guid]::NewGuid().ToString('n').Substring(0, 6))"
    $null = New-Item -ItemType Directory "$here/Custom", "$here/Wiki"
    Write-Settings $here
    if ($many) {
        $used = Get-Content -Raw "$folder/Custom/numbers/used.json" | ConvertFrom-Json
        $used.source = @($used.source) + @{ name = 'chart.min.js'; text = $library }
        $used.view.files = @($used.view.files) + @{ name = 'page.html?1.js'; text = $library }
        $text = ConvertTo-Json $used -Depth 20 -Compress
        foreach ($n in 1..$many) { $null = New-Item -ItemType Directory "$here/Custom/page-$n"; [IO.File]::WriteAllText("$here/Custom/page-$n/used.json", $text) }
        '{0:n0} KB in each of {1} pages' -f ($text.Length / 1KB), $many
    }
    $env:WORKSPACE_FOLDER = $here
    $clock = [Diagnostics.Stopwatch]::StartNew()
    $process = Start-Process $Program -PassThru
    try {
        $window = Wait-Window $process
        $there = $clock.Elapsed.TotalSeconds
        Start-Sleep 12
        $process.Refresh(); $was = $process.TotalProcessorTime.TotalMilliseconds
        foreach ($n in 1..20) { [IO.File]::WriteAllText("$here/Wiki/a.md", "# A`n`nLine $n"); Start-Sleep 1 }
        $process.Refresh(); $busy = $process.TotalProcessorTime.TotalMilliseconds - $was
        '{0,2} pages: the window after {1:n1} s, its whole start {2:n0} ms of a core, then {3:n1} ms for each second in which a file changes' -f $many, $there, $was, ($busy / 20)
        if ($many) { Save-Picture $window "5-$many-pages" }
    } finally { Stop-Program $process }
    # Once more, and now somebody types from the first moment, twenty letters in each second, while a file changes each second.
    $process = Start-Process $Program -PassThru
    try {
        $window = Wait-Window $process
        Enter-Page $window
        $said = foreach ($part in 'the first 6 s', '15 s after them') {
            [Workspace.Screen]::WatchPauses($window)
            foreach ($n in 1..$(if ($part -like 'the*') { 6 } else { 15 })) {
                [IO.File]::WriteAllText("$here/Wiki/a.md", "# A`n`nTyped, $part, $n")
                foreach ($l in 1..20) { Send-Letter $window 'x'; Start-Sleep -Milliseconds 50 }
            }
            '{0:n0} ms in {1}' -f [Workspace.Screen]::LongestPause(), $part
        }
        $day = "$here/Today/$(Get-Day).md"
        Wait-For 'the day has its file' { Test-Path $day }
        Wait-Page $day ('x' * 420)
        '{0,2} pages, somebody types: the longest pause of the window {1}; all 420 letters are there' -f $many, ($said -join ', ')
    } finally { Stop-Program $process }
}
if ((Split-Path $top -Leaf) -eq "menu-$PID") { Remove-Trial $top }
