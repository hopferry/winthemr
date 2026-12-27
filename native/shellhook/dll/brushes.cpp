#include "brushes.h"

#include <d2d1_1.h>
#include <d2d1effects.h>
#include <windows.graphics.effects.interop.h>
#include <winrt/Windows.Graphics.Effects.h>

#include <algorithm>
#include <cmath>
#include <vector>

namespace wt {
namespace {

namespace abi = ABI::Windows::Graphics::Effects;
namespace wge = winrt::Windows::Graphics::Effects;

// The compositor describes effects by Direct2D effect id and properties in the
// order of that effect's property enum. One class covers all we need.
struct Effect : winrt::implements<Effect, wge::IGraphicsEffect, wge::IGraphicsEffectSource, abi::IGraphicsEffectD2D1Interop> {
    Effect(const GUID& id, std::vector<wf::IPropertyValue> properties, std::vector<wge::IGraphicsEffectSource> sources)
        : id_(id), properties_(std::move(properties)), sources_(std::move(sources)) {}

    winrt::hstring Name() { return name_; }
    void Name(const winrt::hstring& name) { name_ = name; }

    IFACEMETHODIMP GetEffectId(GUID* id) noexcept override {
        if (!id) return E_POINTER;
        *id = id_;
        return S_OK;
    }
    IFACEMETHODIMP GetNamedPropertyMapping(LPCWSTR, UINT*, abi::GRAPHICS_EFFECT_PROPERTY_MAPPING*) noexcept override {
        return E_INVALIDARG;  // only needed for animated properties
    }
    IFACEMETHODIMP GetPropertyCount(UINT* count) noexcept override {
        if (!count) return E_POINTER;
        *count = static_cast<UINT>(properties_.size());
        return S_OK;
    }
    IFACEMETHODIMP GetProperty(UINT index, ABI::Windows::Foundation::IPropertyValue** value) noexcept override {
        if (!value) return E_POINTER;
        if (index >= properties_.size()) return E_BOUNDS;
        winrt::copy_to_abi(properties_[index], *reinterpret_cast<void**>(value));
        return S_OK;
    }
    IFACEMETHODIMP GetSource(UINT index, abi::IGraphicsEffectSource** source) noexcept override {
        if (!source) return E_POINTER;
        if (index >= sources_.size()) return E_BOUNDS;
        winrt::copy_to_abi(sources_[index], *reinterpret_cast<void**>(source));
        return S_OK;
    }
    IFACEMETHODIMP GetSourceCount(UINT* count) noexcept override {
        if (!count) return E_POINTER;
        *count = static_cast<UINT>(sources_.size());
        return S_OK;
    }

private:
    GUID id_;
    std::vector<wf::IPropertyValue> properties_;
    std::vector<wge::IGraphicsEffectSource> sources_;
    winrt::hstring name_;
};

wf::IPropertyValue boxed(float v) { return wf::PropertyValue::CreateSingle(v).as<wf::IPropertyValue>(); }
wf::IPropertyValue boxed(uint32_t v) { return wf::PropertyValue::CreateUInt32(v).as<wf::IPropertyValue>(); }
wf::IPropertyValue boxed(winrt::array_view<const float> v) { return wf::PropertyValue::CreateSingleArray(v).as<wf::IPropertyValue>(); }

bool transparencyOn() {
    DWORD on = 1, size = sizeof on;
    RegGetValueW(HKEY_CURRENT_USER, L"Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize", L"EnableTransparency", RRF_RT_REG_DWORD,
                 nullptr, &on, &size);
    return on != 0;
}

wuc::CompositionBrush glass(const wuc::Compositor& compositor, const Brush& b) {
    auto tint = b.color;
    if (!transparencyOn()) {
        // Same as Windows' own acrylic: without transparency, a solid colour.
        tint.a = std::max<uint8_t>(tint.a, 235);
        return compositor.CreateColorBrush(toXaml(tint));
    }
    wge::IGraphicsEffectSource top = wuc::CompositionEffectSourceParameter(L"backdrop");
    if (b.blur > 0) {
        top = *winrt::make_self<Effect>(CLSID_D2D1GaussianBlur,
                                        std::vector{boxed(static_cast<float>(b.blur)), boxed(uint32_t{D2D1_GAUSSIANBLUR_OPTIMIZATION_BALANCED}),
                                                    boxed(uint32_t{D2D1_BORDER_MODE_HARD})},
                                        std::vector{top});
    }
    // A little extra colour, so blurred wallpaper does not look grey.
    constexpr float s = 1.35f, r = 0.2126f * (1 - s), g = 0.7152f * (1 - s), bl = 0.0722f * (1 - s);
    const float saturate[20] = {r + s, r, r, 0, g, g + s, g, 0, bl, bl, bl + s, 0, 0, 0, 0, 1, 0, 0, 0, 0};
    top = *winrt::make_self<Effect>(CLSID_D2D1ColorMatrix,
                                    std::vector{boxed(winrt::array_view<const float>(saturate, saturate + 20)),
                                                boxed(uint32_t{D2D1_COLORMATRIX_ALPHA_MODE_PREMULTIPLIED}),
                                                wf::PropertyValue::CreateBoolean(true).as<wf::IPropertyValue>()},
                                    std::vector{top});
    const float color[4] = {tint.r / 255.f, tint.g / 255.f, tint.b / 255.f, tint.a / 255.f};
    wge::IGraphicsEffectSource flood = *winrt::make_self<Effect>(CLSID_D2D1Flood, std::vector{boxed(winrt::array_view<const float>(color, color + 4))},
                                                                 std::vector<wge::IGraphicsEffectSource>{});
    auto blend = winrt::make_self<Effect>(CLSID_D2D1Composite, std::vector{boxed(uint32_t{D2D1_COMPOSITE_MODE_SOURCE_OVER})}, std::vector{top, flood});
    auto brush = compositor.CreateEffectFactory(*blend).CreateBrush();
    brush.SetSourceParameter(L"backdrop", compositor.CreateBackdropBrush());
    return brush;
}

wuc::CompositionBrush radial(const wuc::Compositor& compositor, const Brush& b) {
    auto brush = compositor.CreateRadialGradientBrush();
    brush.EllipseCenter({static_cast<float>(b.centerX), static_cast<float>(b.centerY)});
    brush.EllipseRadius({static_cast<float>(b.radiusX), static_cast<float>(b.radiusY)});
    for (const auto& stop : b.stops) brush.ColorStops().Append(compositor.CreateColorGradientStop(static_cast<float>(stop.offset), toXaml(stop.color)));
    return brush;
}

struct ComposedBrush : wuxm::XamlCompositionBrushBaseT<ComposedBrush> {
    explicit ComposedBrush(Brush brush) : brush_(std::move(brush)) {
        // What XAML paints if the compositor brush cannot be made.
        Color fallback = brush_.kind == Brush::Kind::Glass ? brush_.color : brush_.stops.front().color;
        FallbackColor(toXaml(fallback));
    }
    void OnConnected() {
        if (CompositionBrush()) return;
        guarded([&] {
            // Every element of a thread shares one compositor.
            auto compositor = wux::Hosting::ElementCompositionPreview::GetElementVisual(wuxc::Border()).Compositor();
            CompositionBrush(brush_.kind == Brush::Kind::Glass ? glass(compositor, brush_) : radial(compositor, brush_));
        });
    }
    void OnDisconnected() {
        if (auto brush = CompositionBrush()) {
            CompositionBrush(nullptr);
            brush.Close();
        }
    }

private:
    Brush brush_;
};

}  // namespace

winrt::Windows::UI::Color toXaml(Color c) { return {c.a, c.r, c.g, c.b}; }

wuxm::Brush makeBrush(const Brush& b) {
    switch (b.kind) {
        case Brush::Kind::Solid: return wuxm::SolidColorBrush(toXaml(b.color));
        case Brush::Kind::Linear: {
            wuxm::LinearGradientBrush brush;
            double a = b.angle * 3.14159265358979323846 / 180, x = std::sin(a) / 2, y = -std::cos(a) / 2;
            // Stretch to the corners, so 45 degrees runs corner to corner.
            double k = 1 / std::max(std::abs(std::sin(a)) + 0.0, std::abs(std::cos(a)));
            brush.StartPoint({static_cast<float>(0.5 - x * k), static_cast<float>(0.5 - y * k)});
            brush.EndPoint({static_cast<float>(0.5 + x * k), static_cast<float>(0.5 + y * k)});
            for (const auto& stop : b.stops) {
                wuxm::GradientStop s;
                s.Color(toXaml(stop.color));
                s.Offset(stop.offset);
                brush.GradientStops().Append(s);
            }
            return brush;
        }
        default: return winrt::make<ComposedBrush>(b);
    }
}

}  // namespace wt
