// winthemr-hook.exe attach | reload | detach | status | tree
//
// Prints one JSON object. Exit code: 0 done, 1 something failed, 2 wrong use,
// 3 switched off by the crash guard.
#include <windows.h>

#include <chrono>
#include <cstdio>
#include <string>

#include "files.h"
#include "guard.h"
#include "json.h"
#include "pictures.h"
#include "style.h"
#include "target.h"

using namespace wt;
namespace fs = std::filesystem;

namespace {

constexpr App kApps[] = {App::Explorer, App::Start};
enum Exit { kDone = 0, kFailed = 1, kUsage = 2, kDisabled = 3 };

const char* appName(App app) { return app == App::Explorer ? "explorer" : "start"; }
const char* appTitle(App app) { return app == App::Explorer ? "Explorer" : "The Start menu"; }

fs::path recordFile(App app) { return hookFolder() / (app == App::Explorer ? L"attached-explorer.json" : L"attached-start.json"); }
fs::path disabledFile(App app) { return hookFolder() / (app == App::Explorer ? L"disabled" : L"disabled-start"); }

int64_t unixNow() { return std::chrono::duration_cast<std::chrono::seconds>(std::chrono::system_clock::now().time_since_epoch()).count(); }
int64_t bootTime() { return unixNow() - static_cast<int64_t>(GetTickCount64() / 1000); }

struct WindowsVersion { DWORD build = 0, revision = 0; };
WindowsVersion windowsVersion() {
    WindowsVersion v;
    OSVERSIONINFOW info{.dwOSVersionInfoSize = sizeof info};
    using GetVersion = LONG(WINAPI*)(OSVERSIONINFOW*);
    if (auto get = reinterpret_cast<GetVersion>(GetProcAddress(GetModuleHandleW(L"ntdll.dll"), "RtlGetVersion"))) get(&info);
    v.build = info.dwBuildNumber;
    DWORD size = sizeof v.revision;
    RegGetValueW(HKEY_LOCAL_MACHINE, L"SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion", L"UBR", RRF_RT_REG_DWORD, nullptr, &v.revision, &size);
    return v;
}

fs::path dllPath() {
    wchar_t self[MAX_PATH];
    GetModuleFileNameW(nullptr, self, MAX_PATH);
    return fs::path(self).parent_path() / kDllName;
}

json::Value object() { return json::Value::object(); }
json::Value problem(std::string why) { return object().set("attached", false).set("error", std::move(why)); }

// Decides from the last note whether that attach ended in a crash, and writes
// the next note. Returns the reason if the hook has to stay off.
std::optional<std::string> passGuard(const Target& target) {
    auto file = recordFile(target.app);
    GuardInput input;
    if (auto text = readFile(file, 4096)) input.last = AttachRecord::decode(*text);
    input.now = unixNow();
    input.bootAt = bootTime();
    if (input.last) input.stillRunning = isRunning(input.last->pid, input.last->processStart);
    auto verdict = judge(input);
    if (verdict.disable) {
        std::string reason = std::string(appTitle(target.app)) + " closed unexpectedly twice shortly after styling was turned on, so styling is off. Delete this file to try again.";
        writeFile(disabledFile(target.app), reason);
        std::error_code ignored;
        fs::remove(file, ignored);
        return reason;
    }
    AttachRecord next{target.pid, target.started, input.now, input.bootAt, verdict.crashes};
    writeFile(file, next.encode());
    return {};
}

json::Value detachFrom(App app, DWORD pid) {
    auto answer = send(pid, Command::Detach);
    std::error_code ignored;
    if (answer.ok) fs::remove(recordFile(app), ignored);
    auto out = object().set("attached", !answer.ok);
    if (!answer.ok) return out.set("error", answer.value);
    // Some colours may have lost their tie to dark and light mode. That is only
    // noted: ending Start would cure it, but trusts Windows to bring it back.
    if (const auto* fixed = answer.value.find("fixedColors")) out.set("fixedColors", *fixed);
    // The stock look is back already; this is only about letting go of the file.
    bool loaded = true;
    for (int i = 0; i < 80 && (loaded = dllLoaded(pid)); ++i) Sleep(100);
    return out.set("unloaded", !loaded);
}

json::Value attachTo(App app, Parcel parcel, int& exit) {
    if (auto reason = readFile(disabledFile(app), 4096)) {
        exit = kDisabled;
        return problem(*reason).set("disabled", true);
    }
    std::string why;
    auto target = findTarget(app, why);
    // Right after sign-in or a restart of Explorer its window is there before
    // the taskbar inside it.
    for (int i = 0; !target && app == App::Explorer && i < 40; ++i) {
        Sleep(250);
        target = findTarget(app, why);
    }
    if (!target) {
        // Start is launched on demand, so its absence is nothing to worry about.
        if (app == App::Explorer) exit = kFailed;
        return problem(why);
    }
    if (auto reason = passGuard(*target)) {
        exit = kDisabled;
        return problem(*reason).set("disabled", true);
    }
    if (!hostWindow(target->pid)) {
        why = load(*target, dllPath());
        if (!why.empty()) {
            exit = kFailed;
            return problem(why);
        }
    }
    parcel.record = recordFile(app).wstring();
    parcel.logs = (hookFolder().parent_path() / L"logs").wstring();
    auto answer = send(target->pid, Command::Apply, parcel);
    auto state = [&] { const auto* s = answer.value.find("state"); return s ? s->string() : std::string(); };
    for (int i = 0; i < 100 && answer.ok && state() == "starting"; ++i) {
        Sleep(100);
        answer = send(target->pid, Command::Status);
    }
    if (answer.ok && state() == "ready") return answer.value.set("attached", true).set("pid", static_cast<unsigned>(target->pid));
    exit = kFailed;
    auto out = problem(answer.ok ? "Windows did not let us read the layout" : answer.value.string());
    if (answer.ok) out.set("details", answer.value);
    detachFrom(app, target->pid);
    return out;
}

int apply(json::Value& out) {
    auto text = readFile(hookFolder() / L"style.json", json::kMaxBytes);
    if (!text) {
        out.set("error", "There is no style yet (hook\\style.json)");
        return kFailed;
    }
    Style style;
    try {
        style = parseStyle(*text);
    } catch (const json::Error& e) {
        out.set("error", e.what());
        return kFailed;
    }
    int exit = kDone;
    Parcel parcel{.style = std::move(*text), .build = windowsVersion().build};
    std::vector<std::string> warnings;
    auto pictures = loadPictures(style.icons, hookFolder().parent_path(), warnings);
    for (App app : kApps) {
        if (app == App::Explorer ? style.usesTaskbar() : style.usesStart()) {
            const bool icons = app == App::Explorer ? style.taskbarIcons() : style.startIcons();
            parcel.pictures = icons ? pictures : std::vector<uint8_t>{};
            // Icons in Start are an extra; the rest of the look stands without.
            int extra = kDone;
            out.set(appName(app), attachTo(app, parcel, app == App::Start && !style.start.styled ? extra : exit));
            continue;
        }
        std::string why;
        auto target = findTarget(app, why);
        out.set(appName(app), target && hostWindow(target->pid) ? detachFrom(app, target->pid) : object().set("attached", false));
    }
    if (!warnings.empty()) {
        auto list = json::Value::array();
        for (auto& w : warnings) list.push(std::move(w));
        out.set("warnings", std::move(list));
    }
    return exit;
}

int detach(json::Value& out) {
    int exit = kDone;
    for (App app : kApps) {
        std::string why;
        auto target = findTarget(app, why);
        if (!target || !hostWindow(target->pid)) {
            out.set(appName(app), object().set("attached", false));
            continue;
        }
        auto result = detachFrom(app, target->pid);
        if (result.find("error")) exit = kFailed;
        out.set(appName(app), std::move(result));
    }
    return exit;
}

int status(json::Value& out) {
    for (App app : kApps) {
        auto v = object();
        std::string why;
        auto target = findTarget(app, why);
        bool attached = target && hostWindow(target->pid);
        if (attached) {
            auto answer = send(target->pid, Command::Status);
            if (answer.ok) v = answer.value;
            else v.set("error", answer.value);
        }
        v.set("attached", attached);
        if (target) v.set("pid", static_cast<unsigned>(target->pid));
        else v.set("error", why);
        if (auto reason = readFile(disabledFile(app), 4096)) v.set("disabled", *reason);
        out.set(appName(app), std::move(v));
    }
    return kDone;
}

int tree(json::Value& out) {
    for (App app : kApps) {
        std::string why;
        auto target = findTarget(app, why);
        if (target && hostWindow(target->pid)) out.set(appName(app), send(target->pid, Command::Tree).value);
    }
    return kDone;
}

}  // namespace

int wmain(int argc, wchar_t** argv) {
    SetConsoleOutputCP(CP_UTF8);
    std::wstring command = argc == 2 ? argv[1] : L"";
    int (*run)(json::Value&) = command == L"attach" || command == L"reload" ? apply
                             : command == L"detach" ? detach
                             : command == L"status" ? status
                             : command == L"tree" ? tree
                             : nullptr;
    if (!run) {
        std::fputs("Usage: winthemr-hook attach | reload | detach | status | tree\n", stderr);
        return kUsage;
    }
    // One at a time; two loaders would step on each other's hook.
    HANDLE mutex = CreateMutexW(nullptr, FALSE, L"Local\\WinThemrHook");
    if (mutex) WaitForSingleObject(mutex, 60'000);

    auto version = windowsVersion();
    auto out = object();
    out.set("build", std::to_string(version.build) + "." + std::to_string(version.revision));
    int exit = run(out);
    out.set("ok", exit == kDone);
    std::puts(json::write(out).c_str());
    if (mutex) ReleaseMutex(mutex);
    return exit;
}
