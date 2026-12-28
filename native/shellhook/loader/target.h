// The two programs the hook may enter, and how to reach the DLL inside them.
#pragma once
#include <windows.h>

#include <cstdint>
#include <filesystem>
#include <optional>
#include <string>
#include <vector>

#include "json.h"
#include "protocol.h"

namespace wt {

enum class App { Explorer, Start };

struct Target {
    App app{};
    DWORD pid = 0;
    int64_t started = 0;
    HWND window = nullptr;  // on the thread that runs the XAML we style
};

struct Answer { bool ok = false; json::Value value; };

// The taskbar's Explorer or this session's Start; empty with a reason if there
// is none. Both are checked to be the genuine files of this Windows.
std::optional<Target> findTarget(App app, std::string& why);

bool isRunning(DWORD pid, int64_t started);
HWND hostWindow(DWORD pid);
bool dllLoaded(DWORD pid);
// Ends the Start menu's program, never anything else.
bool endStart(DWORD pid);

// Gets the DLL loaded there. Empty string on success, else the reason.
std::string load(const Target& target, const std::filesystem::path& dll);

// What goes along with Command::Apply.
struct Parcel {
    std::string style;
    std::vector<uint8_t> pictures;
    uint32_t build = 0;
    std::wstring record, logs;
};
Answer send(DWORD pid, Command command, const Parcel& parcel = {});

}  // namespace wt
