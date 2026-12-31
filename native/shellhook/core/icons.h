// Icon packs on the taskbar and in Start: which picture belongs to which
// button, and scaling the pictures. The names follow
// crates/theme/src/iconpack.rs; those with a prefix come from the engine:
//   wt:start, wt:search, wt:taskview, wt:widgets   the taskbar's own buttons
//   wt:other                                       apps nobody knows
//   pin:<name>     a pinned shortcut, name:<name>  an app, as Windows shows it
#pragma once
#include <cstdint>
#include <string>
#include <string_view>
#include <utility>
#include <vector>

namespace wt {

inline constexpr size_t kMaxIconNames = 4000;
inline constexpr size_t kMaxPictures = 256;
inline constexpr int kPictureSize = 96;  // 24 at 400 percent

struct IconPack {
    std::vector<std::string> pictures;                // files, each once
    std::vector<std::pair<std::string, size_t>> apps;  // lower case name -> picture

    bool empty() const { return apps.empty(); }
    void add(std::string_view app, const std::string& file);
    // Index into `pictures`, or -1. `id` is what the taskbar calls the app: an
    // AppUserModelID or the path of the program.
    int find(std::string_view id) const;
    // For one exact name, such as "wt:start".
    int exact(std::string_view name) const;
    // For a pin, by the text of its button: the name with something about its
    // state after it, "Notepad pinned" or "Notepad - 1 running window".
    int pinned(std::string_view text) const;
};

// The names an app can be listed under, most exact first, in lower case.
std::vector<std::string> appNames(std::string_view id);

// Square BGRA pictures with premultiplied alpha. Averages whole areas, which
// keeps small icons crisp without ringing.
std::vector<uint8_t> scalePicture(const uint8_t* pixels, int from, int to);

}  // namespace wt
