#include "host.h"

#include <cstring>
#include <memory>

#include "diagnostics.h"
#include "json.h"
#include "log.h"
#include "plan.h"
#include "protocol.h"
#include "style.h"
#include "styler.h"
#include "taskbar.h"
#include "tree.h"

namespace wt {
namespace {

struct Session {
    Styler styler;
    std::unique_ptr<Taskbar> taskbar;     // only in Explorer
    std::unique_ptr<AppIcons> startIcons;  // only in Start

    void refreshStart() {
        std::vector<AppIcons::Place> places;
        for (const auto& image : styler.elements("start.image")) places.push_back({image, ""});
        for (const auto& image : styler.elements("start.glass")) places.push_back({image, "wt:search"});
        startIcons->use(places);
    }
    std::vector<std::string> warnings;
    int build = 0;
    unsigned reloads = 0;
};

HWND g_window = nullptr;
Session* g_session = nullptr;  // belongs to the window's thread
wchar_t g_record[520] = {};

bool inExplorer() {
    static const bool explorer = [] {
        wchar_t path[MAX_PATH];
        GetModuleFileNameW(nullptr, path, MAX_PATH);
        const wchar_t* name = wcsrchr(path, L'\\');
        return name && _wcsicmp(name + 1, L"explorer.exe") == 0;
    }();
    return explorer;
}

// Waits until nothing of ours is referenced any more, then drops the pin taken
// in wakeHost. If something still is, the DLL stays loaded but idle; that is
// always safer than unloading code someone may call.
DWORD WINAPI unloadThread(void* window) {
    finishWatching();
    for (int i = 0; i < 80 && winrt::get_module_lock(); ++i) Sleep(50);
    // One more round trip, so the UI thread has left the window procedure and
    // the last release of our objects.
    if (HWND w = static_cast<HWND>(window)) SendMessageTimeoutW(w, WM_NULL, 0, 0, SMTO_ABORTIFHUNG, 3000, nullptr);
    Sleep(100);
    UnregisterClassW(kHostClass, thisModule());
    log("unload: %u objects left", static_cast<uint32_t>(winrt::get_module_lock()));
    if (winrt::get_module_lock()) return 0;
    winrt::clear_factory_cache();
    FreeLibraryAndExitThread(thisModule(), 0);
}

// Any window of this thread that outlives ours.
HWND neighbourWindow() {
    HWND found = nullptr;
    EnumThreadWindows(GetCurrentThreadId(), [](HWND w, LPARAM out) -> BOOL { *reinterpret_cast<HWND*>(out) = w; return FALSE; }, reinterpret_cast<LPARAM>(&found));
    return found;
}

void applyStyle(const Request& request, std::string_view text, std::vector<uint8_t> pictures) {
    Style style = parseStyle(text);
    bool first = !g_session;
    if (first) g_session = new Session;
    auto& s = *g_session;
    s.build = static_cast<int>(request.build);
    wcscpy_s(g_record, request.record);
    openLog(request.logs);
    log("apply: build %d, %zu bytes, %s", s.build, text.size(), first ? "first" : "again");
    // Layouts are made for the usual bar. On a small one, or one at the side of
    // the screen, colours and icons are all we change.
    if (inExplorer() && !usualBars()) style.taskbar = withoutLayout(std::move(style.taskbar));
    Plan plan = inExplorer() ? planTaskbar(style.taskbar, s.build, style.taskbarIcons()) : planStart(style.start, s.build, style.startIcons());
    s.warnings = std::move(style.warnings);
    s.warnings.insert(s.warnings.end(), plan.warnings.begin(), plan.warnings.end());
    // The old one lets go of the elements before their values are put back.
    s.styler.onChange = nullptr;
    s.taskbar.reset();
    s.startIcons.reset();
    s.styler.clear();
    const bool wanted = inExplorer() ? style.taskbarIcons() : style.startIcons();
    auto icons = wanted ? std::make_unique<AppIcons>(std::move(style.icons), std::move(pictures)) : nullptr;
    if (inExplorer()) {
        s.taskbar = std::make_unique<Taskbar>(s.styler, style.taskbar, std::move(icons));
        s.styler.onChange = [bar = s.taskbar.get()] { bar->refresh(); };
    } else if (icons) {
        s.startIcons = std::move(icons);
        s.styler.onChange = [&s] { s.refreshStart(); };
    }
    s.styler.use(std::move(plan));
    if (first) startWatching(&s.styler);
    else ++s.reloads;
}

void detach() {
    stopWatching();
    if (auto* s = std::exchange(g_session, nullptr)) {
        s->styler.onChange = nullptr;
        guarded([&] { s->taskbar.reset(); });
        guarded([&] { s->startIcons.reset(); });
        guarded([&] { s->styler.clear(); });
        delete s;
    }
    g_record[0] = 0;
    log("detached");
}

json::Value status() {
    auto v = json::Value::object();
    static constexpr const char* kPhases[] = {"idle", "starting", "ready", "failed"};
    v.set("state", kPhases[static_cast<int>(watchPhase())]);
    if (FAILED(watchError())) {
        char hex[16];
        sprintf_s(hex, "0x%08X", static_cast<unsigned>(watchError()));
        v.set("error", hex);
    }
    v.set("compositionTrackingOff", compositionDiagnosticsOff());
    v.set("liveObjects", static_cast<unsigned>(static_cast<uint32_t>(winrt::get_module_lock())));
    auto warnings = json::Value::array();
    if (g_session) {
        v.set("reloads", g_session->reloads);
        auto styler = g_session->styler.status();
        for (const auto& [key, value] : styler.members()) v.set(key, value);
        if (g_session->taskbar) v.set("apps", g_session->taskbar->apps()).set("buttons", g_session->taskbar->buttons()).set("hover", g_session->taskbar->hover()).set("usualBar", usualBars());
        if (g_session->startIcons) v.set("apps", g_session->startIcons->status());
        for (const auto& w : g_session->warnings) warnings.push(w);
    }
    v.set("warnings", std::move(warnings));
    return v;
}

void reply(Request& request, bool ok, std::string_view text) {
    if (text.size() > kDataBytes) { ok = false; text = "\"The answer is too long\""; }
    std::memcpy(request.data, text.data(), text.size());
    request.outputBytes = static_cast<uint32_t>(text.size());
    request.ok = ok;
}

// Returns true when the window should go away.
bool handle(Request& request) {
    if (request.magic != kMagic || request.protocol != kProtocol || request.inputBytes > kDataBytes || request.pictureBytes > kDataBytes - request.inputBytes) return false;
    // A private copy: the sender could still change the shared one.
    const uint32_t textBytes = std::min(request.inputBytes, kDataBytes), pictureBytes = std::min(request.pictureBytes, kDataBytes - textBytes);
    std::string input(request.data, textBytes);
    std::vector<uint8_t> pictures(request.data + textBytes, request.data + textBytes + pictureBytes);
    try {
        switch (request.command) {
            case Command::Apply:
                applyStyle(request, input, std::move(pictures));
                reply(request, true, json::write(status()));
                return false;
            case Command::Detach:
                detach();
                reply(request, true, json::write(json::Value::object().set("fixedColors", fixedColors())));
                return true;
            case Command::Status: reply(request, true, json::write(status())); return false;
            case Command::Tree: reply(request, true, json::write(describeTree(g_session ? g_session->styler.roots() : std::vector<wux::UIElement>{}))); return false;
        }
    } catch (const json::Error& e) {
        reply(request, false, json::write(json::Value(e.what())));
    } catch (...) {
        char text[64];
        sprintf_s(text, "\"Failed with 0x%08X\"", static_cast<unsigned>(winrt::to_hresult()));
        reply(request, false, text);
    }
    return false;
}

LRESULT CALLBACK windowProc(HWND window, UINT message, WPARAM wParam, LPARAM lParam) {
    if (message != kMessage) return DefWindowProcW(window, message, wParam, lParam);
    if (static_cast<uint32_t>(lParam) != kMagic) return 0;
    HANDLE section = reinterpret_cast<HANDLE>(wParam);
    auto* request = static_cast<Request*>(MapViewOfFile(section, FILE_MAP_READ | FILE_MAP_WRITE, 0, 0, kSectionBytes));
    CloseHandle(section);
    if (!request) return 0;
    bool leave = handle(*request);
    UnmapViewOfFile(request);
    if (leave) {
        DestroyWindow(window);
        g_window = nullptr;
        if (HANDLE thread = CreateThread(nullptr, 0, unloadThread, neighbourWindow(), 0, nullptr)) CloseHandle(thread);
    }
    return 1;
}

}  // namespace

void wakeHost() {
    if (g_window) return;
    HMODULE pin;
    if (!GetModuleHandleExW(GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS, reinterpret_cast<LPCWSTR>(&wakeHost), &pin)) return;
    WNDCLASSW wc{};
    wc.lpfnWndProc = windowProc;
    wc.hInstance = thisModule();
    wc.lpszClassName = kHostClass;
    RegisterClassW(&wc);
    g_window = CreateWindowExW(0, kHostClass, nullptr, 0, 0, 0, 0, 0, HWND_MESSAGE, nullptr, wc.hInstance, nullptr);
    if (!g_window) FreeLibrary(pin);
}

void processEnding() {
    if (g_record[0]) DeleteFileW(g_record);
}

}  // namespace wt
