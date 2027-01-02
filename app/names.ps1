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
[DllImport("dbghelp.dll")] private static extern uint SymSetOptions(uint how);
[DllImport("dbghelp.dll", SetLastError = true)] private static extern bool SymCleanup(IntPtr of);

private static Exception Said(string what) { return new System.ComponentModel.Win32Exception(Marshal.GetLastWin32Error(), what + " gives 0x" + Marshal.GetLastWin32Error().ToString("x")); }

// Where the function begins in which this place is, or -1: the program has a table of them (Microsoft Learn, "PE Format", "The .pdata Section"). `SymFunctionTableAccess64` gives nothing for a
// program that does not run.
private static long BeginOf(byte[] file, ulong place) {
    int pe = BitConverter.ToInt32(file, 0x3c), options = pe + 24, sections = options + BitConverter.ToUInt16(file, pe + 20);
    uint table = BitConverter.ToUInt32(file, options + 136), size = BitConverter.ToUInt32(file, options + 140);   // the fourth directory of a program with 64 bits
    for (int s = sections; s < sections + 40 * BitConverter.ToUInt16(file, pe + 6); s += 40) {
        uint from = BitConverter.ToUInt32(file, s + 12);
        if (table < from || table >= from + BitConverter.ToUInt32(file, s + 16)) continue;
        int first = (int)(table - from + BitConverter.ToUInt32(file, s + 20));
        for (int f = first; f < first + size; f += 12) if (BitConverter.ToUInt32(file, f) <= place && place < BitConverter.ToUInt32(file, f + 4)) return BitConverter.ToUInt32(file, f);
    }
    return -1;
}

// For each place in the program its function and how far behind its beginning, or null. The nearest name before a place can be that of another function, so it counts only when that function
// begins there, as in Blood (compiler/llvm/llvm_crash_unwind.blood, v0.0.28).
public static string[] Of(string program, string folder, ulong[] places) {
    // Any number that is no other session of this process will do, for no process is looked at (Microsoft Learn, "SymInitializeW": "a unique, non-zero value").
    IntPtr session = new IntPtr(0x1327);
    SymSetOptions(0);   // the names as they are: SYMOPT_UNDNAME takes a "_" from their beginning
    if (!SymInitializeW(session, folder, false)) throw Said("SymInitializeW");
    // SYMBOL_INFOW has 88 bytes, and the name stands in its last two and behind them.
    const int SIZE = 88, NAME = 84, LETTERS = 1000;
    IntPtr symbol = Marshal.AllocHGlobal(SIZE + LETTERS * 2);
    try {
        ulong at = SymLoadModuleExW(session, IntPtr.Zero, program, null, 0, 0, IntPtr.Zero, 0);
        if (at == 0) throw Said("SymLoadModuleExW");
        byte[] file = System.IO.File.ReadAllBytes(program);
        var all = new string[places.Length];
        for (int n = 0; n < places.Length; n++) {
            for (int b = 0; b < SIZE; b += 4) Marshal.WriteInt32(symbol, b, 0);
            Marshal.WriteInt32(symbol, 0, SIZE);
            Marshal.WriteInt32(symbol, 80, LETTERS);   // MaxNameLen
            ulong past;
            if (SymFromAddrW(session, at + places[n], out past, symbol) && (long)(places[n] - past) == BeginOf(file, places[n])) all[n] = Marshal.PtrToStringUni(symbol + NAME) + " + 0x" + past.ToString("x");
        }
        return all;
    } finally { Marshal.FreeHGlobal(symbol); SymCleanup(session); }
}
'@

$file = (Resolve-Path -LiteralPath $Program).Path
$folder = Split-Path $file
if (-not (Test-Path -LiteralPath (Join-Path $folder 'workspace.pdb'))) { throw "There is no workspace.pdb beside $file" }
$lines = @(Get-Content -LiteralPath $Report)
$version = "Workspace $((Get-Content -LiteralPath (Join-Path $folder 'version.txt')).Trim())"
if ($lines[0] -cne $version) { throw "The report is of '$($lines[0])', and the program is '$version'" }
$numbered = '^(\s*#\d+ )workspace\.exe\+0x([0-9a-f]+)( .*)?$'
$places = [uint64[]]@($lines | ForEach-Object { if ($_ -match $numbered) { [Convert]::ToUInt64($Matches[2], 16) } })
$names = [Workspace.Names]::Of($file, $folder, $places)
$n = 0
foreach ($line in $lines) {
    if ($line -match $numbered) {
        $name = $names[$n++]
        if ($name) { $line = "$($Matches[1])$name$($Matches[3])" }
    }
    $line
}
