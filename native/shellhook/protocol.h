// How the loader talks to the DLL inside Explorer and Start.
//
// The loader puts a Request into an unnamed shared memory section, duplicates
// the handle into the target process and sends kMessage to the DLL's
// message-only window. Unnamed means there is nothing for other programs to
// open, and it also works for Start, whose sandbox cannot read our data folder.
#pragma once
#include <windows.h>

#include <cstdint>

namespace wt {

inline constexpr wchar_t kHostClass[] = L"WinThemrShellHost";
inline constexpr wchar_t kDllName[] = L"winthemr_shell.dll";
inline constexpr char kHookExport[] = "WinThemrHook";
inline constexpr wchar_t kWakeMessage[] = L"WinThemrShellWake";
inline constexpr UINT kMessage = WM_APP + 0x57;
inline constexpr uint32_t kMagic = 0x4D544857;  // "WHTM"
inline constexpr uint32_t kProtocol = 3;
inline constexpr uint32_t kSectionBytes = 16 * 1024 * 1024;

enum class Command : uint32_t { Apply = 1, Detach = 2, Status = 3, Tree = 4 };

struct Request {
    uint32_t magic;
    uint32_t protocol;
    Command command;
    uint32_t inputBytes;    // of style JSON in `data`
    uint32_t pictureBytes;  // of icon pictures right after it
    uint32_t outputBytes;  // written by the DLL
    uint32_t ok;           // written by the DLL
    uint32_t build;        // Windows build, read once by the loader
    wchar_t logs[520];
    // Note of this attach, removed when the program ends normally.
    wchar_t record[520];
    char data[1];
};
inline constexpr uint32_t kDataBytes = kSectionBytes - static_cast<uint32_t>(sizeof(Request));

}  // namespace wt
