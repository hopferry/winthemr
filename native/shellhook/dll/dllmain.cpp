#include <windows.h>

#include <iterator>

#include "diagnostics.h"
#include "host.h"
#include "protocol.h"

namespace {

HMODULE g_module = nullptr;

// The only programs this DLL agrees to be loaded into. The loader is one of
// them because Windows needs the DLL there to install the hook.
bool allowedProcess() {
    wchar_t path[MAX_PATH];
    DWORD length = GetModuleFileNameW(nullptr, path, MAX_PATH);
    if (!length || length == MAX_PATH) return false;
    const wchar_t* name = wcsrchr(path, L'\\');
    name = name ? name + 1 : path;
    for (const wchar_t* allowed : {L"explorer.exe", L"StartMenuExperienceHost.exe", L"winthemr-hook.exe"})
        if (lstrcmpiW(name, allowed) == 0) return true;
    return false;
}

}  // namespace

HMODULE wt::thisModule() { return g_module; }

BOOL APIENTRY DllMain(HMODULE module, DWORD reason, void* processEnding) {
    if (reason == DLL_PROCESS_ATTACH) {
        g_module = module;
        return allowedProcess();
    }
    if (reason == DLL_PROCESS_DETACH && processEnding) wt::processEnding();
    return TRUE;
}

// A window hook on the one thread that owns the taskbar or Start. It is there
// only for the moment the loader needs to get this DLL loaded.
extern "C" LRESULT CALLBACK WinThemrHook(int code, WPARAM wParam, LPARAM lParam) {
    static const UINT wake = RegisterWindowMessageW(wt::kWakeMessage);
    if (code == HC_ACTION && reinterpret_cast<const CWPSTRUCT*>(lParam)->message == wake) wt::wakeHost();
    return CallNextHookEx(nullptr, code, wParam, lParam);
}

STDAPI DllGetClassObject(REFCLSID clsid, REFIID iid, void** out) { return wt::getClassObject(clsid, iid, out); }

STDAPI DllCanUnloadNow() { return S_FALSE; }  // the host decides when to unload
