# The first start, when the home folder has a folder Workspace already (#1133; pkg/files/home.blood): nothing in it is changed, the pages get a folder of their own beside it, and
# ws.exe and secret.exe find that one too. Then a home folder in which the program can have none: it says so and ends, and nothing is written. The finished program, with the home folder
# of the trial in USERPROFILE. It opens a window, so GitHub runs it.
# Red when a file of the other project has other bytes, is gone or is new, when one of the three programs takes another folder, when the first start does not say so or the second says it again, or when the program opens with pages it cannot keep.
param([string]$Program = "$PSScriptRoot/../target/Workspace/workspace.exe")
$ErrorActionPreference = 'Stop'
. "$PSScriptRoot/window.ps1"

$beside = Split-Path $Program
$name = "first-$PID"
$top = Join-Path ([IO.Path]::GetTempPath()) $name
$theirs = "$top/ana/Workspace"
$null = New-Item -ItemType Directory "$theirs/Today", "$theirs/src", "$top/bo", "$top/gone", "$top/cleo"
# Somebody's project, with names that the program uses too. At its start it deletes what is called .changed in its own folder.
foreach ($file in @{ 'src/orders.js' = 'export const VAT = 0.2'; 'Today/plan.md' = 'Call the bank'; 'settings.json' = '{"theme": "mine"}'; '.changed' = 'theirs'; 'AGENTS.md' = 'Our rules' }.GetEnumerator()) {
    [IO.File]::WriteAllText("$theirs/$($file.Key)", $file.Value)
}
git -C $theirs init -q -b main
git -C $theirs add -A
git -C $theirs -c user.name=Ana -c user.email=ana@example.org commit -qm 'The shop'
if ($LASTEXITCODE -ne 0) { throw 'No project was made' }

function Get-All([string]$Folder) {
    (Get-ChildItem -LiteralPath $Folder -Recurse -Force | Sort-Object FullName | ForEach-Object {
        '{0} {1}' -f $_.FullName.Substring($Folder.Length), $(if ($_.PSIsContainer) { 'folder' } else { (Get-FileHash -LiteralPath $_.FullName).Hash })
    }) -join "`n"
}
function Wait-For([string]$What, [scriptblock]$Is) {
    $clock = [Diagnostics.Stopwatch]::StartNew()
    while (-not (& $Is)) { if ($clock.Elapsed.TotalSeconds -gt 30) { throw "After 30 s: $What" }; Start-Sleep -Milliseconds 100 }
}
# The small window cannot be made large, so Wait-Window does not count it.
function Test-Small([string]$HomeFolder, [string]$What) {
    $env:USERPROFILE = $HomeFolder
    $small = Start-Process $Program -PassThru
    try {
        Wait-For "no small window for $What" { $small.Refresh(); if ($small.HasExited) { throw "The program ended with $($small.ExitCode) for $What" }; $small.MainWindowHandle -ne 0 }
        Start-Sleep 2
        $null = $small.CloseMainWindow()
        if (-not $small.WaitForExit(20000)) { throw "The program stays after its small window was closed: $What" }
        if ($small.ExitCode -ne 1) { throw "It ended with $($small.ExitCode): $What" }
    } finally { Stop-Program $small }
    "${What}: it says so and ends"
}

# What stands in the window, as a screen reader gets it (pkg/ui/win/uia_win.c, Blood 0.0.28). Without spaces: a long line can go on below.
Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes
function Get-Words([IntPtr]$Window) {
    $root = [Windows.Automation.AutomationElement]::FromHandle($Window)
    ($root.FindAll([Windows.Automation.TreeScope]::Descendants, [Windows.Automation.Condition]::TrueCondition) | ForEach-Object { $_.Current.Name }) -join '' -replace '\s'
}
$said = 'Your folder Workspace has other things in it, so it stays as it is.' -replace '\s'

$own = $env:USERPROFILE
$env:WORKSPACE_FOLDER = ''
$process = $null
try {
    $before = Get-All $theirs
    $env:USERPROFILE = "$top/ana"
    $process = Start-Process $Program -PassThru
    $window = Wait-Window $process
    Wait-For 'no pages in Workspace 2' { Test-Path "$top/ana/Workspace 2/chat.json" }
    Wait-For 'the window does not say where the pages are' { (Get-Words $window).Contains($said) }
    # A name for the small program that only reads (an entry without a value is damage to it, #1212), and another one in the folder of somebody else would show that it looks there.
    [IO.File]::WriteAllText("$top/ana/Workspace 2/secrets.json", '{"secrets": [{"name": "shop-key", "value": "sealed elsewhere"}]}')
    $names = (& "$beside/secret.exe" names 2>&1 | Out-String).Trim()
    if ($names -ne 'shop-key') { throw "secret.exe looks somewhere else: $names" }
    $help = (& "$beside/ws.exe" help 2>&1 | Out-String).Trim()
    if ($LASTEXITCODE -ne 0) { throw "ws.exe does not find the window: $help" }
    # It reads and keeps things in the background too.
    Start-Sleep 10
    $null = Send-Message $window 0x10 0 0    # WM_CLOSE
    if (-not $process.WaitForExit(30000)) { throw 'The program does not end' }
    if ((Get-All $theirs) -ne $before) { throw "The folder of somebody else has changed:`n$(Get-All $theirs)`nbefore:`n$before" }
    if (-not (Test-Path "$top/ana/Workspace 2/.workspace-folder")) { throw 'The own folder has no sign' }
    'a folder Workspace of somebody else stays as it was, and all three programs take Workspace 2'

    # The second start takes the same one and makes no third.
    $process = Start-Process $Program -PassThru
    $window = Wait-Window $process
    Start-Sleep 5
    $words = Get-Words $window
    # Without the words of the page this would say nothing about the line.
    if (-not $words.Contains('Today')) { throw "The window cannot be read: $words" }
    if ($words.Contains($said)) { throw 'The second start says it again' }
    Stop-Program $process
    $there = (Get-ChildItem "$top/ana" -Directory | Sort-Object Name | ForEach-Object Name) -join ', '
    if ($there -ne 'Workspace, Workspace 2') { throw "After the second start there are: $there" }
    'the second start takes it again'

    # A link to a folder on a disk that is away: the pages can be there, so nothing is taken instead.
    $null = New-Item -ItemType Junction -Path "$top/bo/Workspace" -Target "$top/gone"
    Remove-Item "$top/gone"
    Test-Small "$top/bo" 'a link that leads nowhere'
    if (@(Get-ChildItem "$top/bo" -Force).Count -ne 1) { throw 'Another folder was made beside the link' }
    # Nine that belong to somebody.
    foreach ($nth in 1..9) { $null = New-Item -ItemType File "$top/cleo/$(if ($nth -eq 1) { 'Workspace' } else { "Workspace $nth" })" }
    Test-Small "$top/cleo" 'nine names that are taken'
    if (@(Get-ChildItem "$top/cleo" -Force).Count -ne 9) { throw 'Something was made beside the nine' }
} finally {
    if ($process) { Stop-Program $process }
    $env:USERPROFILE = $own
    # The link first, and only itself. Then only the folder that was made above.
    if (Test-Path "$top/bo/Workspace") { [IO.Directory]::Delete("$top/bo/Workspace") }
    if ((Split-Path $top -Leaf) -eq $name) { Remove-Trial $top }
}
