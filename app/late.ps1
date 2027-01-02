# The check that tells a late letter from a lost one (`Wait-Page` in window.ps1, #1179) is tried itself, with files made by hand: when it stops finding a lost letter, every other
# trial of typing stays green. Each case gives what is in the file at the end and what has to be said about it. It needs no program and takes a few seconds.
$ErrorActionPreference = 'Stop'
. "$PSScriptRoot/window.ps1"

$file = Join-Path ([IO.Path]::GetTempPath()) "late-$PID.md"
$typed = 'one two three four five six seven'
function Test-Lost([string]$What, [string]$There, [string]$Said) {
    [IO.File]::WriteAllText($file, $There)
    $fault = ''
    try { $null = Wait-Page $file $typed 0.3 } catch { $fault = "$_" }
    if (-not $fault.EndsWith($Said)) { throw "${What}: it has to say '$Said', and says '$fault'" }
    "$What is told"
}
try {
    Test-Lost 'One lost letter' 'one two tree four five six seven' "32 of 33. The first other one is number 10. Typed from there: 'h'. In the file: ''."
    Test-Lost 'The lost last letter' 'one two three four five six seve' "32 of 33. The first other one is number 33. Typed from there: 'n'. In the file: ''."
    Test-Lost 'The first of two lost letters' 'one wo three four five six sven' "31 of 33. The first other one is number 5. Typed from there: 'two three four five ...'. In the file: 'wo three four five s...'."
    Test-Lost 'Another order' 'one two three fuor five six seven' "33 of 33. The first other one is number 16. Typed from there: 'ou'. In the file: 'uo'."
    Test-Lost 'A letter that came twice' 'one two three four five six sevven' "34 of 33. The first other one is number 32. Typed from there: ''. In the file: 'v'."
    Test-Lost 'A large letter in place of a small one' 'one two three Four five six seven' "33 of 33. The first other one is number 15. Typed from there: 'f'. In the file: 'F'."
    Test-Lost 'An empty page' '' "0 of 33. The first other one is number 1. Typed from there: 'one two three four f...'. In the file: ''."

    # Letters that are there already, with the line ends of Windows.
    [IO.File]::WriteAllText($file, "$typed`r`nthe end`r`n")
    $soon = Wait-Page $file "$typed`nthe end" 5
    if ($soon -gt 1) { throw "Letters that were there already took $soon s" }

    # The program holds the page while it puts a new one in its place, with the right to delete it, and the page can be read all the same.
    $held = [IO.FileStream]::new($file, 'Open', 'Read', 'ReadWrite, Delete', 4096, 'DeleteOnClose')
    try { if ((Read-Page $file) -cne "$typed`nthe end") { throw 'A page that the program holds was read as another one' } } finally { $held.Dispose() }

    # Late ones: somebody writes into the page for two seconds, and only the last time it has all letters. Nobody keeps the other from the file.
    [IO.File]::WriteAllText($file, 'one')
    $writer = Start-ThreadJob -ArgumentList $file, $typed {
        param($file, $typed)
        $ErrorActionPreference = 'Stop'
        $clock = [Diagnostics.Stopwatch]::StartNew()
        $times = 0
        do {
            $last = $clock.Elapsed.TotalSeconds -gt 2
            $to = [IO.StreamWriter]::new([IO.FileStream]::new($file, 'Create', 'Write', 'ReadWrite, Delete'))
            try { $to.Write($(if ($last) { $typed } else { "one $times" })) } finally { $to.Dispose() }
            $times++
        } until ($last)
        $times
    }
    $late = Wait-Page $file $typed 20
    $times = Receive-Job $writer -Wait -AutoRemoveJob
    if ($late -lt 1) { throw "Letters that came after two seconds were told after $late s" }
    'Late letters are only late: after {0:n2} s, and the page was written {1:n0} times meanwhile' -f $late, $times
} finally {
    Remove-Item -LiteralPath $file -ErrorAction Ignore
}
