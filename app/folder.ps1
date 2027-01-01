# "Show in folder" chooses the file, also the first time after signing in (#1043; pkg/desktop/choose_win.c). Windows opens the folder then and says "done", and nothing is chosen in
# it. A machine of GitHub has never shown a folder before, so each run is a first time. Afterwards the window is closed while somebody still looks after it, at ten moments, and has to
# stay closed (#1071).
# Red when the file is not chosen, when there are two windows, or when a closed one comes back. It opens real windows, so GitHub runs it, before anything else opens a folder.
param([string]$Program = "$PSScriptRoot/../target/Workspace/workspace.exe", [int]$Most = 15)
$ErrorActionPreference = 'Stop'
. "$PSScriptRoot/window.ps1"

$name = "folder-$PID"
$top = Join-Path ([IO.Path]::GetTempPath()) $name
$folder, $shop = "$top/workspace", "$top/code/shop"
$null = New-Item -ItemType Directory $folder, "$shop/src"
git -C $shop init -q -b main
foreach ($tax in '0.2', '0.21') {
    [IO.File]::WriteAllText("$shop/src/orders.js", "export const VAT = $tax`n")
    [IO.File]::WriteAllText("$shop/src/ship.js", "export const DAYS = 3`n")
    git -C $shop add -A
    git -C $shop -c user.name=Ana -c user.email=ana@example.org commit -qm "The tax is $tax"
    if ($LASTEXITCODE -ne 0) { throw 'No project was made' }
}
@{ window = Get-Place; projects = @("$top/code") } | ConvertTo-Json | Set-Content "$folder/settings.json"
$env:WORKSPACE_FOLDER = $folder

$shell = New-Object -ComObject Shell.Application
function Get-Folder { @($shell.Windows() | Where-Object { $_.Document.Folder.Self.Path -like "*\$name\code\shop\src" }) }
function Send-Click([int]$X, [int]$Y) {
    $at = Get-Point $window $X $Y
    Send-Message $window 0x200 0 $at    # WM_MOUSEMOVE
    Send-Message $window 7 0 0          # WM_SETFOCUS
    Send-Message $window 0x201 1 $at    # WM_LBUTTONDOWN
    Send-Message $window 0x202 0 $at    # WM_LBUTTONUP
}

$process = Start-Process $Program -PassThru
try {
    $window = Wait-Window $process
    Start-Sleep 5
    # "Changes" in the menu, the newest change, and the folder behind the name of its file.
    Send-Click 65 156; Start-Sleep 5
    Send-Click 452 531; Start-Sleep 3
    foreach ($time in 'the first time', 'once more') {
        $clock = [Diagnostics.Stopwatch]::StartNew()
        Send-Click 459 218
        do {
            if ($clock.Elapsed.TotalSeconds -gt $Most) { throw "${time}: nothing is chosen after $Most s, in $(@(Get-Folder).Count) windows" }
            Start-Sleep -Milliseconds 100
            $chosen = @(Get-Folder | ForEach-Object { $_.Document.SelectedItems() } | ForEach-Object Name)
        } while (-not $chosen)
        if (@(Get-Folder).Count -ne 1 -or $chosen[0] -notlike 'orders*') { throw "${time}: $(@(Get-Folder).Count) windows, and chosen is '$chosen'" }
        '{0}: {1} is chosen after {2:n1} s' -f $time, $chosen[0], $clock.Elapsed.TotalSeconds
    }
    # Closed soon after it is there, and each time a little later: nobody opens it again. Somebody looks after it every 250 ms. Closed while Windows still
    # answers the click it says E_FAIL (7 of 561 times), the program tells it in a line, and that line moves what the next click aims at (#1093). A new folder comes about when Windows
    # answers: 200 of 200 that were closed 100 ms after they came opened again. One that was open already was refused within 0 to 250 ms after the click, so the first one waits 1 s.
    Start-Sleep 1
    Get-Folder | ForEach-Object { $_.Quit() }
    Start-Sleep 1
    foreach ($later in 0..9 | ForEach-Object { 100 + 30 * $_ }) {
        Send-Click 459 218
        $clock = [Diagnostics.Stopwatch]::StartNew()
        while (-not (Get-Folder)) { if ($clock.Elapsed.TotalSeconds -gt $Most) { throw "The folder did not come, before it was closed $later ms later" }; Start-Sleep -Milliseconds 20 }
        Start-Sleep -Milliseconds $later
        Get-Folder | ForEach-Object { $_.Quit() }
        Start-Sleep -Milliseconds 1500
        if (Get-Folder) { throw "A folder that was closed after $later ms came back" }
    }
    # As long as somebody looks after the last one.
    Start-Sleep 9
    if (Get-Folder) { throw 'A folder that was closed came back' }
    'closed ten times, 100 to 370 ms after it came: it stays closed'
} finally {
    Stop-Program $process
    Get-Folder | ForEach-Object { $_.Quit() }
    # Only the folder that was made above.
    if ((Split-Path $top -Leaf) -eq $name) { Remove-Trial $top }
}
