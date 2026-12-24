# Builds the program and puts it into `tools\workspace` of the home folder, with an entry in the Start menu.
# Needs `blood` and `rust-objcopy` (or `llvm-objcopy`) in PATH. The notes themselves are never touched.
$ErrorActionPreference = 'Stop'
$to = Join-Path $env:USERPROFILE 'tools\workspace'
Push-Location $PSScriptRoot
try {
    blood build --release -o workspace.exe
    if ($LASTEXITCODE -ne 0) { throw 'The build failed.' }
} finally { Pop-Location }
New-Item -ItemType Directory -Force $to | Out-Null
$tool = (Get-Command rust-objcopy, llvm-objcopy -ErrorAction SilentlyContinue | Select-Object -First 1).Source
# A window program. Without this, Windows opens a black console window next to it; the package file of Blood 0.0.21
# refuses linker flags (docs/guide/ffi.md), so the finished file is changed.
& $tool --subsystem=windows (Join-Path $PSScriptRoot 'workspace.exe') (Join-Path $to 'workspace.exe')
if ($LASTEXITCODE -ne 0) { throw 'The program could not be put in place. Is it still open?' }
$link = (New-Object -ComObject WScript.Shell).CreateShortcut((Join-Path ([Environment]::GetFolderPath('Programs')) 'Workspace.lnk'))
$link.TargetPath = Join-Path $to 'workspace.exe'
$link.WorkingDirectory = $to
$link.Save()
"Installed: $($link.TargetPath)"
