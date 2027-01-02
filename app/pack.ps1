# Builds the program and packs it for another computer: `target\Workspace.zip`. There it is unpacked anywhere and started;
# a newer one is unpacked over it. The notes lie in the home folder and are never touched (issue #30).
# For a computer of your own: `workspace.pdb` names the home folder of the account that built it. What others get is the build of GitHub (#1159).
$ErrorActionPreference = 'Stop'
& (Join-Path $PSScriptRoot 'build.ps1')
$zip = Join-Path $PSScriptRoot '..\target\Workspace.zip'
Compress-Archive -Force (Join-Path $PSScriptRoot '..\target\Workspace') $zip
"Packed: $((Resolve-Path $zip).Path)"
