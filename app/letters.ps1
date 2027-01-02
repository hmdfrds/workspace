# Not one letter is lost when Lead shows a page over the one that somebody writes on (#929; app/hands.blood). The tests of the window play its loop; here it is the real one,
# with the queue of Windows. The page of the day has the keys, `ws show` covers it, and then many keys come in one go. All of them have to stand in the file, in their order.
# Before that the find bar has the keys, and a button of the mouse that is down on the page holds Lead's page back. When it goes up, the click gives the page the keys and Lead's page
# comes in the same moment: the letters after it belong to the page too (#1306).
# Red when one is missing, when they stand in another order, or when nothing was covered. It opens a real window, so GitHub runs it.
param([string]$Program = "$PSScriptRoot/../target/Workspace/workspace.exe", [int]$Rounds = 10)
$ErrorActionPreference = 'Stop'
. "$PSScriptRoot/window.ps1"

$name = "letters-$PID"
$folder = Join-Path ([IO.Path]::GetTempPath()) $name
$null = New-Item -ItemType Directory "$folder/Today", "$folder/Tasks"
$file = "$folder/Today/$(Get-Day).md"
[IO.File]::WriteAllText($file, '')
[IO.File]::WriteAllText("$folder/Tasks/20260601-120000.md", "# Order two trays`n")
@{ window = Get-Place } | ConvertTo-Json | Set-Content "$folder/settings.json"
$env:WORKSPACE_FOLDER = $folder
$ws = Join-Path (Split-Path $Program) 'ws.exe'
$process = Start-Process $Program -PassThru
try {
    $window = Wait-Window $process
    Start-Sleep 3
    Enter-Page $window
    Set-Front $window
    [Workspace.Screen]::Press(0x11, 0x46)   # Ctrl+F
    Start-Sleep -Milliseconds 500
    # They stay in the find bar. In the file they would say that nothing but the page ever had the keys.
    foreach ($letter in 'found'.ToCharArray()) { Send-Letter $window $letter }
    Start-Sleep -Milliseconds 500
    Send-Message $window 0x201 1 (Get-Margin $window)    # WM_LBUTTONDOWN
    $show = Start-ThreadJob { & $using:ws show 'Tasks/20260601-120000.md' }
    Start-Sleep -Milliseconds 2000
    if ($show.State -ne 'Running') { throw "The button that is down did not hold Lead's page back, so this proves nothing: $(Receive-Job $show)" }
    Send-Message $window 0x202 0 (Get-Margin $window)    # WM_LBUTTONUP
    $said = Receive-Job $show -Wait
    if ("$said" -notlike 'On the screen:*') { throw "Nothing covered the page after the click, so this proves nothing: $said" }
    $written = 'after the click '
    foreach ($letter in $written.ToCharArray()) { Send-Letter $window $letter }
    foreach ($round in 1..$Rounds) {
        # Longer than the pause that the program waits for.
        Start-Sleep -Milliseconds 1500
        $said = & $ws show 'Tasks/20260601-120000.md'
        if ($LASTEXITCODE -ne 0 -or "$said" -notlike 'On the screen:*') { throw "Round ${round}: nothing covered the page, so this proves nothing: $said" }
        # One round begins with Backspace, one with Enter, the others with a letter.
        $kind = $round % 3
        if ($kind -eq 1 -and $written) { Send-Key $window 8; $written = $written.Substring(0, $written.Length - 1) }
        if ($kind -eq 2) { Send-Key $window 13; $written += "`n" }
        foreach ($letter in "round$([char](96 + $round))abcdefghijklmnopqrstuvwxyz".ToCharArray()) { Send-Letter $window $letter; $written += $letter }
    }
    $late = Wait-Page $file $written
    '{0} times a page came over the one that was written on, and all {1} letters stand in the file, {2:n2} s after the last one' -f $Rounds, $written.Length, $late
} finally {
    Stop-Program $process
    # Only the folder that was made above.
    if ((Split-Path $folder -Leaf) -eq $name) { Remove-Trial $folder }
}
