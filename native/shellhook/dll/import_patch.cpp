#include "import_patch.h"

#include <windows.h>

#include <atomic>
#include <cstring>

namespace wt {
namespace {

using OpenKey = decltype(&RegOpenKeyExW);
using QueryValue = decltype(&RegQueryValueExW);

std::atomic<DWORD> g_thread{0};
std::atomic<bool> g_used{false};
std::atomic<bool> g_asked{false};
void** g_openSlot = nullptr;
void** g_querySlot = nullptr;
OpenKey g_open = nullptr;
QueryValue g_query = nullptr;

LSTATUS WINAPI openKey(HKEY key, LPCWSTR sub, DWORD options, REGSAM access, PHKEY result) {
    LSTATUS status = RegOpenKeyExW(key, sub, options, access, result);
    if (g_thread == GetCurrentThreadId() && sub && wcsstr(sub, L"XAML")) g_asked = true;
    // The key normally does not exist and XAML then never asks for the value,
    // so give it one that does.
    if (status != ERROR_SUCCESS && g_thread == GetCurrentThreadId() && key == HKEY_LOCAL_MACHINE && sub &&
        _wcsicmp(sub, L"Software\\Microsoft\\XAML\\Debug") == 0)
        return RegOpenKeyExW(key, L"Software\\Microsoft", options, access, result);
    return status;
}

LSTATUS WINAPI queryValue(HKEY key, LPCWSTR name, LPDWORD reserved, LPDWORD type, LPBYTE data, LPDWORD size) {
    if (g_thread != GetCurrentThreadId() || !name || _wcsicmp(name, L"DisableCompositionDiag") != 0)
        return RegQueryValueExW(key, name, reserved, type, data, size);
    g_used = true;
    if (type) *type = REG_DWORD;
    DWORD room = size ? *size : 0;
    if (size) *size = sizeof(DWORD);
    if (!data) return ERROR_SUCCESS;
    if (room < sizeof(DWORD)) return ERROR_MORE_DATA;
    const DWORD one = 1;
    std::memcpy(data, &one, sizeof one);
    return ERROR_SUCCESS;
}

void** findImport(HMODULE module, const char* function) {
    auto* base = reinterpret_cast<BYTE*>(module);
    auto* nt = reinterpret_cast<IMAGE_NT_HEADERS*>(base + reinterpret_cast<IMAGE_DOS_HEADER*>(base)->e_lfanew);
    const auto& directory = nt->OptionalHeader.DataDirectory[IMAGE_DIRECTORY_ENTRY_IMPORT];
    if (!directory.VirtualAddress) return nullptr;
    for (auto* d = reinterpret_cast<IMAGE_IMPORT_DESCRIPTOR*>(base + directory.VirtualAddress); d->Name; ++d) {
        if (!d->OriginalFirstThunk) continue;
        auto* names = reinterpret_cast<IMAGE_THUNK_DATA*>(base + d->OriginalFirstThunk);
        auto* slots = reinterpret_cast<IMAGE_THUNK_DATA*>(base + d->FirstThunk);
        for (; names->u1.AddressOfData; ++names, ++slots) {
            if (IMAGE_SNAP_BY_ORDINAL(names->u1.Ordinal)) continue;
            auto* import = reinterpret_cast<IMAGE_IMPORT_BY_NAME*>(base + names->u1.AddressOfData);
            if (std::strcmp(import->Name, function) == 0) return reinterpret_cast<void**>(&slots->u1.Function);
        }
    }
    return nullptr;
}

bool writeSlot(void** slot, void* value) {
    DWORD old;
    if (!VirtualProtect(slot, sizeof *slot, PAGE_READWRITE, &old)) return false;
    InterlockedExchangePointer(slot, value);
    VirtualProtect(slot, sizeof *slot, old, &old);
    return true;
}

}  // namespace

CompositionDiagnosticsOff::CompositionDiagnosticsOff() {
    g_used = false;
    g_asked = false;
    HMODULE xaml = GetModuleHandleW(L"Windows.UI.Xaml.dll");
    if (!xaml) return;
    g_openSlot = findImport(xaml, "RegOpenKeyExW");
    g_querySlot = findImport(xaml, "RegQueryValueExW");
    if (!g_openSlot || !g_querySlot) { g_openSlot = g_querySlot = nullptr; return; }
    g_open = reinterpret_cast<OpenKey>(*g_openSlot);
    g_query = reinterpret_cast<QueryValue>(*g_querySlot);
    g_thread = GetCurrentThreadId();
    writeSlot(g_openSlot, reinterpret_cast<void*>(&openKey));
    writeSlot(g_querySlot, reinterpret_cast<void*>(&queryValue));
}

CompositionDiagnosticsOff::~CompositionDiagnosticsOff() {
    g_thread = 0;
    if (!g_openSlot) return;
    writeSlot(g_openSlot, reinterpret_cast<void*>(g_open));
    writeSlot(g_querySlot, reinterpret_cast<void*>(g_query));
    g_openSlot = g_querySlot = nullptr;
}

// XAML asks once per process; a later attach gets the answer it remembered.
bool CompositionDiagnosticsOff::used() const { return g_used; }
bool CompositionDiagnosticsOff::asked() const { return g_asked; }

}  // namespace wt
