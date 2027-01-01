// Hold the file until Windows closes the process (#97, #1197). Tests in
// alone_tests.blood and app/one-core.ps1. GetLastError belongs to this
// CreateFileW, before any other call can replace it or a file disappears.
#include <windows.h>
#include <stdint.h>

uint64_t workspace_lock_folder(const wchar_t *name) {
    // A second request for DELETE cannot get past the first. Reading
    // and writing the address inside the held file are still possible.
    HANDLE file = CreateFileW(name, DELETE, FILE_SHARE_READ | FILE_SHARE_WRITE,
        NULL, OPEN_ALWAYS, FILE_FLAG_DELETE_ON_CLOSE, NULL);
    if (file != INVALID_HANDLE_VALUE) return (uintptr_t)file;
    return GetLastError() == ERROR_SHARING_VIOLATION ? UINT64_MAX : 0;
}
