# A custom page in the finished program (#1057, #1076, #1089, #1181, #1182, docs/design/pages.md): an agent writes one, puts it to use, asks it and lets it act with ws.exe, and opencode's own engine runs it. The tests
# of the parts stop before the pipe and the built programs. Red when an answer is another one, when the door is closed to "stop" because questions that hang have taken all its
# places, when something of a page is still there after the window was closed, when an act in whose middle the program was killed happens twice or is not told as unknown, when what the page remembers is not whole then (#1089), when what that program had in the temporary folder is still there after the next start (#1195), when an answer of 12 MB is not whole or holds the window (#1181), when a server that a page has started is not there after its act, or still there after it was stopped and after the program was closed or killed (#1195), or when a page that asks Workspace for the tasks hears something else than a terminal, or when another page cannot work through it (#1182). It opens a real
# window, so GitHub runs it.
param([string]$Program = "$PSScriptRoot/../target/Workspace/workspace.exe", [int]$Most = 5)
$ErrorActionPreference = 'Stop'
. "$PSScriptRoot/window.ps1"

$ws = Join-Path (Split-Path $Program) 'ws.exe'
$name = "pages-$PID"
$top = Join-Path ([IO.Path]::GetTempPath()) $name
$folder, $shop, $page = "$top/workspace", "$top/code/shop", "$top/workspace/Custom/shop"
$null = New-Item -ItemType Directory $page, "$folder/Custom/desk", $shop, "$folder/Tasks"
[IO.File]::WriteAllText("$folder/Tasks/bank.md", "# Call the bank`n`nBefore noon`n")
[IO.File]::WriteAllText("$shop/orders.js", "export const VAT = 0.2`n")
# A server as Maven and npm start one: a script of cmd.exe, and below it the process that listens.
[IO.File]::WriteAllText("$shop/server.js", "require('http').createServer((_, to) => { to.setHeader('Content-Type', 'text/plain'); to.end('from the shop') }).listen(+process.argv[2], '127.0.0.1', () => console.log('listens'))`n")
[IO.File]::WriteAllText("$shop/serve.cmd", "@node server.js %1`r`n")
git -C $shop init -q -b main
git -C $shop add -A
git -C $shop -c user.name=Ana -c user.email=ana@example.org commit -qm 'The tax'
if ($LASTEXITCODE -ne 0) { throw 'No project was made' }
@{ window = Get-Place; projects = @("$top/code") } | ConvertTo-Json | Set-Content "$folder/settings.json"
$env:WORKSPACE_FOLDER = $folder

$code = @'
import { appendFileSync } from 'node:fs'
import { first } from './words'
export default {
  about: 'What is new in the shop',
  asks: {
    newest: {
      about: 'The newest change of a project',
      takes: { project: 'text', loud: 'yesno?' },
      async run({ project, loud }: { project: string, loud?: boolean }, ws) {
        const r = await ws.run(['git', 'log', '-1', '--format=%s'], { in: project })
        if (r.code !== 0) throw new Error(r.errors)
        return first(r.text) + (loud ? '!' : '')
      },
    },
    hangs: { about: 'Never answers', run: () => new Promise(() => {}) },
    next: { about: 'The first task', run: async (_, ws) => { const { tasks, missing } = await ws.ask('tasks'); return tasks.length + ' ' + (tasks[0]?.title ?? 'nothing') + ' ' + missing.length } },
    long: { about: 'So many MB', takes: { mb: 'number' }, run: ({ mb }: { mb: number }) => 'Begin\n' + 'A "row" x\n'.repeat(mb * 100_000) },
    counted: { about: 'How often', run: async (_, ws) => String((await ws.read()).n ?? 0) },
  },
  acts: {
    note: { about: 'Writes it down', takes: { text: 'text' }, run({ text }: { text: string }, ws) { appendFileSync(ws.here + '/notes.txt', text + ';'); return 'Wrote ' + text } },
    finish: { about: 'Ticks it', takes: { address: 'text' }, async run({ address }: { address: string }, ws) { const { version } = await ws.ask('tasks inspect', { address }); return (await ws.do('tasks tick', { address, version })).text } },
    count: { about: 'Counts', run: (_, ws) => ws.change(d => String(d.n = (d.n ?? 0) + 1)) },
    up: { about: 'Starts the server', takes: { port: 'number' }, run: ({ port }: { port: number }, ws) => ws.start('api', ['./serve', port], { in: 'shop', ready: port }) },
    half: { about: 'Begins, and saves without end', async run(_, ws) { appendFileSync(ws.here + '/notes.txt', 'half;'); for (;;) await ws.change(d => { d.n = (d.n ?? 0) + 1; d.all = Array(50000).fill(d.n) }) } },
  },
}
'@
[IO.File]::WriteAllText("$page/words.ts", "export const first = (text: string) => text.split('\n')[0]`n")
[IO.File]::WriteAllText("$page/actions.ts", $code)
# A second page, which has nothing of its own and works through the first.
$through = @'
export default {
  about: 'Works through the shop',
  asks: { next: { about: 'What the shop says', run: async (_, ws) => 'The shop says: ' + await ws.ask('shop/next') } },
  acts: { finish: { about: 'Lets the shop tick it', takes: { address: 'text' }, run: async ({ address }: { address: string }, ws) => 'The shop says: ' + await ws.do('shop/finish@1', { address }) } },
}
'@
[IO.File]::WriteAllText("$folder/Custom/desk/actions.ts", $through)

# Says it, and holds what comes back against what was expected: the exit code, and words that are in it.
function Ask([string[]]$Words, [int]$Code, [string]$Has) {
    $clock = [Diagnostics.Stopwatch]::StartNew()
    $said = (& $ws @Words 2>&1 | Out-String).Trim()
    $took = $clock.Elapsed.TotalSeconds
    if ($LASTEXITCODE -ne $Code -or -not $said.Contains($Has)) { throw "ws $Words ended with $LASTEXITCODE and not ${Code}: $said" }
    Write-Host ('{0,5:n2} s  ws {1}' -f $took, ($Words -join ' '))
    [pscustomobject]@{ said = $said; took = $took }
}
# Starts the server of the page. Whoever asks hears within 20 s, and then the answer is how far the run is, with its number: the first start of node on a fresh machine of GitHub took longer than that (#1302).
# A port that was open before we asked again, and that the program still does not see after its 20 s, is a fault of the program and not a slow node.
function Start-Api {
    $clock = [Diagnostics.Stopwatch]::StartNew()
    $words = 'pages', 'do', 'shop', '1', 'up', "port=$port"
    while ($true) {
        $open = Test-Port
        $said = (& $ws @words 2>&1 | Out-String).Trim()
        if ($LASTEXITCODE -eq 0 -and $said.Contains('api is up.')) { break }
        if ($open -and $said.Contains('nobody listens at port')) { throw "Somebody has listened at port $port since before this was asked: $said" }
        if ($LASTEXITCODE -ne 1 -or $said -notmatch '(?s)^Run (\d+) \(shop up\) .*Get its answer with ws pages run \1[,.]' -or $clock.Elapsed.TotalSeconds -gt 120) { throw "The server is not up after $($clock.Elapsed.TotalSeconds) s: $said" }
        $words = 'pages', 'run', $Matches[1]
        Write-Host "        $said"
    }
    Write-Host ('{0,5:n2} s  ws pages do shop 1 up port={1}' -f $clock.Elapsed.TotalSeconds, $port)
}
# While a page may be writing to it: one that is only shared for reading would make its write fail.
function Read-Notes {
    $file = [IO.File]::Open("$page/notes.txt", 'OpenOrCreate', 'Read', 'ReadWrite')
    try { [IO.StreamReader]::new($file).ReadToEnd() } finally { $file.Dispose() }
}
# What the Workspace of this trial has in the temporary folder once a page has run, and what one that was killed has left there (pkg/files/room.blood). Always inside @(): a function gives one folder as a text, and the
# first of a text is a letter.
$rooms = Join-Path ([IO.Path]::GetTempPath()) 'Workspace'
$others = @(Get-ChildItem $rooms -Directory -Force -ErrorAction Ignore | ForEach-Object FullName)
function Get-Rooms { @(Get-ChildItem $rooms -Directory -Force | ForEach-Object FullName | Where-Object { $_ -notin $others -and (Test-Path "$_/pages/hand.mjs") }) }
function Get-Hands { @(Get-CimInstance Win32_Process | Where-Object { $_.CommandLine -like '*hand.mjs*' -and $_.CommandLine -like "*$name*" }) }

# A port that nobody has, and whether somebody listens there.
$free = [Net.Sockets.TcpListener]::new([Net.IPAddress]::Loopback, 0); $free.Start(); $port = $free.LocalEndpoint.Port; $free.Stop()
function Test-Port { @([Net.NetworkInformation.IPGlobalProperties]::GetIPGlobalProperties().GetActiveTcpListeners() | Where-Object Port -eq $port).Count -gt 0 }
function Wait-Free([string]$After) {
    $clock = [Diagnostics.Stopwatch]::StartNew()
    while (Test-Port) { if ($clock.Elapsed.TotalSeconds -gt 5) { throw "The server still listens after $After" }; Start-Sleep -Milliseconds 100 }
}

# Until the projects are known, which are looked for after the window is there.
function Wait-Projects {
    $clock = [Diagnostics.Stopwatch]::StartNew()
    while ($true) {
        $said = (& $ws projects 2>&1 | Out-String)
        if ($LASTEXITCODE -eq 0 -and $said -like '*shop*') { break }
        if ($clock.Elapsed.TotalSeconds -gt 60) { throw "Nobody knows the project: $said" }
        Start-Sleep -Milliseconds 100
    }
}

$process = Start-Process $Program -PassThru
try {
    $window = Wait-Window $process
    Wait-Projects
    $null = Ask @('pages') 0 'nobody has put it to use yet'
    $null = Ask @('pages', 'use', 'shop', 'I want to see what is new') 0 'shop is in use as version 1.'
    $room = @(Get-Rooms)
    if ($room.Count -ne 1) { throw "The program has $($room.Count) folders for what runs, and not one" }
    $null = Ask @('pages', 'ask', 'shop', 'newest', 'project=shop') 0 'The tax'
    $null = Ask @('pages', 'ask', 'shop', 'newest', 'project=shop', 'loud=yes') 0 'The tax!'
    $null = Ask @('pages', 'ask', 'shop', 'newest', 'project=none') 1 'There is no project "none"'
    # A change that does not load names its line, and what is in use stays.
    [IO.File]::WriteAllText("$page/actions.ts", $code.Replace("about: 'Never answers',", "about: 'Never answers' * ,"))
    $null = Ask @('pages', 'use', 'shop', 'Better') 1 'actions.ts:15'
    $null = Ask @('pages', 'ask', 'shop', 'newest', 'project=shop') 0 'The tax'

    # An act is for the version that was read, and stands in the list with who it was.
    $null = Ask @('pages', 'do', 'shop', '7', 'note', 'text=a') 1 'shop is version 1 now, and not 7'
    $env:AI_AGENT = 'claude-code_2-1-358_agent'
    $null = Ask @('pages', 'do', 'shop', '1', 'note', 'text=a') 0 'Wrote a'
    $env:AI_AGENT = ''
    $null = Ask @('pages', 'about', 'shop') 0 'shop 1 note text=a, by claude-code: done. Wrote a'

    # It asks Workspace as the terminal does, and the terminal sees what it has changed.
    $null = Ask @('pages', 'ask', 'shop', 'next') 0 '1 Call the bank 0'
    # Another page asks it, and lets it tick the task. The list of the page that did it says for whom and through which page.
    $null = Ask @('pages', 'use', 'desk', 'I want it through the shop') 0 'desk is in use as version 1.'
    $null = Ask @('pages', 'ask', 'desk', 'next') 0 'The shop says: 1 Call the bank 0'
    $null = Ask @('pages', 'do', 'desk', '1', 'finish', 'address=Tasks/bank.md') 0 'The shop says: Done.'
    $null = Ask @('pages', 'about', 'shop') 0 'shop 1 finish address=Tasks/bank.md, by a terminal, through desk finish: done.'
    if (-not [IO.File]::ReadAllText("$folder/Tasks/bank.md").Contains('done: yes (AI)')) { throw 'The page says that it is done, and the file does not' }
    $null = Ask @('pages', 'ask', 'shop', 'next') 0 '0 nothing 0'

    # A server stays when its act is over, whoever asks for the list sees it, and its number ends it with all that it has started.
    Start-Api
    if ((Invoke-WebRequest "http://127.0.0.1:$port/" -UseBasicParsing).Content -ne 'from the shop') { throw 'The server says something else' }
    $list = Ask @('pages') 0 " at port $port, started by a terminal."
    if ($list.said -notmatch '(\d+)  shop api: up for ') { throw "The list does not name the server: $($list.said)" }
    $server = $Matches[1]
    $null = Ask @('pages', 'run', $server) 0 'listens'
    $null = Ask @('pages', 'stop', $server) 0 'api of shop is down.'
    if (Test-Port) { throw 'It is told as down, and its port is not free' }
    Start-Api

    # A long answer comes whole, letter for letter, and the window goes on meanwhile. Three others ask at the same time, as agents do. 12 MB with their JSON are just below the 16 MB that a page may say at once.
    $null = New-Item -ItemType Directory "$top/said"
    $pauses = @{}
    foreach ($mb in 0, 5, 12) {
        $want = "Begin`n" + ("A `"row`" x`n" * ($mb * 100000))
        # Three times, and the shortest counts: what the answer itself holds up comes every time, and what the machine does beside it does not.
        $pauses[$mb] = (1..3 | ForEach-Object {
            [Workspace.Screen]::WatchPauses($window)
            $begun = @(Start-Process $ws 'pages', 'ask', 'shop', 'long', "mb=$mb" -PassThru -WindowStyle Hidden -RedirectStandardOutput "$top/said/long" -RedirectStandardError "$top/said/long.err")
            $begun += 1..3 | ForEach-Object { Start-Process $ws 'tasks' -PassThru -WindowStyle Hidden -RedirectStandardOutput "$top/said/tasks$_" -RedirectStandardError "$top/said/tasks$_.err" }
            foreach ($p in $begun) { $null = $p.Handle }    # Else its exit code is lost.
            foreach ($p in $begun) { if (-not $p.WaitForExit(60000)) { throw "An answer of $mb MB, or what was asked beside it, is not there after a minute" } }
            [Workspace.Screen]::LongestPause()
            if (@($begun | Where-Object { $_.ExitCode -ne 0 }).Count) { throw "Beside an answer of $mb MB somebody heard no: $(Get-Content "$top/said/*.err" -Raw)" }
            if ([IO.File]::ReadAllText("$top/said/long").Replace("`r", '').TrimEnd() -cne $want.TrimEnd()) { throw "The answer of $mb MB came as another one" }
        } | Measure-Object -Minimum).Minimum
        Write-Host ('{0,5:n0} ms  the longest pause of the window, with an answer of {1} MB' -f $pauses[$mb], $mb)
        # [choice] A tenth of a second more than without one: what somebody types stays fluent (#1181).
        if ($pauses[$mb] - $pauses[0] -gt 100) { throw "An answer of $mb MB held the window for $($pauses[$mb]) ms, and a short one for $($pauses[0]) ms" }
    }

    # Six agents ask what hangs. The door has four places, and still somebody can end it at once.
    $callers = 1..6 | ForEach-Object { Start-Process $ws 'pages', 'ask', 'shop', 'hangs' -PassThru -WindowStyle Hidden -RedirectStandardError "$top/said/$_" -RedirectStandardOutput "$top/said/$_.out" }
    $clock = [Diagnostics.Stopwatch]::StartNew()
    do {
        if ($clock.Elapsed.TotalSeconds -gt 10) { throw 'Six ask, and after 10 s four of them have not heard a number' }
        Start-Sleep -Milliseconds 50
        $runs = @(Get-ChildItem "$top/said/?" | ForEach-Object { if ((Get-Content $_ -Raw) -match '^Run (\d+) \(shop hangs\)') { $Matches[1] } })
    } while ($runs.Count -lt 4)
    $stop = Ask @('pages', 'stop', $runs[0]) 0 'was stopped'
    if ($stop.took -gt $Most) { throw "To stop a run took $($stop.took) s" }
    $null = Ask @('pages', 'ask', 'shop', 'newest', 'project=shop') 1 'waits for its turn behind run'
    # What answered before rests for 30 s and then goes: the process of the other page, and the one that the shop had for it (IDLE_MS, pkg/pages/turns.blood). What hangs stays.
    $clock = [Diagnostics.Stopwatch]::StartNew()
    while (($count = (Get-Hands).Count) -ne 4) { if ($clock.Elapsed.TotalSeconds -gt 35) { throw "After 35 s there are $count processes of the pages and not four" }; Start-Sleep -Milliseconds 500 }

    # Closed as a person closes it, with questions that hang: nothing of the page stays.
    Send-Message $window 0x10 0 0    # WM_CLOSE
    if (-not $process.WaitForExit(30000)) { throw 'The program does not close' }
    $clock = [Diagnostics.Stopwatch]::StartNew()
    while (Get-Hands) { if ($clock.Elapsed.TotalSeconds -gt 5) { throw "$((Get-Hands).Count) processes of the page are left" }; Start-Sleep -Milliseconds 100 }
    Wait-Free 'the program was closed'
    # Its lock may stay: when a worker does not come back in time the program ends at once, and the next start takes the folder away.
    if (Test-Path $room[0]) { $more = @(Get-ChildItem $room[0] -Force | Where-Object Name -ne 'lock'); if ($more) { throw "What ran is left: $($more.FullName)" } }
    'closed: nothing of the page is left'

    # The program is killed in the middle of an act, as when Windows ends it. Afterwards the act is unknown, and nobody does it a second time.
    $process = Start-Process $Program -PassThru
    $null = Wait-Window $process
    Wait-Projects
    Start-Api
    $caller = Start-Process $ws 'pages', 'do', 'shop', '1', 'half' -PassThru -WindowStyle Hidden -RedirectStandardError "$top/said/half" -RedirectStandardOutput "$top/said/half.out"
    $null = $caller.Handle    # Else its exit code is lost.
    $clock = [Diagnostics.Stopwatch]::StartNew()
    while ((Read-Notes) -ne 'a;half;') { if ($clock.Elapsed.TotalSeconds -gt 20) { throw 'The act does not begin' }; Start-Sleep -Milliseconds 50 }
    # It has saved a few times, and is most likely doing it now.
    while (-not (Test-Path "$page/data.before.json")) { if ($clock.Elapsed.TotalSeconds -gt 30) { throw 'The act does not save' }; Start-Sleep -Milliseconds 50 }
    Start-Sleep -Milliseconds 300
    $process.Kill()
    if (-not $caller.WaitForExit(10000) -or $caller.ExitCode -ne 3) { throw "Its caller heard $($caller.ExitCode) and not 3, unknown" }
    $clock = [Diagnostics.Stopwatch]::StartNew()
    while (Get-Hands) { if ($clock.Elapsed.TotalSeconds -gt 5) { throw "$((Get-Hands).Count) processes of the page are left after the program was killed" }; Start-Sleep -Milliseconds 100 }
    Wait-Free 'the program was killed'
    $data = [IO.File]::ReadAllText("$page/data.json") | ConvertFrom-Json
    if ($data.all.Count -ne 50000 -or @($data.all | Where-Object { $_ -ne $data.n }).Count) { throw "What the page remembers is not whole after save $($data.n)" }
    "killed after save $($data.n): the data is whole"
    $left = @(Get-Rooms)
    if ($left.Count -ne 1) { throw "The killed program has left $($left.Count) folders, and not one: then the next lines say nothing" }
    $process = Start-Process $Program -PassThru
    $null = Wait-Window $process
    Wait-Projects
    $null = Ask @('pages', 'ask', 'shop', 'counted') 0 "$($data.n)"
    $clock = [Diagnostics.Stopwatch]::StartNew()
    while (Test-Path $left[0]) { if ($clock.Elapsed.TotalSeconds -gt 10) { throw "What the killed program had is still there: $($left[0])" }; Start-Sleep -Milliseconds 100 }
    $room = @(Get-Rooms)
    # Had it cleared its own at the start, the page would have made the folder anew, without a lock.
    if ($room.Count -ne 1 -or -not (Test-Path "$($room[0])/lock")) { throw "The program that runs has lost its own folder: $room" }
    'what the killed program had is cleared'
    $null = Ask @('pages', 'do', 'shop', '1', 'count') 0 "$($data.n + 1)"
    $null = Ask @('pages', 'about', 'shop') 0 'shop 1 half, by a terminal: nobody knows how it ended'
    $null = Ask @('pages', 'do', 'shop', '1', 'note', 'text=b') 0 'Wrote b'
    $notes = Read-Notes
    if ($notes -ne 'a;half;b;') { throw "Something was done twice or not at all: $notes" }
    'killed in the middle of an act: unknown, and done once'
} finally {
    Stop-Program $process
    # Only the folder that was made above.
    if ((Split-Path $top -Leaf) -eq $name) { Remove-Trial $top }
}
# Else this ends with the code of the last call, and some of them are meant to be refused.
exit 0
