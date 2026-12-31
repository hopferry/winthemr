// What hook\style.json says, after checking. Mirrors Taskbar and StartMenu in
// crates/theme/src/model.rs, limited to what the hook draws.
#pragma once
#include <optional>
#include <string>
#include <string_view>
#include <utility>
#include <vector>

#include "icons.h"
#include "json.h"
#include "values.h"

namespace wt {

inline constexpr size_t kMaxRules = 400;
inline constexpr size_t kMaxSettersPerRule = 40;

struct Border { Color color; double width = 0; };

struct RawRule {
    std::string selector;
    std::vector<std::pair<std::string, std::string>> set;
};

enum class BarMode { Full, Floating, Islands, Hidden };
enum class Indicator { Line, Dot, Glow, None };

struct TaskbarStyle {
    bool styled = false;
    BarMode mode = BarMode::Full;
    std::optional<Brush> background;  // empty = keep the Windows background
    std::optional<Border> border;
    double radius = 0, margin = 0, height = 0, iconSize = 0, itemSpacing = 0;
    std::optional<Color> text;
    Indicator indicator = Indicator::Line;
    std::optional<Color> indicatorColor;
    Color accent{0x7C, 0x5C, 0xFF, 255};  // from the palette
    std::string clockFormat;
    double magnify = 1;  // of pictures near the pointer
    bool volumeWheel = false;
    std::vector<RawRule> rules;

    // Whether it does something when the pointer is over it; also a bar that is not styled.
    bool answers() const { return (magnify > 1 || volumeWheel) && !(styled && mode == BarMode::Hidden); }
};

struct StartStyle {
    bool styled = false;
    std::optional<Brush> background;
    std::optional<Border> border;
    double radius = 0;
    std::optional<Color> text;
    bool showSearch = true, showUser = true, showPower = true, showRecent = true;
    std::vector<RawRule> rules;
};

struct Style {
    TaskbarStyle taskbar;
    StartStyle start;
    IconPack icons;  // also for a taskbar or Start that is not styled
    bool iconsOnTaskbar = true, iconsInStart = false;

    bool usesTaskbar() const { return taskbar.styled || taskbar.answers() || taskbarIcons(); }
    bool usesStart() const { return start.styled || startIcons(); }
    bool taskbarIcons() const { return iconsOnTaskbar && !icons.empty(); }
    bool startIcons() const { return iconsInStart && !icons.empty(); }
    std::vector<std::string> warnings;
};

// Throws json::Error with a plain explanation when the file cannot be used.
Style parseStyle(std::string_view json);

}  // namespace wt
