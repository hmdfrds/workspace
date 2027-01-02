# A demo is a still picture. Nobody can finish editing it or answer Close (#1110).
# Use the built program on GitHub and give each picture its own deadline.
param([string]$Program = "$PSScriptRoot/../target/Workspace/workspace.exe")
$ErrorActionPreference = 'Stop'
. "$PSScriptRoot/window.ps1"

$root = [IO.Directory]::CreateTempSubdirectory('workspace-picture-').FullName
try {
    $folder = Join-Path $root 'notes'
    $null = New-Item -ItemType Directory "$folder/Today", "$root/profile"
    $problems = @()
    $seen = @()
    foreach ($scene in 'written', 'finish-password', 'finish-on-close') {
        $png = Join-Path $root "$scene.png"
        $info = [Diagnostics.ProcessStartInfo]::new((Resolve-Path -LiteralPath $Program).Path)
        $info.UseShellExecute = $false
        $info.WorkingDirectory = $root
        $info.Environment['USERPROFILE'] = "$root/profile"
        $info.Environment['WORKSPACE_FOLDER'] = $folder
        $info.Environment['WORKSPACE_PICTURE'] = $scene
        $info.Environment['WORKSPACE_SIZE'] = '1100x640'
        foreach ($arg in '--headless-render', $png, '--frames', '45') { $info.ArgumentList.Add($arg) }
        $child = [Diagnostics.Process]::Start($info)
        try {
            if (-not $child.WaitForExit(20000)) { throw 'still running after 20 seconds' }
            if ($child.ExitCode -ne 0) { throw "exit code $($child.ExitCode)" }
            $bytes = [IO.File]::ReadAllBytes($png)
            if ($bytes.Length -lt 32 -or [BitConverter]::ToString($bytes, 0, 8) -ne '89-50-4E-47-0D-0A-1A-0A') { throw 'no PNG' }
            $hash = (Get-FileHash -LiteralPath $png).Hash
            if ($seen -contains $hash) { throw 'the same image as another scene' }
            $seen += $hash
            if (Get-ChildItem -LiteralPath $folder -Recurse -Force -File) { throw 'a picture wrote a file in the notes' }
            Write-Output "$scene drew a picture and closed without saving"
        } catch {
            $failure = "$scene failed with $($_.Exception.Message)"
            Write-Output $failure
            $problems += $failure
        } finally {
            Stop-Program $child
            $child.Dispose()
        }
    }
    if ($problems.Count) { throw ($problems -join [Environment]::NewLine) }
} finally {
    Remove-Trial $root
}
