// Icon packs on the taskbar: which picture belongs to which button, and
// scaling the pictures. The names follow crates/theme/src/iconpack.rs.
#pragma once
#include <cstdint>
#include <string>
#include <string_view>
#include <utility>
#include <vector>

namespace wt {

inline constexpr size_t kMaxIconNames = 4000;
inline constexpr size_t kMaxPictures = 96;
inline constexpr int kPictureSize = 96;  // 24 at 400 percent

struct IconPack {
    std::vector<std::string> pictures;                // files, each once
    std::vector<std::pair<std::string, size_t>> apps;  // lower case name -> picture

    bool empty() const { return apps.empty(); }
    void add(std::string_view app, const std::string& file);
    // Index into `pictures`, or -1. `id` is what the taskbar calls the app: an
    // AppUserModelID or the path of the program.
    int find(std::string_view id) const;
};

// The names an app can be listed under, most exact first, in lower case.
std::vector<std::string> appNames(std::string_view id);

// Square BGRA pictures with premultiplied alpha. Averages whole areas, which
// keeps small icons crisp without ringing.
std::vector<uint8_t> scalePicture(const uint8_t* pixels, int from, int to);

}  // namespace wt
