#include "plan.h"

#include <algorithm>
#include <climits>

namespace wt {
namespace {

struct Part {
    std::string_view name;
    int firstBuild, lastBuild;
    std::string_view selector;
};

// The one place that knows element names. When Windows renames something, add a
// row with the first build it applies to; every row whose range fits is used.
constexpr int kAny = INT_MAX;
constexpr Part kParts[] = {
    // Taskbar
    {"bar.fill", 0, kAny, "Taskbar.TaskbarFrame > Grid#RootGrid > Taskbar.TaskbarBackground > Grid > Rectangle#BackgroundFill"},
    {"bar.stroke", 0, kAny, "Taskbar.TaskbarFrame > Grid#RootGrid > Taskbar.TaskbarBackground > Grid > Rectangle#BackgroundStroke"},
    {"bar.surface", 0, kAny, "Taskbar.TaskbarFrame > Grid#RootGrid > Taskbar.TaskbarBackground > Grid"},
    {"tray.text", 0, kAny, "TextBlock#TimeInnerTextBlock, TextBlock#DateInnerTextBlock"},
    {"task.indicator", 0, kAny, "Rectangle#RunningIndicator"},
    // Start
    {"start.surface", 0, kAny, "Border#AcrylicBorder"},
    {"start.overlay", 0, kAny, "Border#AcrylicOverlay"},
    {"start.recent", 0, kAny, "Grid#TopLevelSuggestionsRoot, Grid#SuggestionsParentContainer"},
    {"start.text", 0, kAny, "TextBlock#DisplayName"},
};

class Builder {
public:
    explicit Builder(int build) : build_(build) {}

    void part(std::string_view name, std::vector<Setter> setters) {
        add(std::string(name), partSelector(name, build_), std::move(setters));
    }

    void user(const std::vector<RawRule>& rules) {
        for (const auto& raw : rules) {
            std::vector<Setter> setters;
            for (const auto& [key, text] : raw.set) {
                size_t at = key.find('@');
                std::string name = key.substr(0, at);
                auto property = findProperty(name);
                if (!property) {
                    plan.warnings.push_back("Rules cannot set " + name.substr(0, 60));
                    continue;
                }
                std::string error;
                auto value = parseValue(*property, text, error);
                if (!value) {
                    plan.warnings.push_back(error);
                    continue;
                }
                setters.push_back({*property, at == key.npos ? "" : key.substr(at + 1), std::move(*value)});
            }
            add("rule: " + raw.selector.substr(0, 120), raw.selector, std::move(setters));
        }
    }

    Plan plan;

private:
    void add(std::string label, std::string_view selector, std::vector<Setter> setters) {
        std::string error;
        auto selectors = parseSelectors(selector, error);
        if (selectors.empty()) {
            plan.warnings.push_back(error);
            return;
        }
        if (!setters.empty()) plan.rules.push_back({std::move(label), std::move(selectors), std::move(setters)});
    }
    int build_;
};

}  // namespace

std::string partSelector(std::string_view part, int build) {
    std::string out;
    for (const auto& p : kParts) {
        if (p.name != part || build < p.firstBuild || build > p.lastBuild) continue;
        if (!out.empty()) out += ", ";
        out += p.selector;
    }
    return out;
}

Plan planTaskbar(const TaskbarStyle& s, int build) {
    Builder b(build);
    if (!s.styled) return b.plan;
    b.part("bar.fill", {{Property::Opacity, "", 0.0}});
    b.part("bar.stroke", {{Property::Opacity, "", 0.0}});
    b.part("bar.surface", {{Property::Background, "", *s.background}});
    if (s.text) b.part("tray.text", {{Property::Foreground, "", Brush{.color = *s.text}}});
    if (s.indicatorColor) b.part("task.indicator", {{Property::Fill, "", Brush{.color = *s.indicatorColor}}});
    if (s.height > 48) b.plan.warnings.push_back("A taskbar taller than 48 is not supported yet; it stays 48");
    b.user(s.rules);
    return b.plan;
}

Plan planStart(const StartStyle& s, int build) {
    Builder b(build);
    if (!s.styled) return b.plan;
    b.part("start.surface", {{Property::Background, "", *s.background}, {Property::CornerRadius, "", Corners{s.radius, s.radius, s.radius, s.radius}}});
    b.part("start.overlay", {{Property::Opacity, "", 0.0}});
    if (!s.showRecent) b.part("start.recent", {{Property::Visibility, "", Choice{1}}});
    if (s.text) b.part("start.text", {{Property::Foreground, "", Brush{.color = *s.text}}});
    b.user(s.rules);
    return b.plan;
}

}  // namespace wt
