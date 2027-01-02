# On a computer with one processor core everything is answered too (#964; `step_aside`, app/crew.blood). The program is started anew each time and gets one core, and then
# `ws` asks for what the workers have to find out. Without the repair about half of the starts hang for 20 or 30 s, so eight starts miss it in one of 250 runs.
# Two more starts take a folder only after the small waiting window appears (#1197). One lock is busy, and one file cannot be deleted.
# Red when a call has no answer or takes longer than $Most. It opens a real window, so GitHub runs it.
param([string]$Program = "$PSScriptRoot/../target/Workspace/workspace.exe", [int]$Starts = 8, [int]$Most = 10)
$ErrorActionPreference = 'Stop'
. "$PSScriptRoot/window.ps1"

$ws = Join-Path (Split-Path $Program) 'ws.exe'
$name = "one-core-$PID"
$top = Join-Path ([IO.Path]::GetTempPath()) $name
$null = New-Item -ItemType Directory "$top/code/shop/src"
[IO.File]::WriteAllText("$top/code/shop/src/orders.js", "export const VAT = 0.2`n")
git -C "$top/code/shop" init -q -b main
git -C "$top/code/shop" add -A
git -C "$top/code/shop" -c user.name=Ana -c user.email=ana@example.org commit -qm 'The tax'
if ($LASTEXITCODE -ne 0) { throw 'No project was made' }
$me = Get-Process -Id $PID
$all = $me.ProcessorAffinity
$slowest = 0.0
$calls = 0
try {
    foreach ($start in 1..($Starts + 2)) {
        $folder = "$top/$start"
        $null = New-Item -ItemType Directory "$folder/Wiki"
        [IO.File]::WriteAllText("$folder/Wiki/orders.md", "# Orders`n`nHow the tax is counted.`n")
        @{ window = Get-Place; projects = @("$top/code") } | ConvertTo-Json | Set-Content "$folder/settings.json"
        $env:WORKSPACE_FOLDER = $folder
        $held = $null
        $process = $null
        $lock = "$folder/open.lock"
        $retry = $start -eq ($Starts + 2)
        try {
            if ($start -eq ($Starts + 1)) {
                # The first window still holds the file, but has no window to show.
                $held = [IO.File]::Open($lock, 'CreateNew', 'ReadWrite', 'ReadWrite')
            } elseif ($retry) {
                # A readable address file, but no owner. Windows refuses delete-on-close.
                [IO.File]::WriteAllText($lock, '0')
                (Get-Item -LiteralPath $lock).IsReadOnly = $true
            }
            # A program gets the cores of the one that starts it, and Blood counts them once, at the first worker.
            $me.ProcessorAffinity = 1
            try { $process = Start-Process $Program -PassThru } finally { $me.ProcessorAffinity = $all }
            $window = Wait-Window $process
            if ($start -gt $Starts) {
                if ($retry) {
                    if ([IO.File]::ReadAllText($lock) -ne '0') { throw 'The notice replaced the old address' }
                    (Get-Item -LiteralPath $lock).IsReadOnly = $false
                    # A refused lock needs a click even after the folder is writable.
                    Start-Sleep -Milliseconds 1200
                    if ([IO.File]::ReadAllText($lock) -ne '0' -or [Workspace.Screen]::Find($process.Id) -ne $window) {
                        throw 'The editor opened without Try again'
                    }
                    Send-Message $window 7 0 0
                    Send-Key $window 9
                    Send-Key $window 13
                } else {
                    if ($held.Length -ne 0) { throw 'The notice published its own address' }
                    $held.Dispose()
                    $held = $null
                }
                # A second window in this process must take the place of the notice.
                $clock = [Diagnostics.Stopwatch]::StartNew()
                do {
                    Start-Sleep -Milliseconds 50
                    if ($process.HasExited -or $clock.Elapsed.TotalSeconds -gt 30) { throw "Start ${start}: no editor after the notice" }
                    $editor = [Workspace.Screen]::Find($process.Id)
                } while ($editor -eq [IntPtr]::Zero -or $editor -eq $window)
            }
            # The window is there a moment before anybody can be heard.
            $clock = [Diagnostics.Stopwatch]::StartNew()
            while ($true) {
                $said = & $ws tasks
                if ($LASTEXITCODE -eq 0) { break }
                if ($clock.Elapsed.TotalSeconds -gt 30) { throw "Start ${start}: nobody answers: $said" }
                Start-Sleep -Milliseconds 50
            }
            foreach ($words in @('projects'), @('changes', 'week'), @('wiki', 'check'), @('about', 'Map/shop/src')) {
                $clock = [Diagnostics.Stopwatch]::StartNew()
                $said = & $ws @words
                $took = $clock.Elapsed.TotalSeconds
                if ($LASTEXITCODE -ne 0) { throw "Start ${start}: no answer to 'ws $words' after $([math]::Round($took, 1)) s: $said" }
                if ($took -gt $Most) { throw "Start ${start}: 'ws $words' took $([math]::Round($took, 1)) s" }
                $slowest = [math]::Max($slowest, $took)
                $calls++
            }
        } finally {
            if ($null -ne $held) { $held.Dispose() }
            if ($null -ne $process) { Stop-Program $process }
        }
    }
    '{0} starts on one core, {1} calls, the slowest took {2:n1} s' -f ($Starts + 2), $calls, $slowest
} finally {
    # Only the folder that was made above.
    if ((Split-Path $top -Leaf) -eq $name) { Remove-Trial $top }
}
