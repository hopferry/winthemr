#include "icons.h"

#include <algorithm>
#include <cmath>

namespace wt {
namespace {

std::string lower(std::string_view s) {
    std::string out(s);
    for (char& c : out)
        if (c >= 'A' && c <= 'Z') c = static_cast<char>(c - 'A' + 'a');
    return out;
}

}  // namespace

std::vector<std::string> appNames(std::string_view id) {
    std::string app = lower(id);
    std::vector<std::string> names{app};
    // Web apps carry their browser's name, but they are not the browser.
    if (app.empty() || app.find("_crx_") != app.npos) return names;
    if (size_t cut = app.find_last_of("\\/"); cut != app.npos && cut + 1 < app.size()) names.push_back(app.substr(cut + 1));
    if (app.ends_with(".exe")) return names;
    // Office adds its version: "Microsoft.Office.WINWORD.EXE.15".
    if (size_t dot = app.rfind('.'); dot != app.npos && dot + 1 < app.size() && app.find_first_not_of("0123456789", dot + 1) == app.npos)
        names.push_back(app.substr(0, dot));
    // Family_publisher!App, and browsers add a profile: "Chrome.Profile 1".
    std::string family = app.substr(0, app.find_first_of("!_"));
    if (family.empty()) return names;
    names.push_back(family);
    if (size_t profile = family.find(".profile "); profile != family.npos) names.push_back(family.substr(0, profile));
    return names;
}

void IconPack::add(std::string_view app, const std::string& file) {
    auto at = std::find(pictures.begin(), pictures.end(), file);
    if (at == pictures.end()) {
        if (pictures.size() == kMaxPictures) return;
        at = pictures.insert(at, file);
    }
    apps.emplace_back(lower(app), static_cast<size_t>(at - pictures.begin()));
}

int IconPack::find(std::string_view id) const {
    for (const auto& name : appNames(id))
        if (int picture = exact(name); picture >= 0) return picture;
    return -1;
}

int IconPack::exact(std::string_view name) const {
    const std::string wanted = lower(name);
    for (const auto& [app, picture] : apps)
        if (app == wanted) return static_cast<int>(picture);
    return -1;
}

int IconPack::pinned(std::string_view text) const {
    constexpr std::string_view kPin = "pin:";
    const std::string shown = lower(text);
    int best = -1;
    size_t length = 0;
    for (const auto& [app, picture] : apps) {
        if (!app.starts_with(kPin)) continue;
        std::string_view name = std::string_view(app).substr(kPin.size());
        if (name.size() <= length || !shown.starts_with(name)) continue;
        std::string_view rest = std::string_view(shown).substr(name.size());
        if (!rest.empty() && rest.front() != ' ') continue;
        // With more after a dash it is the title of a window, and that can
        // start with anything.
        if (size_t dash = rest.find(" - "); dash != rest.npos && (dash != 0 || rest.find(" - ", 3) != rest.npos)) continue;
        best = static_cast<int>(picture);
        length = name.size();
    }
    return best;
}

std::vector<uint8_t> scalePicture(const uint8_t* pixels, int from, int to) {
    std::vector<uint8_t> out(static_cast<size_t>(to) * to * 4);
    const double step = static_cast<double>(from) / to;
    // How much of source pixel `i` lies between `a` and `b`.
    auto share = [](int i, double a, double b) { return std::min(b, i + 1.0) - std::max(a, static_cast<double>(i)); };
    for (int y = 0; y < to; ++y) {
        const double top = y * step, bottom = top + step;
        for (int x = 0; x < to; ++x) {
            const double left = x * step, right = left + step;
            double sum[4]{}, area = 0;
            for (int sy = static_cast<int>(top); sy < from && sy < bottom; ++sy) {
                for (int sx = static_cast<int>(left); sx < from && sx < right; ++sx) {
                    double w = share(sy, top, bottom) * share(sx, left, right);
                    if (w <= 0) continue;
                    const uint8_t* p = pixels + (static_cast<size_t>(sy) * from + sx) * 4;
                    for (int c = 0; c < 4; ++c) sum[c] += w * p[c];
                    area += w;
                }
            }
            uint8_t* q = out.data() + (static_cast<size_t>(y) * to + x) * 4;
            for (int c = 0; c < 4; ++c) q[c] = static_cast<uint8_t>(area > 0 ? std::lround(sum[c] / area) : 0);
        }
    }
    return out;
}

}  // namespace wt
