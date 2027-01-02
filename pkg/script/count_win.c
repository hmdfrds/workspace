// How much a program takes with all that it has started. Tests: serve_tests.blood.
//
// A job object of Windows goes around it, and it is only for looking: to end all of it is the job of the one that Blood has around it, whose handle it keeps to itself (std/sys/process/capture.blood, 0.0.28). Windows lets one lie
// inside the other since Windows 8 (learn.microsoft.com, "Nested Jobs"). What a process in it starts is in it too, also when its parent has ended since.
//
// It is put there just after the start, and what the program has started before that is not in it: 5 ms late it was one process in 5 of 5 starts, 40 ms late the server itself behind a .cmd
// (workspace-evidence, docs/design/rounds/page-servers/trials-critic/race.txt). So whoever has a parent in it is put in as well, until nobody is left. That takes 13 to 83 ms at a start [measured on a busy computer].
// Windows refuses one that lies in a job of its own by then, as node does when it has started a child: that was so behind a .cmd from 80 to 150 ms on (the same folder, race-2.txt). Then nothing is counted, for a part of it would be a wrong number.
#include <stdint.h>
#include <stdlib.h>
#include <windows.h>
#include <psapi.h>
#include <tlhelp32.h>

// What could not be asked, and is no number.
#define UNKNOWN UINT64_MAX

// serve_win.c
uint64_t workspace_process_born(uint32_t pid);

static BOOL put(HANDLE job, DWORD pid) {
    HANDLE p = OpenProcess(PROCESS_SET_QUOTA | PROCESS_TERMINATE, FALSE, pid);
    BOOL in = p && AssignProcessToJobObject(job, p);
    if (p) CloseHandle(p);
    return in;
}

// Who is in it now. NULL: it could not be asked. The caller frees it.
static JOBOBJECT_BASIC_PROCESS_ID_LIST *members(HANDLE job) {
    for (DWORD most = 64; most <= 65536; most *= 4) {
        DWORD size = (DWORD)(sizeof(JOBOBJECT_BASIC_PROCESS_ID_LIST) + most * sizeof(ULONG_PTR));
        JOBOBJECT_BASIC_PROCESS_ID_LIST *all = malloc(size);
        if (!all) return NULL;
        if (QueryInformationJobObject(job, JobObjectBasicProcessIdList, all, size, NULL)) return all;
        DWORD why = GetLastError();
        free(all);
        if (why != ERROR_MORE_DATA) return NULL;
    }
    return NULL;
}

static BOOL has(const JOBOBJECT_BASIC_PROCESS_ID_LIST *all, DWORD pid) {
    for (DWORD i = 0; i < all->NumberOfProcessIdsInList; i++) if (all->ProcessIdList[i] == pid) return TRUE;
    return FALSE;
}

// One that has ended meanwhile cannot be put in either, and is missed by nobody.
static BOOL lives(DWORD pid) {
    HANDLE p = OpenProcess(SYNCHRONIZE, FALSE, pid);
    if (!p) return GetLastError() != ERROR_INVALID_PARAMETER;
    BOOL yes = WaitForSingleObject(p, 0) == WAIT_TIMEOUT;
    CloseHandle(p);
    return yes;
}

enum gathered { NOBODY, SOME, REFUSED };

// Puts those in whose parent is in it.
static enum gathered gather(HANDLE job) {
    enum gathered so_far = NOBODY;
    // First who runs, then who is in it: a child of a member that begins in between is in it already.
    HANDLE runs = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
    JOBOBJECT_BASIC_PROCESS_ID_LIST *all = members(job);
    if (!all || runs == INVALID_HANDLE_VALUE) so_far = REFUSED;
    PROCESSENTRY32W p = {.dwSize = sizeof p};
    for (BOOL one = so_far != REFUSED && Process32FirstW(runs, &p); one && so_far != REFUSED; one = Process32NextW(runs, &p)) {
        if (!has(all, p.th32ParentProcessID) || has(all, p.th32ProcessID)) continue;
        // Windows gives a number again. One that is older than its parent had another parent of this number. 0: the parent has just ended, and nobody can say.
        uint64_t parent = workspace_process_born(p.th32ParentProcessID);
        if (!parent || workspace_process_born(p.th32ProcessID) < parent) continue;
        if (put(job, p.th32ProcessID)) so_far = SOME;
        else if (lives(p.th32ProcessID)) so_far = REFUSED;
    }
    if (runs != INVALID_HANDLE_VALUE) CloseHandle(runs);
    free(all);
    return so_far;
}

// 0: it cannot be counted.
uint64_t workspace_job_around(uint32_t pid) {
    HANDLE job = CreateJobObjectW(NULL, NULL);
    if (!job) return 0;
    enum gathered last = put(job, pid) ? SOME : REFUSED;
    while (last == SOME) last = gather(job);
    if (last == NOBODY) return (uint64_t)(uintptr_t)job;
    CloseHandle(job);
    return 0;
}

void workspace_job_leave(uint64_t job) { CloseHandle((HANDLE)(uintptr_t)job); }

// What all its processes have taken of the processor since their start, also those that have ended, in units of 100 ns.
uint64_t workspace_job_time(uint64_t job) {
    JOBOBJECT_BASIC_ACCOUNTING_INFORMATION all = {0};
    if (!QueryInformationJobObject((HANDLE)(uintptr_t)job, JobObjectBasicAccountingInformation, &all, sizeof all, NULL)) return UNKNOWN;
    return (uint64_t)(all.TotalUserTime.QuadPart + all.TotalKernelTime.QuadPart);
}

// What only they have, in memory or put away on the disk, as in memory_win.c. In bytes.
uint64_t workspace_job_memory(uint64_t job) {
    JOBOBJECT_BASIC_PROCESS_ID_LIST *all = members((HANDLE)(uintptr_t)job);
    if (!all) return UNKNOWN;
    uint64_t sum = 0;
    for (DWORD i = 0; i < all->NumberOfProcessIdsInList; i++) {
        HANDLE p = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, FALSE, (DWORD)all->ProcessIdList[i]);
        PROCESS_MEMORY_COUNTERS_EX now = {.cb = sizeof now};
        if (p && K32GetProcessMemoryInfo(p, (PROCESS_MEMORY_COUNTERS *)&now, sizeof now)) sum += now.PrivateUsage;
        if (p) CloseHandle(p);
    }
    free(all);
    return sum;
}
