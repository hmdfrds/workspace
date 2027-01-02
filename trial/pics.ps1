# The window's own buttons: the box before closing in its four steps, the line above a page, and Agents without opencode, before and after, with made-up words.
$ErrorActionPreference = 'Stop'
$out = "$PWD/shots"; $null = New-Item -ItemType Directory -Force $out
$root = (Resolve-Path ..).Path
foreach ($theme in 'Dark', 'Light') {
    foreach ($of in 'before', 'after') { foreach ($name in 'leaving', 'vault-waits', 'opening-on-close', 'finish-on-close', 'agents') {
        $mine = "$root/now-$theme-$name-$of"; $null = New-Item -ItemType Directory "$mine/Today", "$mine/Wiki", "$mine/Tasks"
        [IO.File]::WriteAllText("$mine/settings.json", "{`"theme`": `"$theme`"}")
        $env:WORKSPACE_PICTURE = $name; $env:WORKSPACE_SIZE = '900x420'; $env:WORKSPACE_FOLDER = $mine
        $p = Start-Process "$root/$of/workspace.exe" -ArgumentList '--headless-render', "$out/$theme-$name-$of.png", '--frames', '45' -PassThru
        if (-not $p.WaitForExit(60000)) { $p.Kill(); "STUCK $theme $name $of" }
    } }
}
Get-ChildItem $out | ForEach-Object { "SHOT $($_.Name) $($_.Length)" }
