# On a computer with one processor core everything is answered too (#964; `step_aside`, app/crew.blood). The program is started anew each time and gets one core, and then
# `ws` asks for what the workers have to find out. Without the repair about half of the starts hang for 20 or 30 s, so eight starts miss it in one of 250 runs.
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
    foreach ($start in 1..$Starts) {
        $folder = "$top/$start"
        $null = New-Item -ItemType Directory "$folder/Wiki"
        [IO.File]::WriteAllText("$folder/Wiki/orders.md", "# Orders`n`nHow the tax is counted.`n")
        @{ window = Get-Place; projects = @("$top/code") } | ConvertTo-Json | Set-Content "$folder/settings.json"
        $env:WORKSPACE_FOLDER = $folder
        # A program gets the cores of the one that starts it, and Blood counts them once, at the first worker.
        $me.ProcessorAffinity = 1
        try { $process = Start-Process $Program -PassThru } finally { $me.ProcessorAffinity = $all }
        try {
            $null = Wait-Window $process
            # The window is there a moment before anybody can be heard.
            $clock = [Diagnostics.Stopwatch]::StartNew()
            while ($true) {
                $said = & $ws tasks
                if ($LASTEXITCODE -eq 0) { break }
                if ($clock.Elapsed.TotalSeconds -gt 30) { throw "Start ${start}: nobody answers: $said" }
                Start-Sleep -Milliseconds 50
            }
            foreach ($words in @('projects'), @('changes'), @('wiki', 'check'), @('about', 'Map/shop/src')) {
                $clock = [Diagnostics.Stopwatch]::StartNew()
                $said = & $ws @words
                $took = $clock.Elapsed.TotalSeconds
                if ($LASTEXITCODE -ne 0) { throw "Start ${start}: no answer to 'ws $words' after $([math]::Round($took, 1)) s: $said" }
                if ($took -gt $Most) { throw "Start ${start}: 'ws $words' took $([math]::Round($took, 1)) s" }
                $slowest = [math]::Max($slowest, $took)
                $calls++
            }
        } finally { if (-not $process.HasExited) { $process.Kill(); $process.WaitForExit() } }
    }
    '{0} starts on one core, {1} calls, the slowest took {2:n1} s' -f $Starts, $calls, $slowest
} finally {
    # Only the folder that was made above. Git makes its files read-only.
    if ((Split-Path $top -Leaf) -eq $name) { Remove-Item -Recurse -Force -LiteralPath $top }
}
