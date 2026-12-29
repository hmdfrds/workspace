// Ends the call that a thread waits in. Tests: ended_tests.blood.
//
// On a thread of its own, for CancelSynchronousIo itself can wait without an end: when the call that it ended is followed at once by another one that
// hangs, it came back only with that one (measured on 2026-12-30, trials/wsl-share-silent in workspace-evidence).
#include <stdint.h>
#include <windows.h>

static DWORD WINAPI end_call(void *thread) {
    CancelSynchronousIo(thread);
    CloseHandle(thread);
    return 0;
}

// The thread that does it, to wait for and to close. 0: it could not be started, or there is no such thread.
uint64_t workspace_end_call(uint32_t thread) {
    // The right that CancelSynchronousIo asks for. It ends no thread.
    HANDLE waits = OpenThread(THREAD_TERMINATE, FALSE, thread);
    if (!waits) return 0;
    HANDLE ends = CreateThread(NULL, 0, end_call, waits, 0, NULL);
    if (!ends) CloseHandle(waits);
    return (uint64_t)(uintptr_t)ends;
}
