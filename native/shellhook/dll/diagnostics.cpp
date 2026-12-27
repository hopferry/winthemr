// The overall approach (loading ourselves as the diagnostics "TAP", advising
// from a thread of our own, handing element references back) follows
// TranslucentTB's ExplorerTAP and the Windhawk taskbar styler, both GPL-3.0.
// See THIRD_PARTY.md.
#include "diagnostics.h"

#include <ocidl.h>

#include <algorithm>
#include <atomic>
#include <chrono>
#include <cstdio>
#include <vector>

#include "import_patch.h"
#include "log.h"
#include "styler.h"

namespace wt {
namespace {

// {5F0C2B0E-6E0B-4B62-9C57-6B0C0B3E9A41}
constexpr CLSID kTapClsid = {0x5f0c2b0e, 0x6e0b, 0x4b62, {0x9c, 0x57, 0x6b, 0x0c, 0x0b, 0x3e, 0x9a, 0x41}};

// Implemented by the diagnostics object but not declared in xamlom.h. Without
// UnregisterInstance the diagnostics would keep every element ever reported
// alive, and Explorer's memory would grow.
struct __declspec(uuid("735941a2-3ee3-495a-8da9-972627003075")) IXamlDiagnosticsTestHooks : ::IUnknown {
    virtual HRESULT STDMETHODCALLTYPE UnregisterInstance(InstanceHandle handle) = 0;
    virtual HRESULT STDMETHODCALLTYPE TryGetDispatcherQueueForObject(InstanceHandle handle, void** queue) = 0;
};

constexpr auto kReleaseDelay = std::chrono::milliseconds(200);

std::atomic<Phase> g_phase{Phase::Idle};
std::atomic<HRESULT> g_error{S_OK};
std::atomic<DWORD> g_stylerThread{0};
std::atomic<bool> g_compositionOff{false};
Styler* g_styler = nullptr;  // only touched on g_stylerThread

struct Watcher;
SRWLOCK g_lock = SRWLOCK_INIT;
// Never destroyed: when Explorer exits, XAML may be gone before this DLL's
// global destructors would run.
auto& g_watcher = *new winrt::com_ptr<Watcher>;      // guarded by g_lock
auto& g_finished = *new winrt::com_ptr<Watcher>;     // stopped, waiting for finishWatching
auto& g_site = *new winrt::com_ptr<IXamlDiagnostics>;  // handed over by SetSite
// Set while the watch thread waits for the site.
std::atomic<HANDLE> g_siteArrived{nullptr};

winrt::com_ptr<Watcher> currentWatcher();

// Handles whose elements the diagnostics should let go of. It waits for a quiet
// moment: reports arrive while XAML walks its tree, and dropping the last
// reference to an element in the middle of that walk would crash.
struct ReleaseQueue {
    std::vector<InstanceHandle> handles;
    winrt::Windows::System::DispatcherQueueTimer timer{nullptr};
    winrt::event_token token;
    ULONGLONG lastAdd = 0;
};
thread_local ReleaseQueue* t_releases = nullptr;

struct Watcher : winrt::implements<Watcher, IVisualTreeServiceCallback2, winrt::non_agile> {
    explicit Watcher(winrt::com_ptr<IXamlDiagnostics> site) : site_(std::move(site)) { hooks_ = site_.try_as<IXamlDiagnosticsTestHooks>(); }

    HRESULT advise() { return site_.as<IVisualTreeService3>()->AdviseVisualTreeChange(this); }
    void unadvise() { guarded([&] { site_.as<IVisualTreeService3>()->UnadviseVisualTreeChange(this); }); }

    // An error result would stop further reports, so this always succeeds.
    HRESULT STDMETHODCALLTYPE OnVisualTreeChange(ParentChildRelation relation, VisualElement element, VisualMutationType type) noexcept override {
        guarded([&] {
            noteThread();
            bool ours = g_stylerThread == GetCurrentThreadId() && g_styler;
            if (ours && type == Add) {
                guarded([&] {
                    wf::IInspectable inspectable;
                    winrt::check_hresult(site_->GetIInspectableFromHandle(element.Handle, reinterpret_cast<::IInspectable**>(winrt::put_abi(inspectable))));
                    g_styler->added(element.Handle, inspectable);
                });
            } else if (ours && type == Remove) {
                guarded([&] { g_styler->removed(element.Handle); });
            }
            letGo(element.Handle);
            if (type == Add) letGo(relation.Parent);
        });
        return S_OK;
    }
    HRESULT STDMETHODCALLTYPE OnElementStateChanged(InstanceHandle, VisualElementState, LPCWSTR) noexcept override { return S_OK; }

    void release(InstanceHandle handle) { if (hooks_) hooks_->UnregisterInstance(handle); }

    std::vector<DWORD> threads() {
        AcquireSRWLockShared(&threadsLock_);
        auto copy = threads_;
        ReleaseSRWLockShared(&threadsLock_);
        return copy;
    }

private:
    void noteThread() {
        DWORD id = GetCurrentThreadId();
        AcquireSRWLockExclusive(&threadsLock_);
        if (std::find(threads_.begin(), threads_.end(), id) == threads_.end()) threads_.push_back(id);
        ReleaseSRWLockExclusive(&threadsLock_);
    }

    static void letGo(InstanceHandle handle) {
        if (!handle) return;
        if (!t_releases) t_releases = new ReleaseQueue;
        auto& q = *t_releases;
        q.handles.push_back(handle);
        q.lastAdd = GetTickCount64();
        if (q.timer) return;
        auto dispatcher = winrt::Windows::System::DispatcherQueue::GetForCurrentThread();
        if (!dispatcher) { q.handles.clear(); return; }
        q.timer = dispatcher.CreateTimer();
        q.timer.Interval(kReleaseDelay);
        q.token = q.timer.Tick([](auto&&, auto&&) { guarded([] { drain(); }); });
        q.timer.Start();
    }

    static void drain() {
        auto* q = t_releases;
        if (!q || GetTickCount64() - q->lastAdd < static_cast<ULONGLONG>(kReleaseDelay.count())) return;
        // Taken apart completely each time, so nothing of ours stays behind on
        // threads that detach does not visit.
        t_releases = nullptr;
        q->timer.Stop();
        q->timer.Tick(q->token);
        auto handles = std::move(q->handles);
        delete q;
        auto watcher = currentWatcher();
        if (!watcher) return;
        std::sort(handles.begin(), handles.end());
        handles.erase(std::unique(handles.begin(), handles.end()), handles.end());
        bool ours = g_stylerThread == GetCurrentThreadId() && g_styler;
        for (InstanceHandle handle : handles) {
            // A styled element stays registered, because its removal is only
            // reported while it is.
            if (ours && g_styler->holds(handle)) continue;
            watcher->release(handle);
        }
    }

    winrt::com_ptr<IXamlDiagnostics> site_;
    winrt::com_ptr<IXamlDiagnosticsTestHooks> hooks_;
    SRWLOCK threadsLock_ = SRWLOCK_INIT;
    std::vector<DWORD> threads_;
};

winrt::com_ptr<Watcher> currentWatcher() {
    AcquireSRWLockShared(&g_lock);
    auto watcher = g_watcher;
    ReleaseSRWLockShared(&g_lock);
    return watcher;
}
winrt::com_ptr<Watcher> swapWatcher(winrt::com_ptr<Watcher> watcher) {
    AcquireSRWLockExclusive(&g_lock);
    std::swap(g_watcher, watcher);
    ReleaseSRWLockExclusive(&g_lock);
    return watcher;
}

struct Tap : winrt::implements<Tap, IObjectWithSite, winrt::non_agile> {
    HRESULT STDMETHODCALLTYPE SetSite(::IUnknown* site) noexcept override {
        return guarded([&] {
            site_.copy_from(site);
            HANDLE arrived = site ? g_siteArrived.exchange(nullptr) : nullptr;
            if (!arrived) return;
            // XAML loaded this DLL once more to get here and never gives that
            // reference back. The host's own pin keeps us loaded.
            FreeLibrary(thisModule());
            g_site = site_.as<IXamlDiagnostics>();
            SetEvent(arrived);
        }) ? S_OK : E_FAIL;
    }
    HRESULT STDMETHODCALLTYPE GetSite(REFIID iid, void** out) noexcept override { return site_ ? site_->QueryInterface(iid, out) : E_FAIL; }

private:
    winrt::com_ptr<::IUnknown> site_;
};

struct TapFactory : winrt::implements<TapFactory, IClassFactory, winrt::non_agile> {
    HRESULT STDMETHODCALLTYPE CreateInstance(::IUnknown* outer, REFIID iid, void** out) noexcept override {
        if (!out) return E_POINTER;
        *out = nullptr;
        if (outer) return CLASS_E_NOAGGREGATION;
        HRESULT hr = E_FAIL;
        guarded([&] { hr = winrt::make<Tap>()->QueryInterface(iid, out); });
        return hr;
    }
    HRESULT STDMETHODCALLTYPE LockServer(BOOL) noexcept override { return S_OK; }
};

HRESULT connect() {
    wchar_t path[MAX_PATH];
    DWORD length = GetModuleFileNameW(thisModule(), path, MAX_PATH);
    if (!length || length == MAX_PATH) return HRESULT_FROM_WIN32(ERROR_INSUFFICIENT_BUFFER);
    HMODULE xaml = LoadLibraryExW(L"Windows.UI.Xaml.dll", nullptr, LOAD_LIBRARY_SEARCH_SYSTEM32);
    if (!xaml) return HRESULT_FROM_WIN32(GetLastError());
    auto initialize = reinterpret_cast<decltype(&InitializeXamlDiagnosticsEx)>(GetProcAddress(xaml, "InitializeXamlDiagnosticsEx"));
    if (!initialize) return HRESULT_FROM_WIN32(ERROR_PROC_NOT_FOUND);
    winrt::handle arrived(CreateEventW(nullptr, TRUE, FALSE, nullptr));
    g_siteArrived = arrived.get();
    // Each XAML thread offers one numbered end point; any of them will do.
    HRESULT hr = E_FAIL;
    for (int i = 1; i <= 1000; ++i) {
        wchar_t name[64];
        swprintf_s(name, L"VisualDiagConnection%d", i);
        hr = initialize(name, GetCurrentProcessId(), L"", path, kTapClsid, nullptr);
        if (hr != HRESULT_FROM_WIN32(ERROR_NOT_FOUND)) break;
    }
    // The call only asks; the XAML thread answers with SetSite when it gets to it.
    if (SUCCEEDED(hr) && WaitForSingleObject(arrived.get(), 8000) != WAIT_OBJECT_0) hr = HRESULT_FROM_WIN32(ERROR_TIMEOUT);
    if (!g_siteArrived.exchange(nullptr) && FAILED(hr)) WaitForSingleObject(arrived.get(), 1000);  // SetSite is using it right now
    log("diagnostics: %08X, site %d", static_cast<unsigned>(hr), g_site != nullptr);
    if (FAILED(hr)) return hr;
    return g_site ? S_OK : E_NOINTERFACE;
}

// Advising on a UI thread can deadlock with another one, so it gets its own.
DWORD WINAPI watchThread(void*) {
    HRESULT hr = E_FAIL;
    guarded([&] {
        hr = connect();
        if (FAILED(hr)) return;
        auto watcher = winrt::make_self<Watcher>(std::exchange(g_site, nullptr));
        swapWatcher(watcher);
        {
            CompositionDiagnosticsOff off;
            hr = watcher->advise();
            g_compositionOff = off.used();
            log("DBG asked %d", off.asked());
        }
        if (FAILED(hr)) swapWatcher(nullptr);
    });
    log("watching: %08X, composition tracker off %d", static_cast<unsigned>(hr), g_compositionOff.load());
    g_error = hr;
    g_phase = SUCCEEDED(hr) ? Phase::Ready : Phase::Failed;
    return 0;
}

HANDLE g_thread = nullptr;

}  // namespace

void startWatching(Styler* styler) {
    g_styler = styler;
    g_stylerThread = GetCurrentThreadId();
    g_phase = Phase::Starting;
    g_error = S_OK;
    g_thread = CreateThread(nullptr, 0, watchThread, nullptr, 0, nullptr);
    if (!g_thread) {
        g_error = HRESULT_FROM_WIN32(GetLastError());
        g_phase = Phase::Failed;
    }
}

void stopWatching() {
    g_finished = swapWatcher(nullptr);
    if (g_finished) g_finished->unadvise();
    g_stylerThread = 0;
    g_styler = nullptr;
    g_phase = Phase::Idle;
}

void finishWatching() {
    if (g_thread) {
        WaitForSingleObject(g_thread, 10'000);
        CloseHandle(g_thread);
        g_thread = nullptr;
    }
    auto watcher = std::exchange(g_finished, nullptr);
    if (!watcher) return;
    // XAML calls the watcher without holding a reference. A thread that answers
    // a message after the unadvise has left any such call.
    for (DWORD thread : watcher->threads()) {
        HWND window = nullptr;
        EnumThreadWindows(thread, [](HWND w, LPARAM out) -> BOOL { *reinterpret_cast<HWND*>(out) = w; return FALSE; }, reinterpret_cast<LPARAM>(&window));
        DWORD pid = 0;
        if (window && GetWindowThreadProcessId(window, &pid) && pid == GetCurrentProcessId())
            SendMessageTimeoutW(window, WM_NULL, 0, 0, SMTO_ABORTIFHUNG, 3000, nullptr);
    }
}

Phase watchPhase() { return g_phase; }
HRESULT watchError() { return g_error; }
bool compositionDiagnosticsOff() { return g_compositionOff; }

HRESULT getClassObject(REFCLSID clsid, REFIID iid, void** out) {
    if (!out) return E_POINTER;
    *out = nullptr;
    if (clsid != kTapClsid) return CLASS_E_CLASSNOTAVAILABLE;
    HRESULT hr = E_FAIL;
    guarded([&] { hr = winrt::make<TapFactory>()->QueryInterface(iid, out); });
    return hr;
}

}  // namespace wt
