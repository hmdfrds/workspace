# The wiki beside its page, with the list over it in a narrow window, with its changes, and before the first page, before and after, with made-up pages.
$ErrorActionPreference = 'Stop'
$out = "$PWD/shots"; $null = New-Item -ItemType Directory -Force $out
$root = (Resolve-Path ..).Path
foreach ($theme in 'Dark', 'Light') {
    foreach ($kind in 'full', 'bare') {
        $notes = "$root/notes-$theme-$kind"; $null = New-Item -ItemType Directory "$notes/Today", "$notes/Wiki", "$notes/Tasks"
        [IO.File]::WriteAllText("$notes/settings.json", "{`"theme`": `"$theme`"}")
        if ($kind -eq 'bare') { continue }
        $shop = "# How the shop is paid`n`nThe login asks the bank for the card.`n`n## Refunds`n`nA refund takes two days.`n`n## Letters`n`nThe customer gets a letter.`n"
        $phone = "# The phone`n`nIt pays as [the shop](shop.md) does.`n"
        $login = "# Login`n`nA login ends after an hour. See [the shop](shop.md).`n"
        [IO.File]::WriteAllText("$notes/Wiki/shop.md", $shop)
        [IO.File]::WriteAllText("$notes/Wiki/phone.md", $phone)
        [IO.File]::WriteAllText("$notes/Wiki/login.md", $login)
        [IO.File]::WriteAllText("$notes/Wiki/SUMMARY.md", "# Summary`n`n- [How the shop is paid](shop.md)`n    - [The phone](phone.md)`n- [Login](login.md)`n")
        $seen = @{ pages = @(@{ path = 'shop.md'; text = $shop.Replace('two days', 'one day') }, @{ path = 'phone.md'; text = $phone }, @{ path = 'login.md'; text = $login }) }
        [IO.File]::WriteAllText("$notes/seen.json", ($seen | ConvertTo-Json -Depth 4))
    }
    foreach ($of in 'before', 'after') { foreach ($it in @('wiki', 'full', '1440x560'), @('listed', 'full', '640x560'), @('changed', 'full', '1440x560'), @('wiki', 'bare', '1440x560')) {
        $name = if ($it[1] -eq 'bare') { 'empty' } else { $it[0] }
        # Each has its own copy, for the program writes.
        $mine = "$root/now-$theme-$name-$of"; Copy-Item -Recurse "$root/notes-$theme-$($it[1])" $mine
        $env:WORKSPACE_PICTURE = $it[0]; $env:WORKSPACE_SIZE = $it[2]; $env:WORKSPACE_FOLDER = $mine
        $p = Start-Process "$root/$of/workspace.exe" -ArgumentList '--headless-render', "$out/$theme-$name-$of.png", '--frames', '45' -PassThru
        if (-not $p.WaitForExit(60000)) { $p.Kill(); "STUCK $theme $name $of" }
    } }
}
Get-ChildItem $out | ForEach-Object { "SHOT $($_.Name) $($_.Length)" }
