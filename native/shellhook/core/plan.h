// Turns a style into rules on the visual tree. All element names the hook knows
// live in one table (plan.cpp) with the Windows builds they belong to.
#pragma once
#include <string>
#include <vector>

#include "selector.h"
#include "style.h"

namespace wt {

struct Setter {
    enum class When { Always, Dark, Light };  // the mode Windows is in
    Property property{};
    std::string state;  // visual state this value is for, empty = always
    Value value;
    When when = When::Always;
};

struct Rule {
    std::string label;  // shown in `status` next to the number of matches
    std::vector<Selector> selectors;
    std::vector<Setter> setters;
};

struct Plan {
    std::vector<Rule> rules;
    std::vector<std::string> warnings;
};

inline constexpr double kBarHeight = 48;  // the taskbar window, fixed by Windows

// Where the bar sits inside the taskbar window.
struct BarLayout { double height = kBarHeight, top = 0, bottom = 0, side = 0; };
BarLayout layoutBar(const TaskbarStyle& style);
// The same style with only colours left, for a bar of any other shape.
TaskbarStyle withoutLayout(TaskbarStyle style);

// `icons`: also find the pictures of the apps and of Windows' own buttons.
Plan planTaskbar(const TaskbarStyle& style, int build, bool icons = false);
Plan planStart(const StartStyle& style, int build, bool icons = false);

}  // namespace wt
