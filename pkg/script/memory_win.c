// Ends a process that takes more memory than it may, and only that one: what it starts may take more. Tests: memory_tests.blood.
//
// Not a job object with a limit, the way of Windows for this: node and Bun put themselves and all that they start into a job of their own, which then lies inside that one, so a `git` or a server of the
// page had to share the memory of the script (measured on 2027-01-01, trials/970-custom-pages/memory-limit in workspace-evidence). And Bun tried for 6 s to go on at such a limit before it gave up.
// On a thread of its own, for a script can take 1 GB in 0.3 s, and the worker of the pages can wait for the disk that long.
#include <stdint.h>
#include <stdlib.h>
#include <windows.h>
#include <psapi.h>

// So often it is looked at [choice]: a look took 1 us, and a script that grows piece by piece took at most 81 MB more before the next one.
// One that asks for 6 GB in one piece has most of it for a moment: 5.7 GB in the trial (memory-limit/children).
#define EVERY_MS 25

struct watch { HANDLE process, stop, thread; uint64_t bytes; uint32_t over; };

static DWORD WINAPI look(void *given) {
    struct watch *w = given;
    HANDLE either[] = {w->process, w->stop};
    while (WaitForMultipleObjects(2, either, FALSE, EVERY_MS) == WAIT_TIMEOUT) {
        PROCESS_MEMORY_COUNTERS_EX now = {.cb = sizeof now};
        // What only this process has, in memory or put away on the disk.
        if (!K32GetProcessMemoryInfo(w->process, (PROCESS_MEMORY_COUNTERS *)&now, sizeof now) || now.PrivateUsage <= w->bytes) continue;
        w->over = 1;
        TerminateProcess(w->process, 1);
        break;
    }
    return 0;
}

// Ends it, and says whether it was the memory that ended the process: 1. For 0 it does nothing.
uint32_t workspace_memory_end(uint64_t watch) {
    struct watch *w = (struct watch *)(uintptr_t)watch;
    if (!w) return 0;
    if (w->thread) {
        SetEvent(w->stop);
        WaitForSingleObject(w->thread, INFINITE);
        CloseHandle(w->thread);
    }
    uint32_t over = w->over;
    if (w->process) CloseHandle(w->process);
    if (w->stop) CloseHandle(w->stop);
    free(w);
    return over;
}

// 0: it could not be done, and the process has no limit. The process waits until this is done, so its number is still its own.
uint64_t workspace_memory_watch(uint32_t pid, uint64_t bytes) {
    struct watch *w = calloc(1, sizeof *w);
    if (!w) return 0;
    w->bytes = bytes;
    w->process = OpenProcess(SYNCHRONIZE | PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_TERMINATE, FALSE, pid);
    w->stop = CreateEventW(NULL, TRUE, FALSE, NULL);
    if (w->process && w->stop) w->thread = CreateThread(NULL, 0, look, w, 0, NULL);
    if (w->thread) return (uint64_t)(uintptr_t)w;
    workspace_memory_end((uint64_t)(uintptr_t)w);
    return 0;
}
