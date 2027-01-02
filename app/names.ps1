# Gives a report from `Crashes` the names of our functions where it has only numbers (#1327). Blood asks Windows for the names while the program dies, and now and then it gets none: in 7 of
# 1,920 deaths while the program started. The likely cause: when a library is loaded in that very moment, `SymRefreshModuleList` fails with 0xc0000004, for the list changed while it was read. That was
# measured beside it, and the reports themselves do not say why (workspace-evidence, docs/design/trials/1327-names-of-a-crash).
# So this asks later and from outside, as Breakpad and Windows' own reports of errors do it: the numbers are places in the file, and `workspace.pdb` beside the program knows them.
# `-Program` has to be the version that the first line of the report names, for another one has other places: that of a release, or the one that GitHub built. The names of Windows' own parts stay numbers.
# fault.ps1 tries it with each build.
param([Parameter(Mandatory)][string]$Report, [Parameter(Mandatory)][string]$Program)
$ErrorActionPreference = 'Stop'
Add-Type -Namespace Workspace -Name Names -UsingNamespace System.Text -MemberDefinition @'
[DllImport("dbghelp.dll", CharSet = CharSet.Unicode, SetLastError = true)] private static extern bool SymInitializeW(IntPtr of, string path, bool all);
[DllImport("dbghelp.dll", CharSet = CharSet.Unicode, SetLastError = true)] private static extern ulong SymLoadModuleExW(IntPtr of, IntPtr file, string image, string name, ulong at, uint size, IntPtr data, uint how);
[DllImport("dbghelp.dll", CharSet = CharSet.Unicode, SetLastError = true)] private static extern bool SymFromAddrW(IntPtr of, ulong at, out ulong past, IntPtr symbol);
[DllImport("dbghelp.dll", SetLastError = true)] private static extern bool SymGetModuleInfoW64(IntPtr of, ulong at, IntPtr module);
[DllImport("dbghelp.dll")] private static extern uint SymSetOptions(uint how);
[DllImport("dbghelp.dll", SetLastError = true)] private static extern bool SymCleanup(IntPtr of);

private static Exception Said(string what) { return new System.ComponentModel.Win32Exception(Marshal.GetLastWin32Error(), what + " gives 0x" + Marshal.GetLastWin32Error().ToString("x")); }

// Where in the file a place of the program lies, or -1 (Microsoft Learn, "PE Format", "Section Table").
private static int InFile(byte[] file, uint place) {
    int pe = BitConverter.ToInt32(file, 0x3c), sections = pe + 24 + BitConverter.ToUInt16(file, pe + 20);
    for (int s = sections; s < sections + 40 * BitConverter.ToUInt16(file, pe + 6); s += 40) {
        uint from = BitConverter.ToUInt32(file, s + 12);
        if (from <= place && place < from + BitConverter.ToUInt32(file, s + 16)) return (int)(place - from + BitConverter.ToUInt32(file, s + 20));
    }
    return -1;
}

// Where the function begins in which this place is, or 0 when the program does not say it: a function that keeps nothing on the stack has no entry in the table, and an entry can be a later piece
// of a function ("x64 exception handling", "struct RUNTIME_FUNCTION" and "Chained unwind info structures"). The table is read here, for `SymFunctionTableAccess64` gives nothing for a program that
// does not run.
private static ulong BeginOf(byte[] file, ulong place) {
    int table = BitConverter.ToInt32(file, 0x3c) + 24 + 136;   // the fourth directory of a program with 64 bits
    int first = InFile(file, BitConverter.ToUInt32(file, table));
    for (int f = first; f < first + BitConverter.ToInt32(file, table + 4); f += 12) {
        uint begin = BitConverter.ToUInt32(file, f), unwind = BitConverter.ToUInt32(file, f + 8);
        if (place < begin || place >= BitConverter.ToUInt32(file, f + 4)) continue;
        return unwind == 0 || (unwind & 1) != 0 || (file[InFile(file, unwind)] & 0x20) != 0 ? 0 : begin;
    }
    return 0;
}

// A name as Blood writes it: `blood$<name>$<hash>` is cut to the name, and no name has more than 256 letters.
private static string Cut(string raw) {
    string name = raw.StartsWith("_blood$", StringComparison.Ordinal) ? raw.Substring(1) : raw;
    int end = name.LastIndexOf('$');
    if (name.StartsWith("blood$", StringComparison.Ordinal) && end > 6) name = name.Substring(6, end - 6);
    return name.Length > 256 ? name.Substring(0, 256) : name;
}

// For each place in the program its function and how far behind its beginning, or null. This is Blood's own rule (compiler/llvm/llvm_crash_unwind.blood, v0.0.28: `push_win_pdata_fn_start`,
// `push_win_sym_lookup`, `push_blood_demangle_ir`), so a report gets the names that it would have had. The nearest name before a place can be that of another function: it counts when the
// function does not begin behind it, and only within 4 MiB. `faults` are the places that failed; all others are where a call comes back to, which can lie behind the end of the function that called,
// so the byte before is asked for.
public static string[] Of(string program, string folder, ulong[] places, ulong[] faults) {
    // Any number that is no other session of this process will do, for no process is looked at (Microsoft Learn, "SymInitializeW": "a unique, non-zero value").
    IntPtr session = new IntPtr(0x1327);
    SymSetOptions(0);   // the names as they are: SYMOPT_UNDNAME takes a "_" from their beginning
    if (!SymInitializeW(session, folder, false)) throw Said("SymInitializeW");
    // SYMBOL_INFOW has 88 bytes, and the name stands in its last two and behind them. IMAGEHLP_MODULEW64 has 3264, and 3 in its `SymType` is SymPdb.
    const int SIZE = 88, NAME = 84, LETTERS = 512, MODULE = 3264, SYM_TYPE = 32;
    IntPtr symbol = Marshal.AllocHGlobal(SIZE + LETTERS * 2), module = Marshal.AllocHGlobal(MODULE);
    try {
        ulong at = SymLoadModuleExW(session, IntPtr.Zero, program, null, 0, 0, IntPtr.Zero, 0);
        if (at == 0) throw Said("SymLoadModuleExW");
        for (int b = 0; b < MODULE; b += 4) Marshal.WriteInt32(module, b, 0);
        Marshal.WriteInt32(module, 0, MODULE);
        if (!SymGetModuleInfoW64(session, at, module)) throw Said("SymGetModuleInfoW64");
        if (Marshal.ReadInt32(module, SYM_TYPE) != 3) throw new Exception("The workspace.pdb in " + folder + " does not belong to the program beside it");
        byte[] file = System.IO.File.ReadAllBytes(program);
        var all = new string[places.Length];
        for (int n = 0; n < places.Length; n++) {
            for (int b = 0; b < SIZE; b += 4) Marshal.WriteInt32(symbol, b, 0);
            Marshal.WriteInt32(symbol, 0, SIZE);
            Marshal.WriteInt32(symbol, 80, LETTERS);   // MaxNameLen
            ulong asked = Array.IndexOf(faults, places[n]) >= 0 ? places[n] : places[n] - 1, before;
            if (!SymFromAddrW(session, at + asked, out before, symbol)) continue;
            ulong begin = asked - before, past = places[n] - begin;
            if (begin >= BeginOf(file, asked) && past < 0x400000) all[n] = Cut(Marshal.PtrToStringUni(symbol + NAME)) + " + 0x" + past.ToString("x");
        }
        return all;
    } finally { Marshal.FreeHGlobal(symbol); Marshal.FreeHGlobal(module); SymCleanup(session); }
}
'@

$file = (Resolve-Path -LiteralPath $Program).Path
$folder = Split-Path $file
if (-not (Test-Path -LiteralPath (Join-Path $folder 'workspace.pdb'))) { throw "There is no workspace.pdb beside $file" }
$lines = @(Get-Content -LiteralPath $Report)
$version = "Workspace $((Get-Content -LiteralPath (Join-Path $folder 'version.txt')).Trim())"
if ($lines[0] -cne $version) { throw "The report is of '$($lines[0])', and the program is '$version'" }
$numbered = '^(\s*#\d+ )workspace\.exe\+0x([0-9a-f]+)( \(0x([0-9a-f]+)\))$'
$places = [Collections.Generic.List[uint64]]::new(); $faults = [Collections.Generic.List[uint64]]::new()
$fault = ''
foreach ($line in $lines) {
    # Where the program failed. An older crash can stand before this one (pkg/desktop/crash.blood), and each has such a line above its places.
    if ($line -match '^blood crash: .* pc=0x([0-9a-f]+)\b') { $fault = $Matches[1] }
    if ($line -match $numbered) {
        $place = [Convert]::ToUInt64($Matches[2], 16)
        $places.Add($place)
        if ($Matches[4] -ceq $fault) { $faults.Add($place) }
    }
}
$names = [Workspace.Names]::Of($file, $folder, $places, $faults)
$n = 0
foreach ($line in $lines) {
    if ($line -match $numbered) {
        $name = $names[$n++]
        if ($name) { $line = "$($Matches[1])$name$($Matches[3])" }
    }
    $line
}
