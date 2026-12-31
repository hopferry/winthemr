// Tests for everything that does not need Windows: the style file, selectors,
// values, plan, clock and crash guard. Exit code = number of failed checks.
#include <algorithm>
#include <chrono>
#include <cmath>
#include <cstdio>
#include <functional>
#include <map>
#include <memory>
#include <string>

#include "clock.h"
#include "guard.h"
#include "json.h"
#include "plan.h"
#include "selector.h"
#include "style.h"
#include "swell.h"
#include "values.h"

using namespace wt;

static int failures = 0;
static int checks = 0;
#define CHECK(x) do { ++checks; if (!(x)) { ++failures; std::printf("%s:%d: failed: %s\n", __FILE__, __LINE__, #x); } } while (0)

static bool rejects(std::string_view text) {
    try { json::parse(text); return false; } catch (const json::Error&) { return true; }
}
static std::string styleError(std::string_view text) {
    try { parseStyle(text); return ""; } catch (const json::Error& e) { return e.what(); }
}
static std::optional<Value> value(Property p, std::string_view text) {
    std::string error;
    auto v = parseValue(p, text, error);
    CHECK(v.has_value() == error.empty());
    return v;
}

struct FakeNode : Node {
    std::string t, n, id;
    int i = 1;
    const FakeNode* up = nullptr;
    FakeNode(std::string type, std::string name = "", const FakeNode* parent = nullptr, int idx = 1, std::string autoId = "")
        : t(std::move(type)), n(std::move(name)), id(std::move(autoId)), i(idx), up(parent) {}
    std::string_view type() const override { return t; }
    std::string_view name() const override { return n; }
    std::string_view automationId() const override { return id; }
    int index() const override { return i; }
    const Node* parent() const override { return up; }
};

static bool hits(std::string_view selector, const Node& node) {
    std::string error;
    for (const auto& s : parseSelectors(selector, error))
        if (s.matches(node)) return true;
    CHECK(error.empty());
    return false;
}
static bool badSelector(std::string_view s) {
    std::string error;
    return parseSelectors(s, error).empty() && !error.empty();
}

static void testJson() {
    auto v = json::parse("\xEF\xBB\xBF {\"a\":[1,-2.5e1,true,null],\"b\":{\"c\":\"x\\u00e9\\ud83d\\ude00\\n\"}} ");
    CHECK(v.find("a")->items().size() == 4);
    CHECK(v.find("a")->items()[1].number() == -25);
    CHECK(v.find("b")->find("c")->string() == "x\xC3\xA9\xF0\x9F\x98\x80\n");
    CHECK(json::write(json::parse(json::write(v))) == json::write(v));
    for (const char* bad : {"", "{", "[1,]", "{\"a\":1,}", "01", ".5", "1.", "+1", "nul", "\"\\x\"", "\"\\ud800\"", "\"a\nb\"", "[1] 2",
                            "{\"a\":1,\"a\":2}", "\"\xC0\x80\"", "\"\xED\xA0\x80\"", "1e999", "'a'", "//x\n1"})
        CHECK(rejects(bad));
    CHECK(rejects(std::string(json::kMaxDepth + 2, '[') + std::string(json::kMaxDepth + 2, ']')));
    CHECK(rejects(std::string(json::kMaxBytes + 1, ' ')));
    std::string many = "[0";
    for (size_t i = 0; i < json::kMaxValues; ++i) many += ",0";
    CHECK(rejects(many + "]"));
}

static void testValues() {
    CHECK(*parseColor("#7C5CFF") == (Color{0x7C, 0x5C, 0xFF, 255}));
    CHECK(*parseColor("#7C5CFF80") == (Color{0x7C, 0x5C, 0xFF, 0x80}));
    CHECK(*parseColor("#fff") == (Color{255, 255, 255, 255}));
    for (const char* bad : {"7C5CFF", "#12", "#12345", "#GG0000", "red", "$accent", "#1234567"}) CHECK(!parseColor(bad));

    CHECK(std::get<Thickness>(*value(Property::Margin, "4")) == (Thickness{4, 4, 4, 4}));
    CHECK(std::get<Thickness>(*value(Property::Margin, " 1, -2 ")) == (Thickness{1, -2, 1, -2}));
    CHECK(std::get<Thickness>(*value(Property::Margin, "1 2 3 4")) == (Thickness{1, 2, 3, 4}));
    CHECK(!value(Property::Margin, "1,2,3"));
    CHECK(!value(Property::Margin, "1,2,3,4,5"));
    CHECK(!value(Property::Padding, "-1"));
    CHECK(!value(Property::Margin, "1e9"));
    CHECK(!value(Property::Margin, "nan"));
    CHECK(std::holds_alternative<Auto>(*value(Property::Width, "Auto")));
    CHECK(!value(Property::MaxWidth, "Auto"));
    CHECK(std::get<Choice>(*value(Property::Visibility, "collapsed")).index == 1);
    CHECK(!value(Property::Visibility, "1"));
    CHECK(std::get<Font>(*value(Property::FontFamily, "Segoe UI, Arial")).family == "Segoe UI, Arial");
    for (const char* bad : {"ms-appx:///x.ttf#A", "C:\\x.ttf", "//server/f", ""}) CHECK(!value(Property::FontFamily, bad));

    auto linear = std::get<Brush>(*value(Property::Background,
        "<LinearGradientBrush StartPoint=\"0,0\" EndPoint=\"1,0\"><GradientStop Color=\"#ff0000\" Offset=\"0\"/><GradientStop Color='#0000ff80' Offset='1' /></LinearGradientBrush>"));
    CHECK(linear.kind == Brush::Kind::Linear && linear.stops.size() == 2 && linear.stops[1].color.a == 0x80 && linear.angle > 89.9 && linear.angle < 90.1);
    auto acrylic = std::get<Brush>(*value(Property::Fill, "<AcrylicBrush TintColor=\"#102030\" TintOpacity=\"0.5\"/>"));
    CHECK(acrylic.kind == Brush::Kind::Glass && acrylic.color.a == 128);
    CHECK(value(Property::Fill, "<Glass Tint=\"#10203080\" Blur=\"12\"/>"));
    CHECK(value(Property::Fill, "<RadialGradientBrush Center=\"0.5,1\" RadiusX=\"1\"><RadialGradientBrush.GradientStops><GradientStop Color=\"#fff\"/></RadialGradientBrush.GradientStops></RadialGradientBrush>"));
    // Nothing outside the allowlist gets through, however it is dressed up.
    for (const char* bad : {
             "<ImageBrush ImageSource=\"http://example.com/a.png\"/>", "<WebView2 Source=\"x\"/>",
             "<SolidColorBrush Color=\"{ThemeResource X}\"/>", "<SolidColorBrush Color=\"{Binding}\"/>",
             "<SolidColorBrush xmlns:x=\"y\" Color=\"#fff\"/>", "<SolidColorBrush Color=\"#fff\" Foo=\"1\"/>",
             "<SolidColorBrush Color=\"#fff\"><Button/></SolidColorBrush>", "<SolidColorBrush Color=\"#fff\"/><Button/>",
             "<LinearGradientBrush/>", "<LinearGradientBrush><Button/></LinearGradientBrush>", "<!--x--><SolidColorBrush Color=\"#fff\"/>",
             "<SolidColorBrush Color=\"&#35;fff\"/>", "<SolidColorBrush Color=\"#fff\"", "Red", "{StaticResource A}", "<"})
        CHECK(!value(Property::Background, bad));
    CHECK(!findProperty("Text"));
    CHECK(!findProperty("Source"));
    CHECK(!findProperty("Tag"));
    for (int i = 0; i < static_cast<int>(Property::Count); ++i) CHECK(*findProperty(propertyName(static_cast<Property>(i))) == static_cast<Property>(i));
}

static void testSelectors() {
    FakeNode frame("Taskbar.TaskbarFrame", "TaskbarFrame");
    FakeNode root("Windows.UI.Xaml.Controls.Grid", "RootGrid", &frame);
    FakeNode button("Taskbar.ExperienceToggleButton", "LaunchListButton", &root, 2, "StartButton");
    FakeNode panel("Taskbar.TaskListButtonPanel", "Panel", &button);
    FakeNode border("Windows.UI.Xaml.Controls.Border", "BackgroundElement", &panel, 3);

    CHECK(hits("Border", border));
    CHECK(hits("Windows.UI.Xaml.Controls.Border#BackgroundElement", border));
    CHECK(!hits("order", border));
    CHECK(!hits("Controls.Border", border));
    CHECK(hits("Taskbar.TaskListButtonPanel > Border", border));
    CHECK(!hits("Taskbar.TaskbarFrame > Border", border));
    CHECK(hits("Taskbar.TaskbarFrame Border", border));
    CHECK(hits("TaskbarFrame > Grid ExperienceToggleButton > * > Border[3]", border));
    CHECK(!hits("Border[2]", border));
    CHECK(hits("*[AutomationProperties.AutomationId=StartButton] Border", border));
    CHECK(!hits("*[AutomationProperties.AutomationId=Search] Border", border));
    CHECK(hits(":root > Grid", root));
    CHECK(!hits(":root > Border", border));
    CHECK(hits("Rectangle, Border#Nope, Border", border));
    CHECK(hits("#BackgroundElement", border));

    std::string error, group;
    auto s = parseSelectors("Taskbar.TaskListButtonPanel@CommonStates > Border", error);
    CHECK(s.size() == 1 && s[0].stateOwner(border, group) == &panel && group == "CommonStates");
    for (const char* bad : {"", ">", "A >", "A,,B", "A#", "A[0]", "A[x]", "A[1", "A@", "A{B}", "A@X > B@Y", "A[Text=hello]", "A;B"}) CHECK(badSelector(bad));
    CHECK(badSelector(std::string(kMaxSelectorBytes + 1, 'a')));
    std::string deep = "A";
    for (size_t i = 0; i < kMaxCompounds; ++i) deep += " > A";
    CHECK(badSelector(deep));
}

// The plain way to match: try everything. Right, but far too slow for a selector
// that was made to be slow.
static bool tryAll(const std::vector<Compound>& cs, size_t last, const Node* node) {
    if (!node || !cs[last].matches(*node)) return false;
    if (last == 0) return true;
    if (cs[last].child) return tryAll(cs, last - 1, node->parent());
    for (const Node* up = node->parent(); up; up = up->parent())
        if (tryAll(cs, last - 1, up)) return true;
    return false;
}

static void testSelectorsFromStrangers() {
    // A long chain of elements, and selectors that nearly match in a huge number of ways.
    std::vector<std::unique_ptr<FakeNode>> chain;
    for (int i = 0; i < 80; ++i) chain.push_back(std::make_unique<FakeNode>("Grid", "", i ? chain.back().get() : nullptr));
    std::string slow = "Border", child = "Border";
    for (int i = 0; i < 22; ++i) { slow += " Grid"; child += i % 2 ? " > Grid" : " Grid"; }
    auto begin = std::chrono::steady_clock::now();
    CHECK(!hits(slow, *chain.back()) && !hits(child, *chain.back()));
    CHECK(std::chrono::steady_clock::now() - begin < std::chrono::seconds(1));

    // The quick way finds exactly what the plain way finds.
    unsigned seed = 7;
    auto roll = [&](unsigned n) { seed = seed * 1103515245 + 12345; return (seed >> 16) % n; };
    int matched = 0;
    for (int round = 0; round < 20000; ++round) {
        std::vector<std::unique_ptr<FakeNode>> tree;
        for (unsigned i = 0, n = 1 + roll(8); i < n; ++i) tree.push_back(std::make_unique<FakeNode>(std::string(1, char('A' + roll(3))), "", i ? tree.back().get() : nullptr));
        std::string text(1, char('A' + roll(3)));
        for (unsigned i = 0, n = roll(5); i < n; ++i) { text += roll(2) ? " > " : " "; text += roll(4) ? char('A' + roll(3)) : '*'; }
        std::string error;
        auto selectors = parseSelectors(text, error);
        CHECK(selectors.size() == 1);
        bool plain = tryAll(selectors[0].compounds, selectors[0].compounds.size() - 1, tree.back().get());
        matched += plain;
        if (selectors[0].matches(*tree.back()) != plain) CHECK(!"the two ways differ");
    }
    CHECK(matched > 1000 && matched < 19000);
}

static void testStyle() {
    auto s = parseStyle(R"({"palette":{"accent":"#ff0000"},"taskbar":{"styled":true,"mode":"islands","background":{"type":"linear","stops":["$accent","#00ff0080","#0000ff"],"angle":90},
        "border":{"color":"#ffffff40","width":1},"radius":14,"margin":9999,"indicator":"dot","unknownField":[1],"clockFormat":"HH:mm"},
        "start":{"mode":"styled","showRecent":false,"background":{"type":"none"},"rules":[{"selector":"Grid","set":{"Opacity":"0.5"}}]}})");
    CHECK(s.taskbar.styled && s.taskbar.mode == BarMode::Islands && s.taskbar.background->stops.size() == 3);
    CHECK(s.taskbar.background->stops[0].color == (Color{255, 0, 0, 255}) && s.taskbar.background->stops[1].offset == 0.5);
    CHECK(s.taskbar.margin == 400 && s.warnings.size() == 1);
    CHECK(s.start.styled && !s.start.showRecent && s.start.background->color.a == 0 && s.start.rules.size() == 1);
    CHECK(!parseStyle("{}").taskbar.styled && !parseStyle("{}").start.styled);
    CHECK(parseStyle(R"({"taskbar":{"border":null,"text":null}})").taskbar.background->kind == Brush::Kind::Glass);
    CHECK(styleError(R"([])") != "");
    CHECK(styleError(R"({"taskbar":{"styled":"yes"}})") == "taskbar.styled must be true or false");
    CHECK(styleError(R"({"taskbar":{"text":"$nope"}})") != "");
    CHECK(styleError(R"({"taskbar":{"background":{"type":"image"}}})") != "");
    CHECK(styleError(R"({"taskbar":{"background":{"type":"linear","stops":[]}}})") != "");
    CHECK(styleError(R"({"taskbar":{"rules":[{"selector":"A","set":{"Width":4}}]}})") != "");
}

static void testPlan() {
    auto s = parseStyle(R"({"taskbar":{"styled":true,"mode":"floating","radius":12,"margin":6,"height":60,"text":"#ffffff","rules":[
        {"selector":"Grid#A","set":{"Opacity":"0.5","Source":"x","Width":"wide","Background@PointerOver":"#fff"}},{"selector":"??","set":{}}]},"start":{"mode":"styled","showRecent":false}})");
    for (int build : {26100, 26200, 28000}) {
        auto bar = planTaskbar(s.taskbar, build);
        CHECK(bar.rules.size() > 5);
        CHECK(bar.rules.back().setters.size() == 2 && bar.rules.back().setters.back().state == "PointerOver");
        CHECK(bar.warnings.size() >= 4);  // height, Source, Width, selector
        CHECK(planStart(s.start, build).rules.size() > 3);
    }
    CHECK(planTaskbar({}, 26100).rules.empty());

    auto bar = [](const std::string& fields) { return parseStyle(R"({"taskbar":{"styled":true,)" + fields + "}}").taskbar; };
    auto has = [](const Plan& plan, const char* label) { return std::any_of(plan.rules.begin(), plan.rules.end(), [&](const Rule& r) { return r.label == label; }); };
    auto floating = layoutBar(bar(R"("mode":"floating","margin":12,"height":56)"));
    CHECK(floating.height == 40 && floating.top == 4 && floating.bottom == 4 && floating.side == 12);
    auto low = layoutBar(bar(R"("mode":"full","margin":12,"height":40)"));
    CHECK(low.height == 40 && low.top == 8 && low.bottom == 0 && low.side == 0);  // full bars reach the screen edge
    auto hidden = planTaskbar(bar(R"("mode":"hidden")"), 26100);
    CHECK(hidden.rules.size() == 2 && !has(hidden, "bar.surface"));
    CHECK(has(planTaskbar(bar(R"("mode":"islands")"), 26100), "widgets.surface") && !has(planTaskbar(bar(R"("mode":"floating")"), 26100), "widgets.surface"));
    CHECK(has(planTaskbar(bar(R"("clockFormat":"HH:mm")"), 26100), "clock.time"));
    CHECK(planStart({}, 26100).rules.empty());

    // White tiles on a light bar, and something solid behind a magnifier that would not show.
    auto first = [](const Plan& plan, const char* label) { return std::find_if(plan.rules.begin(), plan.rules.end(), [&](const Rule& r) { return r.label == label; })->setters.at(0); };
    auto light = planTaskbar(bar(R"("text":"#2B2622")"), 26100), dark = planTaskbar(bar(R"("text":"#F2EFE6")"), 26100);
    CHECK(std::get<Brush>(first(light, "task.tile").value).color.r == 255 && std::get<Brush>(first(dark, "task.tile").value).color.r == 0xF2);
    CHECK(first(light, "search.surface").when == Setter::When::Dark && first(dark, "search.surface").when == Setter::When::Light);
}

static void testIcons() {
    auto icons = parseStyle(R"({"icons":{"explorer.exe":"C:\\d\\files.png","Spotify.exe":"C:\\d\\music.png","microsoft.windows.explorer":"C:\\d\\files.png",
        "Microsoft.Office.WINWORD.EXE":"C:\\d\\doc.png","SpotifyAB.SpotifyMusic":"C:\\d\\music.png","chrome":"C:\\d\\web.png","A.B_c!d":"C:\\d\\exact.png","a.b":"C:\\d\\web.png"}})").icons;
    CHECK(icons.pictures.size() == 5 && icons.apps.size() == 8);
    CHECK(icons.find("Microsoft.Windows.Explorer") == 0);
    CHECK(icons.find(R"({F38BF404-1D43-42F2-9305-67DE0B28FC23}\explorer.exe)") == 0);
    CHECK(icons.find(R"(C:\Apps\SPOTIFY.EXE)") == 1 && icons.find("SpotifyAB.SpotifyMusic_zpdnekdrzrea0!Spotify") == 1);
    CHECK(icons.find("Microsoft.Office.WINWORD.EXE.15") == 2);
    CHECK(icons.find("Chrome") == 3 && icons.find("Chrome.Profile 1") == 3);
    CHECK(icons.find("Chrome._crx_agimnkijcaahngcdmfeangaknmldooml") == -1);  // a web app
    CHECK(icons.find("A.B_c!d") == 4 && icons.find("A.B_c!other") == 3);      // the exact name wins
    CHECK(icons.find("") == -1 && icons.find("!") == -1 && icons.find("unknown.exe") == -1 && icons.find(R"(C:\explorer.exe\other.exe)") == -1);
    CHECK(parseStyle("{}").icons.empty());
    CHECK(styleError(R"({"icons":{"a":1}})") != "" && styleError(R"({"icons":["a"]})") != "");
    CHECK(planTaskbar({}, 26100, true).rules.size() == 3 && planStart({}, 26100, true).rules.size() == 2);  // icons without any other styling
    CHECK(planTaskbar({}, 26100, true).warnings.empty() && planStart({}, 26100, true).warnings.empty());

    auto own = parseStyle(R"({"iconsInStart":true,"iconsOnTaskbar":false,"icons":{"wt:start":"s.png","pin:paint":"p.png","pin:paint 3d":"3.png","name:Rechner":"c.png"}})");
    CHECK(own.usesStart() && !own.usesTaskbar() && own.startIcons());
    CHECK(own.icons.exact("wt:start") == 0 && own.icons.exact("name:rechner") == 3 && own.icons.exact("wt:search") == -1);
    CHECK(own.icons.pinned("Paint pinned") == 1 && own.icons.pinned("Paint 3D pinned") == 2 && own.icons.pinned("Paint") == 1);
    CHECK(own.icons.pinned("Paint - 1 running window") == 1);
    CHECK(own.icons.pinned("Painter") == -1 && own.icons.pinned("Paint tips - Browser - 1 running window") == -1 && own.icons.pinned("") == -1);
    CHECK(parseStyle(R"({"icons":{"a":"a.png"}})").usesTaskbar() && !parseStyle(R"({"icons":{"a":"a.png"}})").usesStart());
    CHECK(!parseStyle(R"({"iconsInStart":true})").usesStart() && styleError(R"({"iconsInStart":1})") != "");

    std::vector<uint8_t> flat(96 * 96 * 4, 200);
    for (int size : {24, 30, 36, 42, 48, 96}) {
        auto out = scalePicture(flat.data(), 96, size);
        CHECK(out.size() == static_cast<size_t>(size) * size * 4 && std::all_of(out.begin(), out.end(), [](uint8_t v) { return v == 200; }));
    }
    std::vector<uint8_t> half(4 * 4 * 4);
    for (int y = 0; y < 4; ++y)
        for (int x = 2; x < 4; ++x)
            for (int c = 0; c < 4; ++c) half[(y * 4 + x) * 4 + c] = 255;
    auto two = scalePicture(half.data(), 4, 2);
    CHECK(two[0] == 0 && two[4] == 255);  // a straight edge stays sharp
    CHECK(scalePicture(half.data(), 4, 3)[4] == 128);
}

static void testClock() {
    ClockTime t{2026, 3, 7, 6, 15, 4, 9};
    auto names = [](char kind, int n) -> std::string {
        switch (kind) {
            case 'd': return "Sat";
            case 'D': return "Saturday";
            case 'm': return "Mar";
            case 'M': return "March";
            default: return n ? "PM" : "AM";
        }
    };
    CHECK(formatClock("HH:mm", t, names) == "15:04");
    CHECK(formatClock("h:mm tt", t, names) == "3:04 PM");
    CHECK(formatClock("ddd d MMM yyyy", t, names) == "Sat 7 Mar 2026");
    CHECK(formatClock("dddd dd MMMM MM yy", t, names) == "Saturday 07 March 03 26");
    CHECK(formatClock("H 'h' mm \\m ss", t, names) == "15 h 04 m 09");
    CHECK(formatClock("HH 'open", t, names) == "15 open");
    CHECK(clockShowsSeconds("HH:mm:ss"));
    CHECK(!clockShowsSeconds("HH:mm 'secs'"));
    ClockTime midnight;
    CHECK(formatClock("h t", midnight, names) == "12 A");
}

static void testHover() {
    // Style and plan.
    auto plain = parseStyle(R"({"taskbar":{"magnify":1.4}})"), wheel = parseStyle(R"({"taskbar":{"wheel":"volume"}})");
    CHECK(plain.usesTaskbar() && !plain.usesStart() && plain.taskbar.magnify == 1.4 && !plain.taskbar.volumeWheel);
    CHECK(wheel.usesTaskbar() && wheel.taskbar.volumeWheel && wheel.taskbar.magnify == 1);
    CHECK(!parseStyle(R"({"taskbar":{"magnify":1.0,"wheel":"none"}})").usesTaskbar());
    CHECK(parseStyle(R"({"taskbar":{"magnify":9}})").taskbar.magnify == 1.6 && parseStyle(R"({"taskbar":{"magnify":0}})").taskbar.magnify == 1);
    CHECK(!parseStyle(R"({"taskbar":{"wheel":"brightness"}})").taskbar.volumeWheel);
    CHECK(!parseStyle(R"({"taskbar":{"styled":true,"mode":"hidden","magnify":1.5}})").taskbar.answers());
    CHECK(planTaskbar(plain.taskbar, 26100).rules.size() == 4 && planTaskbar(wheel.taskbar, 26100).rules.size() == 1);
    for (const auto& rule : planTaskbar(plain.taskbar, 26100).rules) CHECK(rule.setters.empty());  // only finds things

    // A bar of another shape keeps colours and nothing else.
    auto styled = parseStyle(R"({"taskbar":{"styled":true,"mode":"islands","height":40,"margin":10,"radius":12,"iconSize":30,"itemSpacing":8,"indicator":"glow","indicatorColor":"#ff0000","text":"#ffffff",
        "border":{"color":"#ffffff","width":2},"magnify":1.5,"wheel":"volume","rules":[{"selector":"Grid#A","set":{"Width":"5"}}]}})").taskbar;
    auto odd = withoutLayout(styled);
    CHECK(odd.answers() && odd.volumeWheel && odd.text && odd.indicatorColor && odd.background);
    size_t colours = 0;
    for (const auto& rule : planTaskbar(odd, 26100, true).rules)
        for (const auto& setter : rule.setters) {
            const bool zero = setter.property == Property::CornerRadius;
            CHECK(zero || setter.property == Property::Opacity || setter.property == Property::Fill || setter.property == Property::Background || setter.property == Property::BorderBrush || setter.property == Property::Foreground);
            colours += setter.property == Property::Background;
        }
    CHECK(colours > 1);
    styled.mode = BarMode::Hidden;
    CHECK(withoutLayout(styled).mode == BarMode::Hidden);

    // Never past the bar, a neighbour or the text beside it.
    for (double magnify : {1.0, 1.2, 1.4, 1.6}) for (double size : {14.0, 20.0, 24.0, 32.0, 36.0}) for (double pitch : {30.0, 40.0, 44.0, 60.0, 200.0}) for (double top : {0.0, 4.0, 8.0}) {
        const PictureSpot spot{100, 24 + top / 2 + size / 2, size, size, pitch / 2, top, 48};
        const double most = mostScale(spot, magnify), foot = spot.bottom + slipOf(spot, most), head = foot - size * most;
        CHECK(most >= 1 && most <= magnify);
        if (most == 1) { CHECK(slipOf(spot, most) == 0); continue; }
        CHECK(size * most <= pitch - 2 + 1e-9 && size * (most - 1) / 2 <= 8 + 1e-9);
        CHECK(head >= top + 3 - 1e-9 && foot <= 48 - 3 + 1e-9);
    }
    CHECK(mostScale({}, 1.6) == 1 && mostScale({0, 0, NAN, 24, 22, 0, 48}, 1.6) == 1 && mostScale({0, 36, 24, 24, NAN, 0, 48}, 1.6) == 1);

    CHECK(wantedScale(0, 1.5) == 1.5 && wantedScale(500, 1.5) == 1 && wantedScale(-500, 1.5) == 1 && wantedScale(0, 1) == 1);
    CHECK(wantedScale(20, 1.5) > wantedScale(44, 1.5) && wantedScale(44, 1.5) == wantedScale(-44, 1.5));

    // Arrives, in well under a second, from any frame rate, and then stays.
    for (double frame : {1.0 / 240, 1.0 / 60, 1.0 / 15, 5.0}) for (auto [from, to] : {std::pair{1.0, 1.6}, {1.6, 1.0}}) {
        double now = from, spent = 0;
        int steps = 0;
        while (now != to && steps < 1000) { const double next = approach(now, to, frame); CHECK(std::abs(to - next) < std::abs(to - now)); now = next; spent += std::min(frame, 0.1); ++steps; }
        CHECK(now == to && spent < 0.9 && approach(to, to, frame) == to);
    }
    CHECK(approach(1, 1.5, -1) == 1 && approach(1, 1.5, 0) == 1);

    WheelNotches turn;
    CHECK(turn.add(120) == 1 && turn.add(-120) == -1 && turn.add(360) == 3 && turn.add(0) == 0);
    int sum = 0;
    for (int i = 0; i < 40; ++i) sum += turn.add(15);
    CHECK(sum == 5);
    CHECK(turn.add(110) == 0 && turn.add(-20) == 0 && turn.add(-100) == -1);  // turning around starts anew
    CHECK(turn.add(2'000'000'000) == 10 && turn.add(-2'000'000'000) == -10);
    turn.add(100); turn.forget();
    CHECK(turn.add(100) == 0);
}

static void testGuard() {
    AttachRecord r{42, 133'000'000'000'000'123, 1000, 100, 0};
    auto copy = AttachRecord::decode(r.encode());
    CHECK(copy && copy->pid == 42 && copy->processStart == r.processStart && copy->attachedAt == 1000 && copy->bootAt == 100);
    CHECK(!AttachRecord::decode("nonsense") && !AttachRecord::decode("{}"));
    CHECK(judge({}).crashes == 0);
    CHECK(judge({r, false, 1010, 1012, 100}).crashes == 1);
    CHECK(!judge({r, false, 1010, 1012, 100}).disable);
    r.crashes = 1;
    CHECK(judge({r, false, 1010, 1012, 100}).disable);
    CHECK(judge({r, false, 1200, 1201, 100}).crashes == 0);       // lived long enough
    CHECK(judge({r, false, 1010, 5000, 4900}).crashes == 0);      // Windows was restarted
    CHECK(judge({r, true, 0, 1050, 100}).crashes == 1);           // still in the danger period
    CHECK(judge({r, true, 0, 1200, 100}).crashes == 0);
    CHECK(!judge({r, true, 0, 1050, 100}).disable);
}

int main() {
    testJson();
    testValues();
    testSelectors();
    testSelectorsFromStrangers();
    testStyle();
    testPlan();
    testIcons();
    testClock();
    testHover();
    testGuard();
    std::printf("%d checks, %d failed\n", checks, failures);
    return failures > 100 ? 100 : failures;
}
