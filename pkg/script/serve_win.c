// Who listens at a port of this computer, and since when that program is there. Tests: serve_tests.blood.
//
// The table of Windows is read, and nobody knocks: a server of Node on "localhost" listens on ::1 alone, and a knock at 127.0.0.1 would say no (workspace-evidence, docs/design/rounds/page-servers/b.md, part 2).
// One look took 0.15 ms there. It also says whose port it is.
#include <winsock2.h>
#include <ws2tcpip.h>
#include <windows.h>
#include <iphlpapi.h>
#include <stdint.h>
#include <stdlib.h>
#include <string.h>

// When it was started, in the time of Windows. 0: it is no more, or belongs to somebody else and nobody may know.
uint64_t workspace_process_born(uint32_t pid) {
    HANDLE p = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, FALSE, pid);
    if (!p) return 0;
    FILETIME born = {0}, ended, kernel, user;
    uint64_t at = GetProcessTimes(p, &born, &ended, &kernel, &user) ? (uint64_t)born.dwHighDateTime << 32 | born.dwLowDateTime : 0;
    CloseHandle(p);
    return at;
}

// All that listen, for IPv4 or IPv6. NULL: nobody can say.
static void *table(ULONG family) {
    // The table can grow between the question for its size and the next one.
    DWORD size = 16384;
    for (int tries = 0; tries < 8; tries++) {
        void *all = malloc(size);
        if (!all) return NULL;
        DWORD said = GetExtendedTcpTable(all, &size, FALSE, family, TCP_TABLE_OWNER_PID_LISTENER, 0);
        if (said == NO_ERROR) return all;
        free(all);
        if (said != ERROR_INSUFFICIENT_BUFFER) return NULL;
        size += 4096;
    }
    return NULL;
}

// Puts one that listens to its side. Of a process whose time nobody may know it is taken that it was there before: it belongs to somebody else, as a service does.
// But 4 is Windows itself, which listens for all programs that leave that to http.sys, as HttpListener of .NET does. Nobody can say for whom. The port was free before the start, so it is taken as ours.
static void sort(uint32_t pid, uint64_t born, uint32_t *own, uint32_t *older) {
    uint64_t at = born && pid != 4 ? workspace_process_born(pid) : UINT64_MAX;
    uint32_t *side = !at || at < born ? older : own;
    if (!*side) *side = pid;
}

// Who listens at this port: in the lower half the number of a process that came after `born`, in the upper half one that was there before. 0: nobody. With 0 as `born` nobody was there before.
uint64_t workspace_port_listens(uint32_t port, uint64_t born) {
    uint32_t own = 0, older = 0;
    u_short wanted = htons((u_short)port);
    MIB_TCPTABLE_OWNER_PID *four = table(AF_INET);
    for (DWORD i = 0; four && i < four->dwNumEntries; i++) if ((u_short)four->table[i].dwLocalPort == wanted) sort(four->table[i].dwOwningPid, born, &own, &older);
    free(four);
    MIB_TCP6TABLE_OWNER_PID *six = table(AF_INET6);
    for (DWORD i = 0; six && i < six->dwNumEntries; i++) if ((u_short)six->table[i].dwLocalPort == wanted) sort(six->table[i].dwOwningPid, born, &own, &older);
    free(six);
    return (uint64_t)older << 32 | own;
}

// "java.exe", in UTF-8. Gives its length, and 0 when nobody may know.
uint32_t workspace_process_name(uint32_t pid, uint8_t *into, uint32_t room) {
    HANDLE p = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, FALSE, pid);
    if (!p) return 0;
    wchar_t path[1024];
    DWORD size = 1024;
    BOOL known = QueryFullProcessImageNameW(p, 0, path, &size);
    CloseHandle(p);
    if (!known) return 0;
    wchar_t *name = wcsrchr(path, L'\\');
    name = name ? name + 1 : path;
    int n = WideCharToMultiByte(CP_UTF8, 0, name, (int)wcslen(name), (char *)into, (int)room, NULL, NULL);
    return n > 0 ? (uint32_t)n : 0;
}
