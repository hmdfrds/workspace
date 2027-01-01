# Builds the finished program into `target\Workspace`: everything a computer needs to run it.
# Beside that folder lies `target\workspace.pdb`: with it the numbers in a crash report become names (docs/design/architecture.md, "When the program ends by itself").
# Needs `blood` and `rust-objcopy` (or `llvm-objcopy`) in PATH, and Visual Studio 2022 or newer, whose linker `blood` uses anyway.
$ErrorActionPreference = 'Stop'
# Built from the root, where workspace.blood names all parts. `/target` is not kept by git.
$target = Join-Path $PSScriptRoot '..\target'
$to = Join-Path $target 'Workspace'
New-Item -ItemType Directory -Force $to | Out-Null
Push-Location (Join-Path $PSScriptRoot '..')
try {
    blood build workspace.main --release --symbols -o target/workspace.exe
    if ($LASTEXITCODE -ne 0) { throw 'The build failed.' }
    # The command with which the AI uses a secret (pkg/command). It stays a console program, so that a shell waits for it.
    blood build command.main --release -o target/Workspace/secret.exe
    if ($LASTEXITCODE -ne 0) { throw 'The build of secret.exe failed.' }
    # The command with which a terminal and the AI ask the open window (pkg/ws).
    blood build ws.main --release -o target/Workspace/ws.exe
    if ($LASTEXITCODE -ne 0) { throw 'The build of ws.exe failed.' }
    # The first line of a crash report says it (pkg/desktop/crash.blood). The commit and not the last tag: a release gets its tag after it was built.
    $commit = git describe --always --dirty --exclude '*'
    if ($LASTEXITCODE -ne 0) { throw 'Git does not say which commit this is.' }
    "$commit, $(git show -s --format=%cs)" | Out-File -Encoding ascii (Join-Path $to 'version.txt')
} finally { Pop-Location }
$tool = (Get-Command rust-objcopy, llvm-objcopy -ErrorAction SilentlyContinue | Select-Object -First 1).Source
# A window program. Without this, Windows opens a black console window next to it; the package file of Blood 0.0.21
# refuses linker flags (docs/guide/ffi.md), so the finished file is changed.
& $tool --subsystem=windows (Join-Path $target 'workspace.exe') (Join-Path $to 'workspace.exe')
if ($LASTEXITCODE -ne 0) { throw 'The finished file could not be written.' }
# The logo (`windows` in app/package.blood) is asked for in the finished file, as Windows does it: a missing icon stops nothing and nobody would hear of it.
$shell = Add-Type -PassThru -Namespace Workspace -Name Shell -MemberDefinition '[DllImport("shell32.dll", CharSet = CharSet.Unicode)] public static extern uint ExtractIconExW(string file, int index, IntPtr large, IntPtr small, uint count);'
if ($shell::ExtractIconExW((Join-Path $to 'workspace.exe'), -1, [IntPtr]::Zero, [IntPtr]::Zero, 0) -ne 1) { throw 'The finished program has no icon.' }
# The one library that is no part of Windows: Blood links the C runtime of Visual Studio as a DLL (`-lvcruntime`,
# compiler/drive_core/link_policy.blood:1287). Next to the program it is found on every computer (learn.microsoft.com,
# "Deployment in Visual C++", "Local deployment"). The newest one is taken, for it has to be at least as new as the linker
# (same place, "Determine which DLLs to redistribute"); the machines of GitHub have several (issue #149).
$runtime = Get-ChildItem "$env:ProgramFiles\Microsoft Visual Studio\*\*\VC\Redist\MSVC\*\x64\Microsoft.VC14*.CRT\vcruntime140.dll" |
    Sort-Object { $_.VersionInfo.FileVersionRaw } | Select-Object -Last 1
if (-not $runtime) { throw 'vcruntime140.dll was not found in Visual Studio.' }
Copy-Item -Force $runtime.FullName $to
