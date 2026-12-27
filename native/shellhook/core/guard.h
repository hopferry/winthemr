// Crash guard. The loader notes every attach; if the shell process it attached
// to is gone soon after without a clean end, that counts as a crash. Two in a
// row and the hook stays off until the user removes the note.
#pragma once
#include <cstdint>
#include <optional>
#include <string>

namespace wt {

inline constexpr int64_t kCrashWindowSeconds = 120;
inline constexpr int kCrashLimit = 2;

struct AttachRecord {
    uint32_t pid = 0;
    int64_t processStart = 0;  // tells a reused pid apart
    int64_t attachedAt = 0;    // unix seconds
    int64_t bootAt = 0;        // a restart of Windows is not a crash
    int crashes = 0;
    std::string encode() const;
    static std::optional<AttachRecord> decode(const std::string& text);
};

struct GuardInput {
    std::optional<AttachRecord> last;
    bool stillRunning = false;  // the recorded process still exists
    int64_t endedAt = 0;        // when it ended, 0 if unknown
    int64_t now = 0;
    int64_t bootAt = 0;
};
struct GuardVerdict { int crashes = 0; bool disable = false; };

GuardVerdict judge(const GuardInput& input);

}  // namespace wt
