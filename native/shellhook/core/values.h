// The only things a style can set: plain values, never arbitrary XAML objects.
// Rule text from a theme is parsed into these types and built natively, so no
// theme text ever reaches a XAML parser.
#pragma once
#include <cstdint>
#include <optional>
#include <string>
#include <string_view>
#include <variant>
#include <vector>

namespace wt {

struct Color {
    uint8_t r = 0, g = 0, b = 0, a = 255;
    bool operator==(const Color&) const = default;
    Color alpha(double factor) const;
    bool isDark() const { return r * 0.299 + g * 0.587 + b * 0.114 < 128; }
};

// `#RGB`, `#RRGGBB` or `#RRGGBBAA`, alpha last as everywhere in WinThemr.
std::optional<Color> parseColor(std::string_view text);

struct GradientStop {
    Color color;
    double offset = 0;
    bool operator==(const GradientStop&) const = default;
};

struct Brush {
    enum class Kind { Solid, Linear, Radial, Glass };
    Kind kind = Kind::Solid;
    Color color;                      // Solid colour, or Glass tint
    std::vector<GradientStop> stops;  // Linear and Radial
    double angle = 0;                 // Linear, CSS degrees: 0 = up, 90 = right
    double blur = 20;                 // Glass
    double centerX = 0.5, centerY = 0.5, radiusX = 0.5, radiusY = 0.5;  // Radial, relative
    bool operator==(const Brush&) const = default;
};

struct Thickness {
    double left = 0, top = 0, right = 0, bottom = 0;
    bool operator==(const Thickness&) const = default;
};
struct Corners {
    double topLeft = 0, topRight = 0, bottomRight = 0, bottomLeft = 0;
    bool operator==(const Corners&) const = default;
};
struct Auto { bool operator==(const Auto&) const = default; };
// Position in the option list of the property, equal to the XAML enum value.
struct Choice { int index = 0; bool operator==(const Choice&) const = default; };
struct Font { std::string family; bool operator==(const Font&) const = default; };

using Value = std::variant<Brush, double, Thickness, Corners, Auto, Choice, Font>;

enum class Property {
    Background, BorderBrush, Foreground, Fill, Stroke,
    BorderThickness, CornerRadius, Margin, Padding,
    Width, Height, MinWidth, MinHeight, MaxWidth, MaxHeight,
    Opacity, FontSize, FontWeight, StrokeThickness, RadiusX, RadiusY, Spacing,
    Visibility, HorizontalAlignment, VerticalAlignment, FontFamily,
    Count
};

std::string_view propertyName(Property property);
std::optional<Property> findProperty(std::string_view name);

// Reads a rule value for that property. Empty with `error` set when the text is
// not one of the allowed forms.
std::optional<Value> parseValue(Property property, std::string_view text, std::string& error);

std::string_view trim(std::string_view s);

}  // namespace wt
