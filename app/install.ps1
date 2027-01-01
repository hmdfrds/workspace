# Builds the program and puts it into `tools\workspace` of the home folder, with an entry in the Start menu. The notes
# themselves are never touched.
$ErrorActionPreference = 'Stop'
& (Join-Path $PSScriptRoot 'build.ps1')
$to = Join-Path $env:USERPROFILE 'tools\workspace'
New-Item -ItemType Directory -Force $to | Out-Null
try { Copy-Item -Force -Recurse (Join-Path $PSScriptRoot '..\target\Workspace\*') $to }
catch { throw "The program could not be put in place. Is it still open? ($_)" }
$link = (New-Object -ComObject WScript.Shell).CreateShortcut((Join-Path ([Environment]::GetFolderPath('Programs')) 'Workspace.lnk'))
$link.TargetPath = Join-Path $to 'workspace.exe'
$link.WorkingDirectory = $to
$link.Save()
"Installed: $($link.TargetPath)"
