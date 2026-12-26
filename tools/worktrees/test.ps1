# A disposable Git repository under this checkout's ignored target folder.
$ErrorActionPreference = 'Stop'
$base = [IO.Path]::GetFullPath((Join-Path $PSScriptRoot '..\..'))
$target = Join-Path $base 'target'
$trial = Join-Path $target ('worktree-check-' + [guid]::NewGuid().ToString('N'))
$repo = Join-Path $trial 'sample project'
$check = Join-Path $PSScriptRoot 'check.ps1'
if ((Test-Path -LiteralPath $target) -and
    ((Get-Item -Force -LiteralPath $target).Attributes -band [IO.FileAttributes]::ReparsePoint)) {
    throw 'Use an ordinary target directory.'
}
foreach ($key in 'GIT_DIR','GIT_WORK_TREE','GIT_COMMON_DIR','GIT_INDEX_FILE','GIT_OBJECT_DIRECTORY') {
    if (Test-Path "Env:$key") { throw "Run outside Git hooks without $key." }
}
function Invoke-TrialGit {
    & git @args
    if ($LASTEXITCODE) { throw "git $args failed" }
}
function Assert-Blocked {
    param([string]$Path, [string[]]$Command)
    $ErrorActionPreference = 'Continue'
    $output = git @Command 2>&1
    if (!$LASTEXITCODE -or "$output" -notlike '*Workspace blocked*') {
        throw "Guard missed git $Command ($output)"
    }
    if ($Path -and (Test-Path -LiteralPath $Path)) { throw "Folder left over at $Path" }
    Write-Output "Rejected git $Command"
}
New-Item -ItemType Directory -Path $trial | Out-Null
Invoke-TrialGit init --quiet -b main $repo
Push-Location -LiteralPath $repo
try {
    Invoke-TrialGit config user.name 'Worktree trial'
    Invoke-TrialGit config user.email trial@example.invalid
    Invoke-TrialGit config commit.gpgsign false
    Invoke-TrialGit commit --quiet --allow-empty -m base
    Invoke-TrialGit worktree add --quiet --detach '.wt/legacy'
    & $check -Install
    $caught = $false
    try { & $check } catch { $caught = $_.Exception.Message -like '*misplaced*' }
    if (!$caught) { throw 'Existing name missing from audit.' }
    Invoke-TrialGit -C '.wt/legacy' switch --detach --quiet HEAD
    Invoke-TrialGit worktree remove -- '.wt/legacy'
    & $check -Install

    Assert-Blocked '../sibling' @('worktree','add','-b','topic','../sibling','HEAD')
    Assert-Blocked '../detached' @('worktree','add','--detach','../detached')
    Assert-Blocked '../empty' @('worktree','add','--detach','--no-checkout','../empty')
    Assert-Blocked '../orphan' @('worktree','add','--orphan','--lock','-b','orphan','../orphan')
    Assert-Blocked '.wt/no-issue' @('worktree','add','--detach','.wt/no-issue')
    Assert-Blocked '.wt/9-wrong/nested/2-tree' @('worktree','add','--detach','.wt/9-wrong/nested/2-tree')

    # Git may have created the branch before it tried to populate the checkout.
    if (!(git branch --list topic)) { Invoke-TrialGit branch topic }
    Invoke-TrialGit worktree add --quiet '.wt/1-one' topic
    Invoke-TrialGit -C '.wt/1-one' commit --quiet --allow-empty -m proof
    Invoke-TrialGit -C '.wt/1-one' worktree add --quiet --relative-paths --detach '../2-two' HEAD
    & $check
    Invoke-TrialGit worktree remove -- '.wt/2-two'
    Invoke-TrialGit worktree move -- '.wt/1-one' '../moved'
    $caught = $false
    try { & $check } catch { $caught = $_.Exception.Message -like '*misplaced*' }
    if (!$caught) { throw 'Missed a moved worktree.' }
    Assert-Blocked '' @('-C','../moved','commit','--allow-empty','-m','outside')
    Invoke-TrialGit worktree move -- '../moved' '.wt/1-one'
    Invoke-TrialGit merge --quiet --ff-only topic
    Invoke-TrialGit worktree remove -- '.wt/1-one'
    Invoke-TrialGit branch -d topic
    & $check
    if (@(git worktree list --porcelain | Where-Object { $_ -like 'worktree *' }).Count -ne 1) {
        throw 'Left a linked checkout.'
    }

    $file = Join-Path $repo '.git\hooks\reference-transaction'
    [IO.File]::WriteAllText($file, 'keep me')
    $caught = $false
    try { & $check -Install } catch { $caught = $_.Exception.Message -like '*differs*' }
    if (!$caught -or [IO.File]::ReadAllText($file) -ne 'keep me') { throw 'Existing hook changed.' }
    Write-Output 'PASS. Legal commits and cleanup work. Existing hooks survive.'
} finally {
    Pop-Location
    $actual = (Resolve-Path -LiteralPath $trial).Path
    if ($actual -ne $trial -or (Split-Path -Parent $actual) -ne $target -or
        (Split-Path -Leaf $actual) -notmatch '^worktree-check-[0-9a-f]{32}$' -or
        ((Get-Item -Force -LiteralPath $actual).Attributes -band [IO.FileAttributes]::ReparsePoint) -or
        (Get-ChildItem -LiteralPath $actual -Recurse -Force -Attributes ReparsePoint)) {
        throw "Inspect test files at $actual"
    }
    Remove-Item -LiteralPath $actual -Recurse -Force
}
