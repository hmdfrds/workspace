# What leaves the computer when a page of ours is opened (#1153): every packet of a real Windows, first without our program, then with it, then with one page opened, then with a second one.
param([string]$Program = "$PSScriptRoot/../../target/Workspace/workspace.exe", [string]$Out = "$PSScriptRoot/../../pictures")
$ErrorActionPreference = 'Stop'
. "$PSScriptRoot/../../app/window.ps1"
. "$PSScriptRoot/hands.ps1"
$null = New-Item -ItemType Directory -Force $Out
$ws = Join-Path (Split-Path $Program) 'ws.exe'
$top = Join-Path ([IO.Path]::GetTempPath()) "names-$PID"
$folder = "$top/workspace"
$null = New-Item -ItemType Directory "$top/code"
foreach ($name in 'first-made-up', 'second-made-up') {
    $null = New-Item -ItemType Directory "$folder/Custom/$name"
    [IO.File]::WriteAllText("$folder/Custom/$name/actions.ts", "export default { about: 'A page to look at', asks: { all: { about: 'All of them', run: () => ['one'] } } }`n")
    [IO.File]::WriteAllText("$folder/Custom/$name/page.html", "<!doctype html><h1>$name</h1><p></p><script>ws.live(async () => { document.querySelector('p').textContent = await ws.ask('all') })</script>")
}
$place = Get-Place; $place.right = 1480; $place.bottom = 930
@{ window = $place; projects = @("$top/code") } | ConvertTo-Json | Set-Content "$folder/settings.json"
function Get-EntryY([int]$Nr) { 8 + 31 * 8 + 42 + 31 * $Nr + 15 }
function Show-Wire([string]$What, [int]$Seconds, [scriptblock]$Do = {}) {
    $file = "$top/$([Guid]::NewGuid().ToString('n'))"
    Clear-DnsClientCache
    # The network card only, or each packet is there once for every layer it goes through.
    $null = pktmon start --capture --comp nics --pkt-size 0 --file-size 512 --file-name "$file.etl"
    if ($LASTEXITCODE -ne 0) { throw 'pktmon did not start' }
    try { . $Do; Start-Sleep $Seconds } finally { $null = pktmon stop }
    $null = pktmon etl2pcap "$file.etl" --out "$file.pcapng"
    "== $What, $Seconds s"
    python "$PSScriptRoot/wire.py" "$file.pcapng"
    if ($LASTEXITCODE -ne 0) { throw 'the packets cannot be read' }
}
# The record must hear a name that is asked for, or its silence says nothing.
Show-Wire 'the check: a name that we ask for ourselves' 3 { $null = Resolve-DnsName 'asked-by-us.example.org' -ErrorAction SilentlyContinue; $null = curl.exe -sS -o NUL https://example.com }
Show-Wire 'without our program' 60
$env:WORKSPACE_FOLDER = $folder
$script:process = $null
try {
    Show-Wire 'our program, no page' 60 {
        $script:process = Start-Process $Program -PassThru
        $script:window = Wait-Window $script:process
        [Workspace.Screen]::Press(0x12)    # Only who has just been pressed in may come to the front.
        Set-Front $script:window
        foreach ($name in 'first-made-up', 'second-made-up') { & $ws pages use $name 'To look at it' | Select-Object -First 1; if ($LASTEXITCODE -ne 0) { throw "use $name" } }
    }
    Show-Wire 'the first page is opened' 60 { Press-At $script:window 55 (Get-EntryY 0) }
    Save-Picture $script:window 'names-1'
    Show-Wire 'the second page is opened' 60 { Press-At $script:window 55 (Get-EntryY 1) }
    Save-Picture $script:window 'names-2'
} finally { if ($script:process) { Stop-Program $script:process } }
