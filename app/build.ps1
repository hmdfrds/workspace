# Builds the finished program into `target\Workspace`: everything a computer needs to run it.
# Needs `blood` and `rust-objcopy` (or `llvm-objcopy`) in PATH, and Visual Studio 2022 or newer, whose linker `blood` uses anyway.
$ErrorActionPreference = 'Stop'
# Before the long work: a library from somewhere else has a licence too, and whoever adds one names it in parts.txt and its address here. One without an address is caught as well.
$lock = Join-Path $PSScriptRoot '..\package.lock'
$all = (Select-String $lock -Pattern '^\s*LockedDep \{').Count
$known = (Select-String $lock -Pattern '^\s*url: "https://github\.com/(anomalyco/blood|hmdfrds/glideboard)\.git"').Count
if ($all -eq 0 -or $all -ne $known) { throw "$($all - $known) of $all libraries in package.lock have no licence in the package (app/parts.txt)." }
# Built from the root, where workspace.blood names all parts. `/target` is not kept by git.
$target = Join-Path $PSScriptRoot '..\target'
$to = Join-Path $target 'Workspace'
New-Item -ItemType Directory -Force $to | Out-Null
Push-Location (Join-Path $PSScriptRoot '..')
try {
    # The first line of a crash report says it (pkg/desktop/crash.blood). The commit and not the last tag: a release gets its tag after it was built. Asked before the long work, for
    # what is changed meanwhile is not in the program.
    $commit = git describe --always --dirty --exclude '*'
    if ($LASTEXITCODE -ne 0) { throw 'Git does not say which commit this is.' }
    $version = "$commit, $(git show -s --format=%cs)"
    blood build workspace.main --release --symbols -o target/workspace.exe
    if ($LASTEXITCODE -ne 0) { throw 'The build failed.' }
    # The command with which the AI uses a secret (pkg/command). It stays a console program, so that a shell waits for it.
    blood build command.main --release -o target/Workspace/secret.exe
    if ($LASTEXITCODE -ne 0) { throw 'The build of secret.exe failed.' }
    # The command with which a terminal and the AI ask the open window (pkg/ws).
    blood build ws.main --release -o target/Workspace/ws.exe
    if ($LASTEXITCODE -ne 0) { throw 'The build of ws.exe failed.' }
} finally { Pop-Location }
$version | Out-File -Encoding ascii (Join-Path $to 'version.txt')
# The names of its functions. Blood looks for them in the folder of the program when that dies, and writes them into the report (compiler/llvm/llvm_crash_unwind.blood:936 of v0.0.28).
Copy-Item -Force (Join-Path $target 'workspace.pdb') $to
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
# It finds the browser part of Windows, which shows a custom page (pkg/browser, #1153).
Copy-Item -Force (Join-Path $PSScriptRoot '..\pkg\browser\microsoft\WebView2Loader.dll') $to
# The licence says itself that it goes with every copy (#51).
Copy-Item -Force (Join-Path $PSScriptRoot '..\LICENSE') (Join-Path $to 'LICENSE.txt')
# What belongs to others, in words and with their texts. Blood packs its three beside its `bin` (tools/install/package-windows.ps1:340 of v0.0.28). They are those of the Blood in PATH:
# when that one hands over to the version that workspace.blood names, they are of the other one. On GitHub, where the releases are built, both are the same (.github/actions/setup).
$texts = Join-Path $to 'Licences of the parts'
New-Item -ItemType Directory -Force (Join-Path $texts 'Blood'), (Join-Path $texts 'WebView2') | Out-Null
Copy-Item -Force (Join-Path $PSScriptRoot '..\pkg\browser\microsoft\LICENSE.txt') (Join-Path $texts 'WebView2')
Copy-Item -Force (Join-Path $PSScriptRoot 'parts.txt') (Join-Path $texts 'README.txt')
$blood = Split-Path (Split-Path (Get-Command blood).Source)
foreach ($text in 'LICENSE', 'THIRD-PARTY-NOTICES.md', 'UNICODE-LICENSE.txt') { Copy-Item -Force (Join-Path $blood $text) (Join-Path $texts 'Blood') }
