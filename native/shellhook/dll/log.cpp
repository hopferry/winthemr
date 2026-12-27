#include "log.h"

#include <windows.h>

#include <cstdarg>
#include <cstdio>

namespace wt {
namespace {
wchar_t g_path[600] = {};
SRWLOCK g_lock = SRWLOCK_INIT;
constexpr LONGLONG kMaxBytes = 256 * 1024;
}

void openLog(const wchar_t* folder) {
    wchar_t self[MAX_PATH];
    DWORD length = GetModuleFileNameW(nullptr, self, MAX_PATH);
    if (!folder[0] || !length || length == MAX_PATH) return;
    const wchar_t* name = wcsrchr(self, L'\\');
    CreateDirectoryW(folder, nullptr);
    swprintf_s(g_path, L"%s\\hook-%s.log", folder, name ? name + 1 : self);
}

void log(const char* format, ...) {
    if (!g_path[0]) return;
    char text[600];
    SYSTEMTIME t;
    GetLocalTime(&t);
    int n = sprintf_s(text, "%04d-%02d-%02d %02d:%02d:%02d.%03d [%lu] ", t.wYear, t.wMonth, t.wDay, t.wHour, t.wMinute, t.wSecond, t.wMilliseconds, GetCurrentThreadId());
    va_list args;
    va_start(args, format);
    int m = _vsnprintf_s(text + n, sizeof text - n - 2, _TRUNCATE, format, args);
    va_end(args);
    n = m < 0 ? static_cast<int>(strlen(text)) : n + m;
    text[n++] = '\r';
    text[n++] = '\n';
    AcquireSRWLockExclusive(&g_lock);
    HANDLE file = CreateFileW(g_path, GENERIC_READ | GENERIC_WRITE, FILE_SHARE_READ | FILE_SHARE_DELETE, nullptr, OPEN_ALWAYS, FILE_ATTRIBUTE_NORMAL, nullptr);
    if (file != INVALID_HANDLE_VALUE) {
        LARGE_INTEGER size;
        if (GetFileSizeEx(file, &size) && size.QuadPart > kMaxBytes) SetEndOfFile(file);  // start over
        SetFilePointer(file, 0, nullptr, FILE_END);
        DWORD written;
        WriteFile(file, text, static_cast<DWORD>(n), &written, nullptr);
        CloseHandle(file);
    }
    ReleaseSRWLockExclusive(&g_lock);
}

}  // namespace wt
