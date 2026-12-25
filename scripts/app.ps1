# Builds the app and puts it in one place, `app`, with two shortcuts beside this project's folders: "Workspace" for
# real work, whose data is in %USERPROFILE%\.workspace, and "Example workspace" for the data in `demo`.
#
#   powershell -ExecutionPolicy Bypass -File scripts\app.ps1 [-Quick]
#
# The place never changes, because opencode and the git hooks are told to start the program from there.
# `-Quick` leaves the workspace's own code unoptimised, for trying something out.
param([switch]$Quick)
$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot
$kind, $folder = if ($Quick) { 'dev', 'debug' } else { 'release', 'release' }

cargo build --manifest-path "$root\Cargo.toml" --profile $kind -p workspace-window -p workspace-backend
if ($LASTEXITCODE -ne 0) { throw 'The build failed.' }

$target = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { "$root\target" }
$app = "$root\app"
New-Item -ItemType Directory -Force $app | Out-Null
foreach ($name in 'workspace.exe', 'workspace-backend.exe') {
    try { Copy-Item "$target\$folder\$name" $app -Force }
    catch [System.IO.IOException] { throw "$name is in use. Close the workspace and opencode, then run this again." }
}

$shell = New-Object -ComObject WScript.Shell
function New-AppShortcut([string]$Name, [string]$Arguments) {
    $link = $shell.CreateShortcut("$root\$Name.lnk")
    $link.TargetPath = "$app\workspace.exe"
    $link.Arguments = $Arguments
    $link.WorkingDirectory = $app
    $link.Save()
}
New-AppShortcut 'Workspace' ''
if (Test-Path "$root\demo\data\workspace.db") {
    New-AppShortcut 'Example workspace' "`"$app\workspace-backend.exe`" --data `"$root\demo\data\workspace.db`" serve"
}
Write-Output "Ready: $app\workspace.exe"
