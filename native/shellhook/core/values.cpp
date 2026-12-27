#include "values.h"

#include <algorithm>
#include <array>
#include <charconv>
#include <cmath>
#include <map>

namespace wt {
namespace {

enum class Kind { Brush, Thickness, Corners, Length, Number, Visibility, Horizontal, Vertical, Font };

struct PropertyInfo {
    std::string_view name;
    Kind kind;
    double min, max;
};

constexpr std::array<PropertyInfo, static_cast<size_t>(Property::Count)> kProperties{{
    {"Background", Kind::Brush, 0, 0},
    {"BorderBrush", Kind::Brush, 0, 0},
    {"Foreground", Kind::Brush, 0, 0},
    {"Fill", Kind::Brush, 0, 0},
    {"Stroke", Kind::Brush, 0, 0},
    {"BorderThickness", Kind::Thickness, 0, 64},
    {"CornerRadius", Kind::Corners, 0, 512},
    {"Margin", Kind::Thickness, -4096, 4096},
    {"Padding", Kind::Thickness, 0, 4096},
    {"Width", Kind::Length, 0, 8192},
    {"Height", Kind::Length, 0, 8192},
    {"MinWidth", Kind::Number, 0, 8192},
    {"MinHeight", Kind::Number, 0, 8192},
    {"MaxWidth", Kind::Number, 0, 8192},
    {"MaxHeight", Kind::Number, 0, 8192},
    {"Opacity", Kind::Number, 0, 1},
    {"FontSize", Kind::Number, 6, 96},
    {"FontWeight", Kind::Number, 1, 999},
    {"StrokeThickness", Kind::Number, 0, 64},
    {"RadiusX", Kind::Number, 0, 512},
    {"RadiusY", Kind::Number, 0, 512},
    {"Spacing", Kind::Number, 0, 512},
    {"Visibility", Kind::Visibility, 0, 0},
    {"HorizontalAlignment", Kind::Horizontal, 0, 0},
    {"VerticalAlignment", Kind::Vertical, 0, 0},
    {"FontFamily", Kind::Font, 0, 0},
}};

int hexDigit(char c) {
    if (c >= '0' && c <= '9') return c - '0';
    if (c >= 'a' && c <= 'f') return c - 'a' + 10;
    if (c >= 'A' && c <= 'F') return c - 'A' + 10;
    return -1;
}

bool same(std::string_view a, std::string_view b) {
    return std::equal(a.begin(), a.end(), b.begin(), b.end(), [](char x, char y) {
        auto low = [](char c) { return c >= 'A' && c <= 'Z' ? static_cast<char>(c + 32) : c; };
        return low(x) == low(y);
    });
}

std::optional<double> number(std::string_view text, double min, double max) {
    text = trim(text);
    if (text.starts_with('+') || text.empty()) return {};
    double v = 0;
    auto [end, ec] = std::from_chars(text.data(), text.data() + text.size(), v);
    if (ec != std::errc() || end != text.data() + text.size() || !std::isfinite(v) || v < min || v > max) return {};
    return v;
}

// One to four numbers, separated by commas or spaces.
std::optional<std::vector<double>> numbers(std::string_view text, double min, double max) {
    std::vector<double> out;
    text = trim(text);
    while (true) {
        size_t cut = text.find_first_of(", ");
        auto n = number(text.substr(0, cut), min, max);
        if (!n || out.size() == 4) return {};
        out.push_back(*n);
        if (cut == text.npos) return out;
        bool comma = text[cut] == ',';
        text = trim(text.substr(cut));
        if (!comma && text.starts_with(',')) comma = true;
        if (comma) text = trim(text.substr(1));
    }
}

// ------------------------------------------------------------------ brushes
//
// Brushes can be a colour or one of a few XAML elements. This reads just enough
// XML for those: elements, attributes with literal values, no text, comments,
// entities, namespaces or markup extensions.

struct Element {
    std::string name;
    std::map<std::string, std::string, std::less<>> attributes;
    std::vector<Element> children;
};

class XmlReader {
public:
    explicit XmlReader(std::string_view text) : text_(text) {}

    std::optional<Element> document() {
        auto root = element(0);
        space();
        if (!root || pos_ != text_.size()) return {};
        return root;
    }

private:
    char peek() const { return pos_ < text_.size() ? text_[pos_] : '\0'; }
    bool eat(std::string_view s) {
        if (text_.substr(pos_, s.size()) != s) return false;
        pos_ += s.size();
        return true;
    }
    void space() {
        while (peek() == ' ' || peek() == '\t' || peek() == '\n' || peek() == '\r') ++pos_;
    }
    std::string name() {
        size_t start = pos_;
        while ((peek() >= 'a' && peek() <= 'z') || (peek() >= 'A' && peek() <= 'Z') || (peek() == '.' && pos_ > start)) ++pos_;
        return std::string(text_.substr(start, pos_ - start));
    }

    std::optional<Element> element(int depth) {
        space();
        if (depth > 3 || !eat("<")) return {};
        Element e{name(), {}, {}};
        if (e.name.empty()) return {};
        while (true) {
            space();
            if (eat("/>")) return e;
            if (eat(">")) break;
            std::string key = name();
            space();
            if (key.empty() || !eat("=")) return {};
            space();
            char quote = peek();
            if (quote != '"' && quote != '\'') return {};
            size_t end = text_.find(quote, ++pos_);
            if (end == text_.npos) return {};
            std::string value(text_.substr(pos_, end - pos_));
            pos_ = end + 1;
            if (value.find_first_of("{}<>&") != value.npos || !e.attributes.emplace(std::move(key), std::move(value)).second) return {};
        }
        while (true) {
            space();
            if (eat("</")) {
                if (name() != e.name) return {};
                space();
                if (!eat(">")) return {};
                return e;
            }
            auto child = element(depth + 1);
            if (!child || e.children.size() == 32) return {};
            e.children.push_back(std::move(*child));
        }
    }

    std::string_view text_;
    size_t pos_ = 0;
};

// Reads the attributes of one element and notices ones nobody asked for.
class Attributes {
public:
    explicit Attributes(const Element& e) : e_(e) {}

    double num(std::string_view key, double fallback, double min, double max) {
        auto text = take(key);
        if (!text) return fallback;
        auto v = number(*text, min, max);
        ok_ &= v.has_value();
        return v.value_or(fallback);
    }
    std::optional<Color> color(std::string_view key) {
        auto text = take(key);
        if (!text) return {};
        auto v = parseColor(trim(*text));
        ok_ &= v.has_value();
        return v;
    }
    void point(std::string_view key, double& x, double& y) {
        auto text = take(key);
        if (!text) return;
        auto v = numbers(*text, -10, 10);
        if (!v || v->size() != 2) { ok_ = false; return; }
        x = (*v)[0];
        y = (*v)[1];
    }
    bool done() const { return ok_ && used_ == e_.attributes.size(); }

private:
    const std::string* take(std::string_view key) {
        auto it = e_.attributes.find(key);
        if (it == e_.attributes.end()) return nullptr;
        ++used_;
        return &it->second;
    }
    const Element& e_;
    size_t used_ = 0;
    bool ok_ = true;
};

std::optional<std::vector<GradientStop>> readStops(const Element& brush) {
    // Stops may sit directly in the brush or in <Brush.GradientStops>.
    const std::vector<Element>* list = &brush.children;
    if (list->size() == 1 && list->front().name == brush.name + ".GradientStops" && list->front().attributes.empty())
        list = &list->front().children;
    std::vector<GradientStop> stops;
    for (const auto& child : *list) {
        Attributes a(child);
        auto color = a.color("Color");
        double offset = a.num("Offset", 0, 0, 1);
        if (child.name != "GradientStop" || !child.children.empty() || !color || !a.done()) return {};
        stops.push_back({*color, offset});
    }
    if (stops.empty() || stops.size() > 16) return {};
    return stops;
}

std::optional<Brush> readBrushElement(std::string_view text) {
    auto e = XmlReader(text).document();
    if (!e) return {};
    Attributes a(*e);
    Brush b;
    double opacity = a.num("Opacity", 1, 0, 1);
    auto fade = [&](Color c) { return c.alpha(opacity); };

    if (e->name == "SolidColorBrush") {
        b.color = fade(a.color("Color").value_or(Color{0, 0, 0, 0}));
        if (!e->children.empty()) return {};
    } else if (e->name == "AcrylicBrush" || e->name == "Glass") {
        b.kind = Brush::Kind::Glass;
        Color tint = a.color("TintColor").value_or(a.color("Tint").value_or(Color{0, 0, 0, 0}));
        // XAML's acrylic keeps strength apart from the colour.
        if (e->name == "AcrylicBrush") tint = tint.alpha(a.num("TintOpacity", 1, 0, 1));
        b.color = fade(tint);
        b.blur = a.num("Blur", 30, 0, 100);
        if (!e->children.empty()) return {};
    } else if (e->name == "LinearGradientBrush") {
        b.kind = Brush::Kind::Linear;
        double x0 = 0, y0 = 0, x1 = 1, y1 = 1;
        a.point("StartPoint", x0, y0);
        a.point("EndPoint", x1, y1);
        b.angle = std::atan2(x1 - x0, -(y1 - y0)) * 180 / 3.14159265358979323846;
        if (b.angle < 0) b.angle += 360;
    } else if (e->name == "RadialGradientBrush") {
        b.kind = Brush::Kind::Radial;
        a.point("Center", b.centerX, b.centerY);
        b.radiusX = a.num("RadiusX", 0.5, 0, 10);
        b.radiusY = a.num("RadiusY", 0.5, 0, 10);
    } else {
        return {};
    }
    if (b.kind == Brush::Kind::Linear || b.kind == Brush::Kind::Radial) {
        auto stops = readStops(*e);
        if (!stops) return {};
        b.stops = std::move(*stops);
        for (auto& stop : b.stops) stop.color = fade(stop.color);
    }
    if (!a.done()) return {};
    return b;
}

std::optional<Value> choice(std::string_view text, std::initializer_list<std::string_view> options) {
    int i = 0;
    for (auto option : options) {
        if (same(text, option)) return Choice{i};
        ++i;
    }
    return {};
}

}  // namespace

std::string_view trim(std::string_view s) {
    auto space = [](char c) { return c == ' ' || c == '\t' || c == '\r' || c == '\n'; };
    while (!s.empty() && space(s.front())) s.remove_prefix(1);
    while (!s.empty() && space(s.back())) s.remove_suffix(1);
    return s;
}

Color Color::alpha(double factor) const {
    Color c = *this;
    c.a = static_cast<uint8_t>(std::lround(std::clamp(a * factor, 0.0, 255.0)));
    return c;
}

std::optional<Color> parseColor(std::string_view text) {
    if (same(text, "transparent")) return Color{0, 0, 0, 0};
    if (!text.starts_with('#')) return {};
    text.remove_prefix(1);
    int d[8];
    if (text.size() != 3 && text.size() != 6 && text.size() != 8) return {};
    for (size_t i = 0; i < text.size(); ++i)
        if ((d[i] = hexDigit(text[i])) < 0) return {};
    auto byte = [&](int i) { return static_cast<uint8_t>(d[i * 2] * 16 + d[i * 2 + 1]); };
    if (text.size() == 3) return Color{static_cast<uint8_t>(d[0] * 17), static_cast<uint8_t>(d[1] * 17), static_cast<uint8_t>(d[2] * 17), 255};
    return Color{byte(0), byte(1), byte(2), text.size() == 8 ? byte(3) : static_cast<uint8_t>(255)};
}

std::string_view propertyName(Property property) { return kProperties[static_cast<size_t>(property)].name; }

std::optional<Property> findProperty(std::string_view name) {
    for (size_t i = 0; i < kProperties.size(); ++i)
        if (kProperties[i].name == name) return static_cast<Property>(i);
    return {};
}

std::optional<Value> parseValue(Property property, std::string_view text, std::string& error) {
    const auto& info = kProperties[static_cast<size_t>(property)];
    text = trim(text);
    std::optional<Value> out;
    switch (info.kind) {
        case Kind::Brush:
            if (auto c = parseColor(text)) out = Brush{.color = *c};
            else if (text.starts_with('<')) {
                if (auto b = readBrushElement(text)) out = std::move(*b);
            }
            break;
        case Kind::Thickness:
            if (auto n = numbers(text, info.min, info.max)) {
                auto& v = *n;
                if (v.size() == 1) out = Thickness{v[0], v[0], v[0], v[0]};
                else if (v.size() == 2) out = Thickness{v[0], v[1], v[0], v[1]};
                else if (v.size() == 4) out = Thickness{v[0], v[1], v[2], v[3]};
            }
            break;
        case Kind::Corners:
            if (auto n = numbers(text, info.min, info.max)) {
                auto& v = *n;
                if (v.size() == 1) out = Corners{v[0], v[0], v[0], v[0]};
                else if (v.size() == 4) out = Corners{v[0], v[1], v[2], v[3]};
            }
            break;
        case Kind::Length:
            if (same(text, "Auto")) { out = Auto{}; break; }
            [[fallthrough]];
        case Kind::Number:
            if (auto n = number(text, info.min, info.max)) out = *n;
            break;
        case Kind::Visibility: out = choice(text, {"Visible", "Collapsed"}); break;
        case Kind::Horizontal: out = choice(text, {"Left", "Center", "Right", "Stretch"}); break;
        case Kind::Vertical: out = choice(text, {"Top", "Center", "Bottom", "Stretch"}); break;
        case Kind::Font: {
            // Installed fonts only: letters, digits, spaces, commas and dashes
            // leave no way to write a path or address.
            bool ok = !text.empty() && text.size() <= 120;
            for (char c : text)
                ok &= (c >= 'a' && c <= 'z') || (c >= 'A' && c <= 'Z') || (c >= '0' && c <= '9') || c == ' ' || c == ',' || c == '-';
            if (ok) out = Font{std::string(text)};
            break;
        }
    }
    if (!out) error = "\"" + std::string(text.substr(0, 80)) + "\" is not a value " + std::string(info.name) + " accepts";
    return out;
}

}  // namespace wt
