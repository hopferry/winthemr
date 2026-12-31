#include "plan.h"

#include <algorithm>
#include <climits>
#include <optional>
#include <utility>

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
    {"bar.stroke", 0, kAny,
     "Taskbar.TaskbarFrame > Grid#RootGrid > Taskbar.TaskbarBackground > Grid > Rectangle#BackgroundStroke, "
     "Taskbar.TaskbarFrame > Grid#RootGrid > Rectangle#ScreenEdgeStroke"},
    {"bar.surface", 0, kAny, "Taskbar.TaskbarFrame > Grid#RootGrid > Taskbar.TaskbarBackground > Grid"},
    {"bar.items", 0, kAny, "Taskbar.TaskbarFrame > Grid#RootGrid > ItemsRepeater#TaskbarFrameRepeater"},
    {"bar.root", 0, kAny, "Taskbar.TaskbarFrame > Grid#RootGrid"},
    {"widgets.surface", 0, kAny, "Taskbar.AugmentedEntryPointButton Border#BackgroundElement"},
    {"widgets.button", 0, kAny, "Taskbar.AugmentedEntryPointButton"},
    // From 25H2 on there is one more Grid around the magnifier on its own.
    {"search.surface", 0, kAny, "SearchUx.SearchUI.SearchButtonRootGrid Border#BackgroundElement"},
    {"task.button", 0, kAny, "Taskbar.TaskListButton"},
    {"task.tile", 0, kAny,
     "Taskbar.TaskListButton > *#IconPanel@CommonStates > Border#BackgroundElement, "
     "Taskbar.TaskListButtonPanel@CommonStates Border#BackgroundElement, "
     "SearchUx.SearchUI.SearchIconButton > SearchUx.SearchUI.SearchButtonRootGrid@CommonStates Border#BackgroundElement"},
    {"task.icon", 0, kAny,
     "Taskbar.TaskListButton Image#Icon, "
     "Taskbar.ExperienceToggleButton > Taskbar.TaskListButtonPanel AnimatedVisualPlayer#Icon"},
    {"task.image", 0, kAny, "Taskbar.TaskListButton Image#Icon"},
    // Start, the desktop switcher and the magnifier are animations.
    {"task.glyph", 0, kAny,
     "Taskbar.ExperienceToggleButton AnimatedVisualPlayer#Icon, "
     "SearchUx.SearchUI.SearchButtonRootGrid AnimatedVisualPlayer#Icon"},
    {"widgets.image", 0, kAny,
     "Taskbar.AugmentedEntryPointButton Image#BadgeAnchorSmallTicker, Taskbar.AugmentedEntryPointButton Image#BadgeAnchorLargeTicker"},
    // Up to 24H2 the state groups sit on a panel type of its own, from 25H2 on
    // a plain Grid; both are called IconPanel.
    {"task.indicator", 0, kAny, "Taskbar.TaskListButton > *#IconPanel@RunningIndicatorStates > Rectangle#RunningIndicator"},
    {"task.label", 0, kAny, "Taskbar.TaskbarFrame TextBlock#LabelControl"},
    {"tray.frame", 0, kAny, "SystemTray.SystemTrayFrame"},
    {"tray.surface", 0, kAny, "SystemTray.SystemTrayFrame > *#SystemTrayFrameGrid"},
    {"tray.text", 0, kAny,
     "SystemTray.SystemTrayFrame SystemTray.AdaptiveTextBlock#Base > TextBlock, "
     "SystemTray.SystemTrayFrame SystemTray.AdaptiveTextBlock#Underlay > TextBlock, "
     "SystemTray.SystemTrayFrame SystemTray.LanguageTextIconContent TextBlock, "
     "SystemTray.DateTimeIconContent TextBlock"},
    {"clock.time", 0, kAny, "SystemTray.DateTimeIconContent TextBlock#TimeInnerTextBlock"},
    {"clock.date", 0, kAny, "SystemTray.DateTimeIconContent TextBlock#DateInnerTextBlock"},
    // Start: StartDocked.* is the menu up to 24H2, StartMenu.StartBlendedFlexFrame
    // the one with everything on a single page.
    {"start.surface", 0, kAny, "StartDocked.LauncherFrame Border#AcrylicBorder, StartMenu.StartBlendedFlexFrame Border#AcrylicBorder"},
    {"start.overlay", 0, kAny, "StartDocked.LauncherFrame Border#AcrylicOverlay, StartMenu.StartBlendedFlexFrame Border#AcrylicOverlay"},
    {"start.shadow", 0, kAny, "Border#RootGridDropShadow, Border#StartDropShadow"},
    {"start.search", 0, kAny, "StartDocked.SearchBoxToggleButton, StartMenu.SearchBoxToggleButton"},
    {"start.search.box", 0, kAny, "StartDocked.SearchBoxToggleButton Border#BorderElement, StartMenu.SearchBoxToggleButton Border#BorderElement"},
    {"start.user", 0, kAny, "StartDocked.UserTileView > StartDocked.NavigationPaneButton#UserTileButton"},
    {"start.power", 0, kAny, "StartDocked.PowerOptionsView > StartDocked.NavigationPaneButton#PowerButton"},
    {"start.recent", 0, kAny,
     "StartMenu.StartHome Grid#TopLevelSuggestionsRoot, "
     "StartMenu.StartInnerFrame Grid#TopLevelSuggestionsListHeader, StartMenu.StartInnerFrame Grid#TopLevelSuggestionsContainer, "
     "StartMenu.StartInnerFrame Grid#NoTopLevelSuggestionsText"},
    {"start.text", 0, kAny, "StartDocked.LauncherFrame TextBlock, StartMenu.StartBlendedFlexFrame TextBlock"},
    {"start.text.soft", 0, kAny,
     "StartDocked.SearchBoxToggleButton TextBlock#PlaceholderText, StartMenu.SearchBoxToggleButton TextBlock#PlaceholderText"},
    {"start.button", 0, kAny, "StartMenu.StartInnerFrame Button#ShowAllAppsButton > ContentPresenter"},
    {"start.image", 0, kAny,
     "StartDocked.LauncherFrame GridViewItem Image#Logo, StartDocked.LauncherFrame ListViewItem Image, "
     "StartMenu.StartBlendedFlexFrame GridViewItem Image#Logo, StartMenu.StartBlendedFlexFrame Image#AllAppsTileLogo, "
     "StartMenu.StartBlendedFlexFrame ListViewItem Image"},
    {"start.glass", 0, kAny,
     "StartDocked.SearchBoxToggleButton Image#SearchIconOff, StartDocked.SearchBoxToggleButton Image#SearchIconOn, "
     "StartMenu.SearchBoxToggleButton Image#SearchIconOff, StartMenu.SearchBoxToggleButton Image#SearchIconOn"},
    {"start.group", 0, kAny, "StartMenu.CategoryControl > Grid#RootGrid > Border"},
};

std::string partSelector(std::string_view part, int build) {
    std::string out;
    for (const auto& p : kParts) {
        if (p.name != part || build < p.firstBuild || build > p.lastBuild) continue;
        if (!out.empty()) out += ", ";
        out += p.selector;
    }
    return out;
}

class Builder {
public:
    explicit Builder(int build) : build_(build) {}

    void part(std::string_view name, std::vector<Setter> setters) {
        add(std::string(name), partSelector(name, build_), std::move(setters), true);
    }
    // Only finds the elements, for behaviour that lives in the DLL.
    void watch(std::string_view name) { part(name, {}); }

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
    void add(std::string label, std::string_view selector, std::vector<Setter> setters, bool keepEmpty = false) {
        std::string error;
        auto selectors = parseSelectors(selector, error);
        if (selectors.empty()) {
            plan.warnings.push_back(error);
            return;
        }
        if (keepEmpty || !setters.empty()) plan.rules.push_back({std::move(label), std::move(selectors), std::move(setters)});
    }
    int build_;
};

}  // namespace

BarLayout layoutBar(const TaskbarStyle& s) {
    BarLayout l;
    bool apart = s.mode == BarMode::Floating || s.mode == BarMode::Islands;
    if (!apart) {
        l.height = s.height > 0 ? std::clamp(s.height, 24.0, kBarHeight) : kBarHeight;
        l.top = kBarHeight - l.height;  // stays on the screen edge
        return l;
    }
    // The taskbar window is 48 tall whatever we do, so the gap above and below
    // comes out of that; icons need about 40.
    double gap = s.margin > 0 ? std::clamp(s.margin, 4.0, 8.0) : 0;
    l.height = kBarHeight - gap;
    if (s.height > 0) l.height = std::clamp(s.height, 24.0, l.height);
    l.top = l.bottom = (kBarHeight - l.height) / 2;
    l.side = s.margin;
    return l;
}

TaskbarStyle withoutLayout(TaskbarStyle s) {
    if (s.mode != BarMode::Hidden) s.mode = BarMode::Full;
    s.border.reset();  // only the edge towards the screen has one
    s.radius = s.margin = s.height = s.iconSize = s.itemSpacing = 0;
    // Both are drawn below the icon, in shapes of their own.
    if (s.indicator == Indicator::Dot || s.indicator == Indicator::Glow) s.indicator = Indicator::Line;
    s.magnify = 1;
    s.rules.clear();
    return s;
}

Plan planTaskbar(const TaskbarStyle& s, int build, bool icons) {
    Builder b(build);
    if (s.answers()) b.watch("bar.root");
    if (icons || (s.answers() && s.magnify > 1)) for (const char* part : {"task.image", "task.glyph", "widgets.image"}) b.watch(part);
    if (!s.styled) return std::move(b.plan);
    auto& warnings = b.plan.warnings;
    if (s.mode == BarMode::Hidden) {
        b.part("bar.root", {{Property::Opacity, "", 0.0}});
        b.part("tray.surface", {{Property::Opacity, "", 0.0}});
        b.user(s.rules);
        return std::move(b.plan);
    }
    if (s.height > kBarHeight) warnings.push_back("The taskbar can be made lower than 48, not taller, so it stays at the Windows height");
    const auto l = layoutBar(s);
    const bool islands = s.mode == BarMode::Islands, full = s.mode == BarMode::Full;
    const double r = std::min(s.radius, l.height / 2);
    const Corners corners = full ? Corners{r, r, 0, 0} : Corners{r, r, r, r};
    constexpr Color kWhite{255, 255, 255, 255};
    const bool lightBar = s.text && s.text->isDark();
    const Brush background = s.background.value_or(Brush{.color = {0, 0, 0, 0}});

    b.part("bar.fill", {{Property::Opacity, "", 0.0}});
    b.part("bar.stroke", {{Property::Opacity, "", 0.0}});

    if (s.text) {
        // Windows picks these for its own light or dark bar, not for this one.
        // Like Windows, a light bar gets white tiles: dark ones look dirty.
        std::vector<Setter> tile;
        auto shade = [&](const char* state, double onDark, double onLight) {
            tile.push_back({Property::Background, state, Brush{.color = lightBar ? kWhite.alpha(onLight) : s.text->alpha(onDark)}});
            tile.push_back({Property::BorderBrush, state, Brush{.color = s.text->alpha(lightBar ? 0.08 : onDark / 2)}});
        };
        for (const char* state : {"ActiveNormal", "MultiWindowActive"}) shade(state, 0.13, 0.6);
        for (const char* state : {"ActivePointerOver", "MultiWindowPointerOver"}) shade(state, 0.18, 0.75);
        for (const char* state : {"ActivePressed", "MultiWindowPressed", "InactivePointerOver"}) shade(state, 0.09, 0.45);
        shade("InactivePressed", 0.06, 0.3);
        b.part("task.tile", std::move(tile));
    }

    auto surface = [&](std::optional<Thickness> margin) {
        std::vector<Setter> v{{Property::Background, "", background}, {Property::CornerRadius, "", corners}};
        if (margin) v.push_back({Property::Margin, "", *margin});
        if (s.border) {
            double w = s.border->width;
            v.push_back({Property::BorderBrush, "", Brush{.color = s.border->color}});
            v.push_back({Property::BorderThickness, "", full ? Thickness{0, w, 0, 0} : Thickness{w, w, w, w}});
        }
        return v;
    };
    // Islands get their margins later, from where the icons are.
    if (islands || l.side > 0 || l.top > 0 || l.bottom > 0) b.part("bar.surface", surface(Thickness{l.side, l.top, l.side, l.bottom}));
    else b.part("bar.surface", surface({}));
    if (islands) {
        b.part("tray.surface", surface(Thickness{0, l.top, 0, l.bottom}));
        b.part("widgets.surface", surface({}));  // already inset by itself
    } else if (l.top != l.bottom) {
        b.part("tray.surface", {{Property::Margin, "", Thickness{0, l.top, 0, l.bottom}}});
    }
    // Rounded ends need some room before the first icon.
    const double inset = full ? 0 : l.side + std::min(r / 2, 8.0);
    if (inset > 0 || l.top != l.bottom) {
        b.part("bar.items", {{Property::Margin, "", Thickness{inset, l.top - l.bottom, inset, 0}}});
        b.part("tray.frame", {{Property::Margin, "", Thickness{0, 0, islands ? l.side : inset, 0}}});
    } else {
        b.watch("bar.items");
    }

    // The widgets button has a fixed height inside, so on a low bar it has to
    // reach over the edges to stay centred.
    if (const double over = (l.top - l.bottom) / 2; over > 0) b.part("widgets.button", {{Property::Margin, "", Thickness{0, -over, 0, -over}}});

    if (s.iconSize > 0) {
        double size = std::clamp(s.iconSize, 14.0, std::min(36.0, l.height - 8));
        if (size != s.iconSize) warnings.push_back("Taskbar icons were limited to " + json::write(size));
        b.part("task.icon", {{Property::Width, "", size}, {Property::Height, "", size}});
    }
    if (s.itemSpacing > 0) {
        double half = std::min(s.itemSpacing, 32.0) / 2;
        b.part("task.button", {{Property::Margin, "", Thickness{half, 0, half, 0}}});
    }
    if (s.text) {
        const Brush text{.color = *s.text};
        b.part("tray.text", {{Property::Foreground, "", text}});
        b.part("task.label", {{Property::Foreground, "", text}});
        // Windows keeps the magnifier, the text and the box of the search field
        // readable together, on any bar. Only in the opposite mode do they not
        // stand out from this bar, so there they get something solid behind.
        const Brush back{.color = lightBar ? Color{32, 32, 32, 235} : Color{255, 255, 255, 235}};
        b.part("search.surface", {{Property::Background, "", back, lightBar ? Setter::When::Dark : Setter::When::Light}});
    }

    const Color mark = s.indicatorColor.value_or(s.accent);
    constexpr const char* kIdle = "InactiveRunningIndicator";
    switch (s.indicator) {
        case Indicator::Line:
            if (s.indicatorColor) b.part("task.indicator", {{Property::Fill, "", Brush{.color = mark}}, {Property::Fill, kIdle, Brush{.color = mark.alpha(0.6)}}});
            break;
        case Indicator::Dot: {
            // Explorer animates the width up to 16, and a smaller limit would
            // cut the shape off. So it is always 16 wide, with the dot painted
            // in the middle.
            auto dot = [&](double strength) {
                Color c = mark.alpha(strength);
                return Brush{.kind = Brush::Kind::Radial, .stops = {{c, 0}, {c, 0.8}, {c.alpha(0), 1}}, .centerX = 0.5, .centerY = 0.5, .radiusX = 3.0 / 16, .radiusY = 0.5};
            };
            b.part("task.indicator", {{Property::Fill, "", dot(1)}, {Property::Fill, kIdle, dot(0.6)}, {Property::MinWidth, "", 16.0},
                                      {Property::MaxWidth, "", 16.0}, {Property::MinHeight, "", 6.0}, {Property::RadiusX, "", 0.0}, {Property::RadiusY, "", 0.0}});
            break;
        }
        case Indicator::Glow: {
            auto glow = [&](double strength) {
                Brush g{.kind = Brush::Kind::Radial, .centerX = 0.5, .centerY = 1, .radiusX = 0.5, .radiusY = 1};
                // Falls off smoothly rather than in a straight line, like light.
                for (auto [offset, level] : {std::pair{0.0, 1.0}, {0.12, 0.75}, {0.35, 0.32}, {0.65, 0.08}, {1.0, 0.0}})
                    g.stops.push_back({mark.alpha(level * strength), offset});
                return g;
            };
            b.part("task.indicator", {{Property::Fill, "", glow(1)}, {Property::Fill, kIdle, glow(0.55)}, {Property::MinWidth, "", 40.0},
                                      {Property::MaxWidth, "", 40.0}, {Property::MinHeight, "", 20.0}, {Property::RadiusX, "", 0.0}, {Property::RadiusY, "", 0.0}});
            break;
        }
        case Indicator::None: b.part("task.indicator", {{Property::Opacity, "", 0.0}}); break;
    }
    if (!s.clockFormat.empty()) {
        b.watch("clock.time");
        b.watch("clock.date");
    }
    b.user(s.rules);
    return std::move(b.plan);
}

Plan planStart(const StartStyle& s, int build, bool icons) {
    Builder b(build);
    if (icons) for (const char* part : {"start.image", "start.glass"}) b.watch(part);
    if (!s.styled) return std::move(b.plan);
    const Corners corners{s.radius, s.radius, s.radius, s.radius};
    std::vector<Setter> surface{{Property::Background, "", s.background.value_or(Brush{.color = {0, 0, 0, 0}})}, {Property::CornerRadius, "", corners}};
    // Without a border of its own, the stock hairline would frame the new look.
    const Border border = s.border.value_or(Border{{0, 0, 0, 0}, 0});
    surface.push_back({Property::BorderBrush, "", Brush{.color = border.color}});
    surface.push_back({Property::BorderThickness, "", Thickness{border.width, border.width, border.width, border.width}});
    b.part("start.surface", std::move(surface));
    b.part("start.overlay", {{Property::Opacity, "", 0.0}});
    b.part("start.shadow", {{Property::CornerRadius, "", corners}});
    if (s.text) {
        auto soft = [&](double a) { return Brush{.color = s.text->alpha(a)}; };
        b.part("start.text", {{Property::Foreground, "", Brush{.color = *s.text}}});
        b.part("start.text.soft", {{Property::Foreground, "", soft(0.7)}});
        b.part("start.search.box", {{Property::Background, "", soft(0.08)}, {Property::BorderBrush, "", soft(0.16)}});
        b.part("start.button", {{Property::Background, "", soft(0.08)}, {Property::BorderBrush, "", soft(0.16)}});
        b.part("start.group", {{Property::Background, "", soft(0.07)}});
    }
    const std::vector<Setter> gone{{Property::Visibility, "", Choice{1}}};
    if (!s.showSearch) b.part("start.search", gone);
    if (!s.showUser) b.part("start.user", gone);
    if (!s.showPower) b.part("start.power", gone);
    if (!s.showRecent) b.part("start.recent", gone);
    b.user(s.rules);
    return std::move(b.plan);
}

}  // namespace wt
