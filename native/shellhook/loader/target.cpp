#include "target.h"

#include <aclapi.h>
#include <sddl.h>
#include <tlhelp32.h>

#include <algorithm>
#include <memory>

namespace wt {
namespace {

struct Close { void operator()(HANDLE h) const { if (h && h != INVALID_HANDLE_VALUE) CloseHandle(h); } };
using Handle = std::unique_ptr<void, Close>;

DWORD ownerOf(HWND window) {
    DWORD pid = 0;
    GetWindowThreadProcessId(window, &pid);
    return pid;
}

int64_t startTime(HANDLE process) {
    FILETIME created, a, b, c;
    if (!GetProcessTimes(process, &created, &a, &b, &c)) return 0;
    return static_cast<int64_t>(created.dwHighDateTime) << 32 | created.dwLowDateTime;
}

std::wstring imagePath(HANDLE process) {
    wchar_t path[MAX_PATH];
    DWORD size = MAX_PATH;
    return QueryFullProcessImageNameW(process, 0, path, &size) ? std::wstring(path, size) : L"";
}

std::wstring expectedPath(App app) {
    wchar_t windows[MAX_PATH];
    GetSystemWindowsDirectoryW(windows, MAX_PATH);
    return std::wstring(windows) + (app == App::Explorer ? L"\\explorer.exe"
                                                         : L"\\SystemApps\\Microsoft.Windows.StartMenuExperienceHost_cw5n1h2txyewy\\StartMenuExperienceHost.exe");
}

bool sameMachine(HANDLE process) {
    USHORT theirs, ours, native;
    if (!IsWow64Process2(process, &theirs, &native) || !IsWow64Process2(GetCurrentProcess(), &ours, &native)) return false;
#if defined(_M_ARM64)
    return theirs == IMAGE_FILE_MACHINE_UNKNOWN && ours == IMAGE_FILE_MACHINE_UNKNOWN;
#else
    return theirs == IMAGE_FILE_MACHINE_UNKNOWN && ours == IMAGE_FILE_MACHINE_UNKNOWN && native == IMAGE_FILE_MACHINE_AMD64;
#endif
}

HWND windowOf(App app, DWORD& pid) {
    if (app == App::Explorer) {
        // The taskbar's owner, never a separate process for folder windows.
        HWND bar = FindWindowW(L"Shell_TrayWnd", nullptr);
        if (!bar) return nullptr;
        pid = ownerOf(bar);
        HWND island = FindWindowExW(bar, nullptr, L"Windows.UI.Composition.DesktopWindowContentBridge", nullptr);
        return island ? island : nullptr;
    }
    HWND window = nullptr;
    while ((window = FindWindowExW(nullptr, window, L"Windows.UI.Core.CoreWindow", nullptr))) {
        Handle process(OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, FALSE, ownerOf(window)));
        if (process && _wcsicmp(imagePath(process.get()).c_str(), expectedPath(app).c_str()) == 0) {
            pid = ownerOf(window);
            return window;
        }
    }
    return nullptr;
}

// Start runs in a sandbox that may only read files open to all app packages.
// Only our own DLL gets that permission, and only for reading and running.
void allowSandbox(const std::filesystem::path& file) {
    PACL old = nullptr, fresh = nullptr;
    PSECURITY_DESCRIPTOR descriptor = nullptr;
    if (GetNamedSecurityInfoW(file.c_str(), SE_FILE_OBJECT, DACL_SECURITY_INFORMATION, nullptr, nullptr, &old, nullptr, &descriptor) != ERROR_SUCCESS) return;
    EXPLICIT_ACCESSW access[2]{};
    const wchar_t* groups[2] = {L"S-1-15-2-1", L"S-1-15-2-2"};
    PSID sids[2]{};
    for (int i = 0; i < 2; ++i) {
        if (!ConvertStringSidToSidW(groups[i], &sids[i])) continue;
        access[i].grfAccessPermissions = GENERIC_READ | GENERIC_EXECUTE;
        access[i].grfAccessMode = GRANT_ACCESS;
        access[i].Trustee.TrusteeForm = TRUSTEE_IS_SID;
        access[i].Trustee.ptstrName = static_cast<LPWSTR>(sids[i]);
    }
    if (sids[0] && sids[1] && SetEntriesInAclW(2, access, old, &fresh) == ERROR_SUCCESS)
        SetNamedSecurityInfoW(const_cast<wchar_t*>(file.c_str()), SE_FILE_OBJECT, DACL_SECURITY_INFORMATION, nullptr, nullptr, fresh, nullptr);
    LocalFree(fresh);
    LocalFree(sids[0]);
    LocalFree(sids[1]);
    LocalFree(descriptor);
}

std::string lastError(const char* what) { return std::string(what) + " (Windows error " + std::to_string(GetLastError()) + ")"; }

}  // namespace

std::optional<Target> findTarget(App app, std::string& why) {
    Target t{app};
    t.window = windowOf(app, t.pid);
    if (!t.window) {
        why = app == App::Explorer ? "The Windows 11 taskbar is not running" : "The Start menu is not running yet";
        return {};
    }
    Handle process(OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, FALSE, t.pid));
    DWORD theirs = 0, ours = 0;
    ProcessIdToSessionId(t.pid, &theirs);
    ProcessIdToSessionId(GetCurrentProcessId(), &ours);
    if (!process || theirs != ours || _wcsicmp(imagePath(process.get()).c_str(), expectedPath(app).c_str()) != 0) {
        why = "Found something else in its place, so it was left alone";
        return {};
    }
    if (!sameMachine(process.get())) {
        why = "This build of WinThemr does not fit this PC's processor";
        return {};
    }
    t.started = startTime(process.get());
    return t;
}

bool isRunning(DWORD pid, int64_t started) {
    Handle process(OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION | SYNCHRONIZE, FALSE, pid));
    return process && startTime(process.get()) == started && WaitForSingleObject(process.get(), 0) == WAIT_TIMEOUT;
}

HWND hostWindow(DWORD pid) {
    HWND window = nullptr;
    while ((window = FindWindowExW(HWND_MESSAGE, window, kHostClass, nullptr)))
        if (ownerOf(window) == pid) return window;
    return nullptr;
}

bool endStart(DWORD pid) {
    std::string why;
    auto target = findTarget(App::Start, why);
    if (!target || target->pid != pid) return false;
    Handle process(OpenProcess(PROCESS_TERMINATE | SYNCHRONIZE, FALSE, pid));
    return process && TerminateProcess(process.get(), 0) && WaitForSingleObject(process.get(), 5000) == WAIT_OBJECT_0;
}

bool dllLoaded(DWORD pid) {
    Handle snapshot(CreateToolhelp32Snapshot(TH32CS_SNAPMODULE, pid));
    if (snapshot.get() == INVALID_HANDLE_VALUE) return false;
    MODULEENTRY32W entry{.dwSize = sizeof entry};
    for (BOOL more = Module32FirstW(snapshot.get(), &entry); more; more = Module32NextW(snapshot.get(), &entry))
        if (_wcsicmp(entry.szModule, kDllName) == 0) return true;
    return false;
}

std::string load(const Target& target, const std::filesystem::path& dll) {
    if (target.app == App::Start) allowSandbox(dll);
    HMODULE module = LoadLibraryExW(dll.c_str(), nullptr, LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR | LOAD_LIBRARY_SEARCH_SYSTEM32);
    if (!module) return lastError("winthemr_shell.dll could not be loaded");
    auto procedure = reinterpret_cast<HOOKPROC>(GetProcAddress(module, kHookExport));
    DWORD thread = GetWindowThreadProcessId(target.window, nullptr);
    HHOOK hook = procedure ? SetWindowsHookExW(WH_CALLWNDPROC, procedure, module, thread) : nullptr;
    if (!hook) return lastError("Windows did not allow the hook");
    UINT wake = RegisterWindowMessageW(kWakeMessage);
    DWORD_PTR ignored;
    LRESULT answered = SendMessageTimeoutW(target.window, wake, 0, 0, SMTO_ABORTIFHUNG, 5000, &ignored);
    std::string problem;
    if (!hostWindow(target.pid)) problem = answered ? "The program did not load the DLL" : "The program did not answer while loading the DLL";
    UnhookWindowsHookEx(hook);
    return problem;
}

Answer send(DWORD pid, Command command, const Parcel& parcel) {
    auto failed = [](std::string why) { return Answer{false, json::Value(std::move(why))}; };
    HWND window = hostWindow(pid);
    if (!window) return failed("Not attached");
    if (parcel.style.size() + parcel.pictures.size() > kDataBytes || parcel.record.size() >= std::size(Request{}.record) || parcel.logs.size() >= std::size(Request{}.logs)) return failed("The style is too large");
    Handle process(OpenProcess(PROCESS_DUP_HANDLE, FALSE, pid));
    if (!process) return failed(lastError("No access"));
    Handle section(CreateFileMappingW(INVALID_HANDLE_VALUE, nullptr, PAGE_READWRITE, 0, kSectionBytes, nullptr));
    auto* request = section ? static_cast<Request*>(MapViewOfFile(section.get(), FILE_MAP_READ | FILE_MAP_WRITE, 0, 0, kSectionBytes)) : nullptr;
    if (!request) return failed(lastError("Out of memory"));
    request->magic = kMagic;
    request->protocol = kProtocol;
    request->command = command;
    request->inputBytes = static_cast<uint32_t>(parcel.style.size());
    request->pictureBytes = static_cast<uint32_t>(parcel.pictures.size());
    request->build = parcel.build;
    wcscpy_s(request->record, parcel.record.c_str());
    wcscpy_s(request->logs, parcel.logs.c_str());
    memcpy(request->data, parcel.style.data(), parcel.style.size());
    if (!parcel.pictures.empty()) memcpy(request->data + parcel.style.size(), parcel.pictures.data(), parcel.pictures.size());

    Answer answer = failed("The program did not answer");
    HANDLE theirs = nullptr;
    DWORD_PTR handled = 0;
    if (DuplicateHandle(GetCurrentProcess(), section.get(), process.get(), &theirs, 0, FALSE, DUPLICATE_SAME_ACCESS) &&
        SendMessageTimeoutW(window, kMessage, reinterpret_cast<WPARAM>(theirs), static_cast<LPARAM>(kMagic), SMTO_ABORTIFHUNG, 15000, &handled) && handled) {
        try {
            answer.value = json::parse(std::string_view(request->data, std::min(request->outputBytes, kDataBytes)), {kDataBytes, 1'000'000, 200});
            answer.ok = request->ok != 0;
        } catch (const json::Error& e) {
            answer = failed(e.what());
        }
    }
    UnmapViewOfFile(request);
    return answer;
}

}  // namespace wt
