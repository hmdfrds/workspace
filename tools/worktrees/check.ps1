# Run from the checkout to inspect or protect. Only -Install writes anything.
[CmdletBinding()]
param([switch]$Install)
$ErrorActionPreference = 'Stop'

$common = git rev-parse --path-format=absolute --git-common-dir
if ($LASTEXITCODE -or !$common -or (Split-Path -Leaf $common) -ne '.git') {
    throw 'Run inside a checkout with a standard .git directory.'
}
$root = (Split-Path -Parent $common).Replace('\', '/')
$hooks = git rev-parse --path-format=absolute --git-path hooks
if ($LASTEXITCODE -or $hooks -ne "$common/hooks" -or
    ((Get-Item -Force -LiteralPath $hooks).Attributes -band [IO.FileAttributes]::ReparsePoint)) {
    throw 'This repository has a custom hooks directory. Review it manually.'
}
$pool = Join-Path $root '.wt'
if ((Test-Path -LiteralPath $pool) -and
    ((Get-Item -Force -LiteralPath $pool).Attributes -band [IO.FileAttributes]::ReparsePoint)) {
    throw 'Use a regular .wt directory in the primary checkout.'
}
$source = Join-Path $PSScriptRoot 'reference-transaction'
$hook = Join-Path $hooks 'reference-transaction'
$trees = git -c core.quotePath=false worktree list --porcelain
if ($LASTEXITCODE -or $trees[0] -ne "worktree $root") { throw 'Cannot identify the primary checkout.' }
$allowed = '^worktree ' + [regex]::Escape($root) + '/\.wt/[0-9]+-[^/]+$'
foreach ($line in $trees) {
    if ($line -like 'worktree *') {
        Write-Output $line
        if ($line -eq "worktree $root" -or $line -match $allowed) { continue }
        if ($Install -and $line -match ('^worktree ' + [regex]::Escape($root) + '/\.wt/[^/]+$')) {
            Write-Warning "Finish the existing job, then remove or move this checkout to its issue name. $line"
            continue
        }
        throw 'Move the misplaced worktree from the primary checkout before continuing.'
    }
}

if ($Install -and !(Test-Path -LiteralPath $hook)) {
    # Copy without overwrite, even if a different installer wins the race.
    [IO.File]::Copy($source, $hook, $false)
}
if (!(Test-Path -LiteralPath $hook)) { throw 'Review the hook and run this script with -Install.' }
if (((Get-Item -Force -LiteralPath $hook).Attributes -band [IO.FileAttributes]::ReparsePoint) -or
    (Get-FileHash -LiteralPath $source).Hash -ne (Get-FileHash -LiteralPath $hook).Hash) {
    throw 'Existing Git hook differs. Nothing overwritten. Review it manually.'
}
Write-Output 'Installed worktree guard matches the reviewed file.'
