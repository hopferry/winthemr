#include "style.h"

#include <algorithm>
#include <cmath>

namespace wt {
namespace {

using json::Error;
using Type = json::Value::Type;

class Reader {
public:
    Reader(const json::Value& object, const json::Value* palette, std::string where, std::vector<std::string>& warnings)
        : object_(object), palette_(palette), where_(std::move(where)), warnings_(warnings) {}

    [[noreturn]] void fail(std::string_view key, const char* what) const {
        throw Error(where_ + "." + std::string(key) + " " + what);
    }
    const json::Value* get(std::string_view key, Type type, const char* what) const {
        const auto* v = object_.find(key);
        if (!v || v->is(Type::Null)) return nullptr;
        if (!v->is(type)) fail(key, what);
        return v;
    }
    bool flag(std::string_view key, bool fallback) const {
        const auto* v = get(key, Type::Bool, "must be true or false");
        return v ? v->boolean() : fallback;
    }
    double num(std::string_view key, double fallback, double min, double max) const {
        const auto* v = get(key, Type::Number, "must be a number");
        if (!v) return fallback;
        double n = std::clamp(v->number(), min, max);
        if (n != v->number()) warnings_.push_back(where_ + "." + std::string(key) + " was limited to " + json::write(n));
        return n;
    }
    std::string text(std::string_view key, std::string fallback) const {
        const auto* v = get(key, Type::String, "must be text");
        return v ? v->string() : fallback;
    }
    // Colours arrive resolved; `$name` still works through the palette sent along.
    std::optional<Color> color(std::string_view key) const {
        const auto* v = get(key, Type::String, "must be a colour");
        if (!v || v->string().empty()) return {};
        return resolve(key, v->string());
    }
    Color resolve(std::string_view key, const std::string& text) const {
        const std::string* t = &text;
        if (text.starts_with('$')) {
            const auto* entry = palette_ ? palette_->find(std::string_view(text).substr(1)) : nullptr;
            if (!entry || !entry->is(Type::String)) fail(key, "uses a colour the palette does not have");
            t = &entry->string();
        }
        auto c = parseColor(*t);
        if (!c) fail(key, "must be a colour like #RRGGBB or #RRGGBBAA");
        return *c;
    }
    Reader child(const json::Value& object, std::string_view key) const {
        return Reader(object, palette_, where_ + "." + std::string(key), warnings_);
    }

    std::optional<Border> border() const {
        const auto* v = get("border", Type::Object, "must be an object");
        if (!v) return {};
        auto r = child(*v, "border");
        auto color = r.color("color");
        double width = r.num("width", 0, 0, 16);
        if (!color || width == 0) return {};
        return Border{*color, width};
    }

    std::optional<Brush> fill(std::string_view key, Brush fallback) const {
        const auto* v = get(key, Type::Object, "must be an object");
        if (!v) return fallback;
        auto r = child(*v, key);
        std::string type = r.text("type", "");
        Brush b;
        if (type == "none") return Brush{.color = {0, 0, 0, 0}};
        if (type == "solid") {
            b.color = r.color("color").value_or(Color{0, 0, 0, 0});
        } else if (type == "glass") {
            b.kind = Brush::Kind::Glass;
            b.blur = r.num("blur", 20, 0, 100);
            b.color = r.color("tint").value_or(Color{0, 0, 0, 0});
        } else if (type == "linear" || type == "radial") {
            b.kind = type == "linear" ? Brush::Kind::Linear : Brush::Kind::Radial;
            b.angle = r.num("angle", 0, -3600, 3600);
            const auto* stops = r.get("stops", Type::Array, "must be a list");
            if (!stops || stops->items().empty() || stops->items().size() > 16) r.fail("stops", "must have 1 to 16 colours");
            size_t n = stops->items().size();
            for (size_t i = 0; i < n; ++i) {
                const auto& stop = stops->items()[i];
                if (!stop.is(Type::String)) r.fail("stops", "must be colours");
                b.stops.push_back({r.resolve("stops", stop.string()), n == 1 ? 0.0 : static_cast<double>(i) / static_cast<double>(n - 1)});
            }
        } else {
            r.fail("type", "must be none, solid, linear, radial or glass");
        }
        return b;
    }

    std::vector<RawRule> rules() const {
        const auto* list = get("rules", Type::Array, "must be a list");
        std::vector<RawRule> out;
        if (!list) return out;
        if (list->items().size() > kMaxRules) fail("rules", "has too many entries");
        for (const auto& item : list->items()) {
            if (!item.is(Type::Object)) fail("rules", "must hold objects");
            auto r = child(item, "rules");
            RawRule rule{r.text("selector", ""), {}};
            if (const auto* set = r.get("set", Type::Object, "must be an object")) {
                if (set->members().size() > kMaxSettersPerRule) r.fail("set", "has too many entries");
                for (const auto& [key, value] : set->members()) {
                    if (!value.is(Type::String)) r.fail("set", "values must be text");
                    rule.set.emplace_back(key, value.string());
                }
            }
            out.push_back(std::move(rule));
        }
        return out;
    }

    template <class T>
    T option(std::string_view key, T fallback, std::initializer_list<std::pair<std::string_view, T>> options) const {
        std::string s = text(key, "");
        if (s.empty()) return fallback;
        for (const auto& [name, value] : options)
            if (s == name) return value;
        warnings_.push_back(where_ + "." + std::string(key) + ": \"" + s.substr(0, 40) + "\" is not known, using the default");
        return fallback;
    }

private:
    const json::Value& object_;
    const json::Value* palette_;
    std::string where_;
    std::vector<std::string>& warnings_;
};

Brush defaultGlass(double blur) {
    return Brush{.kind = Brush::Kind::Glass, .color = {0x1B, 0x1D, 0x2E, 0xCC}, .stops = {}, .blur = blur};
}

}  // namespace

Style parseStyle(std::string_view text) {
    json::Value root = json::parse(text);
    if (!root.is(Type::Object)) throw Error("The style must be a JSON object");
    Style style;
    const auto* palette = root.find("palette");
    if (palette && !palette->is(Type::Object)) throw Error("palette must be an object");

    auto section = [&](const char* key) -> const json::Value* {
        const auto* v = root.find(key);
        if (!v || v->is(Type::Null)) return nullptr;
        if (!v->is(Type::Object)) throw Error(std::string(key) + " must be an object");
        return v;
    };

    if (const auto* accent = palette ? palette->find("accent") : nullptr; accent && accent->is(Type::String))
        style.taskbar.accent = parseColor(accent->string()).value_or(style.taskbar.accent);

    if (const auto* v = section("taskbar")) {
        Reader r(*v, palette, "taskbar", style.warnings);
        auto& t = style.taskbar;
        t.styled = r.flag("styled", false);
        t.mode = r.option("mode", BarMode::Full, {{"full", BarMode::Full}, {"floating", BarMode::Floating}, {"islands", BarMode::Islands}, {"hidden", BarMode::Hidden}});
        t.background = r.fill("background", defaultGlass(20));
        t.border = r.border();
        t.radius = r.num("radius", 0, 0, 100);
        t.margin = r.num("margin", 0, 0, 400);
        t.height = r.num("height", 0, 0, 200);
        t.iconSize = r.num("iconSize", 0, 0, 96);
        t.itemSpacing = r.num("itemSpacing", 0, 0, 64);
        t.text = r.color("text");
        t.indicator = r.option("indicator", Indicator::Line, {{"line", Indicator::Line}, {"dot", Indicator::Dot}, {"glow", Indicator::Glow}, {"none", Indicator::None}});
        t.indicatorColor = r.color("indicatorColor");
        t.clockFormat = r.text("clockFormat", "");
        t.magnify = r.num("magnify", 1, 1, 1.6);
        t.volumeWheel = r.option("wheel", false, {{"none", false}, {"volume", true}});
        if (t.clockFormat.size() > 80) r.fail("clockFormat", "is too long");
        t.rules = r.rules();
    }
    if (const auto* v = section("start")) {
        Reader r(*v, palette, "start", style.warnings);
        auto& s = style.start;
        s.styled = r.text("mode", "windows") == "styled";
        s.background = r.fill("background", defaultGlass(30));
        s.border = r.border();
        s.radius = r.num("radius", 20, 0, 100);
        s.text = r.color("text");
        s.showSearch = r.flag("showSearch", true);
        s.showUser = r.flag("showUser", true);
        s.showPower = r.flag("showPower", true);
        s.showRecent = r.flag("showRecent", true);
        s.rules = r.rules();
    }
    Reader top(root, palette, "style", style.warnings);
    style.iconsOnTaskbar = top.flag("iconsOnTaskbar", true);
    style.iconsInStart = top.flag("iconsInStart", false);
    if (const auto* v = section("icons")) {
        if (v->members().size() > kMaxIconNames) throw Error("icons has too many entries");
        for (const auto& [app, file] : v->members()) {
            if (!file.is(Type::String)) throw Error("icons must hold file names");
            style.icons.add(app, file.string());
        }
    }
    return style;
}

}  // namespace wt
