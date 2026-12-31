// The answer of the window when Windows asks whether the session may end, for session.blood. In C, for Windows calls it: Blood 0.0.28 answers itself and says yes
// (pkg/ui/win/shell_win.c:1983), and has no place where a program could say something else.
#define UNICODE
#include <windows.h>
#include <commctrl.h>
#include <stdint.h>

// Of this procedure on the window, so that nobody else's is taken off by mistake.
enum { OURS = 938 };

// Short, for whoever switches a computer off is in a hurry (learn.microsoft.com, "ShutdownBlockReasonCreate function").
static const wchar_t REASON[] = L"Saving your pages";

static LRESULT CALLBACK answer(HWND window, UINT message, WPARAM w, LPARAM l, UINT_PTR ours, DWORD_PTR none) {
    (void)none;
    if (message == WM_QUERYENDSESSION) {
        // Windows takes the reason away together with the window.
        (void)ShutdownBlockReasonCreate(window, REASON);
        // The same as the cross. Posted, for Windows wants its answer at once.
        (void)PostMessageW(window, WM_CLOSE, 0, 0);
        return FALSE;
    }
    if (message == WM_NCDESTROY) (void)RemoveWindowSubclass(window, answer, ours);
    return DefSubclassProc(window, message, w, l);
}

// Only on the thread of the window. 0: it did not work, and Windows gets the answer of Blood.
int32_t workspace_answer_session(uint64_t window) {
    return SetWindowSubclass((HWND)(uintptr_t)window, answer, OURS, 0);
}
