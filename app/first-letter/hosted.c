// Only the disposable hosted job with this branch, private folder and test editor.
#define WIN32_LEAN_AND_MEAN
#include <windows.h>
#include <wchar.h>

static int equal(const wchar_t *key, const wchar_t *value) {
    wchar_t actual[128];
    DWORD n = GetEnvironmentVariableW(key, actual, 128);
    return n && n < 128 && wcscmp(actual, value) == 0;
}

int trial_runner(void) {
    if (!equal(L"GITHUB_ACTIONS",L"true") || !equal(L"RUNNER_ENVIRONMENT",L"github-hosted")
        || !equal(L"GITHUB_REPOSITORY",L"hmdfrds/workspace") || !equal(L"GITHUB_EVENT_NAME",L"pull_request")
        || !equal(L"GITHUB_ACTOR",L"hmdfrds") || !equal(L"GITHUB_TRIGGERING_ACTOR",L"hmdfrds")
        || !equal(L"GITHUB_HEAD_REF",L"127-first-letter")) return 0;
    wchar_t dir[2048], expected[2048], parent[2048], current[128], input[128];
    DWORD size;
    DWORD n=GetCurrentDirectoryW(2048,dir), m=GetEnvironmentVariableW(L"RUNNER_TEMP",parent,2048);
    if(!n || n>=2048 || !m || m>=2048 || n<=m+9 || GetEnvironmentVariableW(L"TRIAL_FOLDER",expected,2048)!=n) return 0;
    if(_wcsicmp(dir,expected) || _wcsnicmp(dir,parent,m) || _wcsnicmp(dir+m,L"\\line127-",9)) return 0;
    HDESK own=GetThreadDesktop(GetCurrentThreadId());
    if(!own || !GetUserObjectInformationW(own,UOI_NAME,current,sizeof current,&size)) return 0;
    HDESK front=OpenInputDesktop(0,FALSE,DESKTOP_READOBJECTS);
    if(!front) return 0;
    BOOL ok=GetUserObjectInformationW(front,UOI_NAME,input,sizeof input,&size);
    CloseDesktop(front);
    return ok && !_wcsicmp(current,input);
}
