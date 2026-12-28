#include "themed_value.h"

#include <winrt/Windows.UI.Xaml.Markup.h>

#include <cstdio>

#include "log.h"
#include "properties.h"

namespace wt {
namespace {

std::string hex(winrt::Windows::UI::Color c) {
    char text[12];
    sprintf_s(text, "#%02X%02X%02X%02X", c.A, c.R, c.G, c.B);
    return text;
}

std::string number(double v) {
    char text[32];
    sprintf_s(text, "%.4f", v);
    return text;
}

std::string describe(const wf::IInspectable& value, const std::string& key) {
    if (auto b = value.try_as<wuxm::SolidColorBrush>())
        return "<SolidColorBrush x:Key=\"" + key + "\" Color=\"" + hex(b.Color()) + "\" Opacity=\"" + number(b.Opacity()) + "\"/>";
    if (auto b = value.try_as<wuxm::AcrylicBrush>()) {
        std::string text = "<AcrylicBrush x:Key=\"" + key + "\" TintColor=\"" + hex(b.TintColor()) + "\" TintOpacity=\"" + number(b.TintOpacity()) + "\" FallbackColor=\"" +
                           hex(b.FallbackColor()) + "\" Opacity=\"" + number(b.Opacity()) + "\" BackgroundSource=\"" +
                           (b.BackgroundSource() == wuxm::AcrylicBackgroundSource::HostBackdrop ? "HostBackdrop" : "Backdrop") + "\"";
        if (auto luminosity = b.TintLuminosityOpacity()) text += " TintLuminosityOpacity=\"" + number(luminosity.Value()) + "\"";
        return text + "/>";
    }
    return {};
}

// The type as XAML spells it, for the plain elements a template is made of.
std::string plainType(const wux::FrameworkElement& element) {
    auto name = winrt::to_string(winrt::get_class_name(element));
    for (std::string_view space : {"Windows.UI.Xaml.Controls.", "Windows.UI.Xaml.Shapes."})
        if (name.starts_with(space) && name.find('.', space.size()) == name.npos) return name.substr(space.size());
    return {};
}

}  // namespace

void inOtherTheme(const wux::FrameworkElement& element, const std::function<void()>& f) {
    guarded([&] {
        const auto property = wux::FrameworkElement::RequestedThemeProperty();
        auto before = element.ReadLocalValue(property);
        if (before && before.try_as<wux::Data::BindingExpressionBase>()) return;
        element.RequestedTheme(element.ActualTheme() == wux::ElementTheme::Dark ? wux::ElementTheme::Light : wux::ElementTheme::Dark);
        guarded(f);
        if (before == wux::DependencyProperty::UnsetValue()) element.ClearValue(property);
        else element.SetValue(property, before);
    });
}

bool putThemedValue(const wux::FrameworkElement& element, const wux::DependencyProperty& dp, std::string_view property, const wf::IInspectable& dark, const wf::IInspectable& light) {
    bool done = false;
    guarded([&] {
        const auto type = plainType(element);
        const std::string key = "WinThemr" + std::string(property), night = describe(dark, key), day = describe(light, key);
        if (type.empty() || night.empty() || day.empty()) return;
        auto text = "<ResourceDictionary xmlns=\"http://schemas.microsoft.com/winfx/2006/xaml/presentation\" xmlns:x=\"http://schemas.microsoft.com/winfx/2006/xaml\">"
                    "<ResourceDictionary.ThemeDictionaries>"
                    "<ResourceDictionary x:Key=\"Default\">" + night + "</ResourceDictionary><ResourceDictionary x:Key=\"Light\">" + day + "</ResourceDictionary>"
                    "</ResourceDictionary.ThemeDictionaries>"
                    "<Style x:Key=\"" + key + "Style\" TargetType=\"" + type + "\"><Setter Property=\"" + std::string(property) + "\" Value=\"{ThemeResource " + key + "}\"/></Style>"
                    "</ResourceDictionary>";
        auto resources = wux::Markup::XamlReader::Load(winrt::to_hstring(text)).as<wux::ResourceDictionary>();
        auto style = resources.Lookup(winrt::box_value(winrt::to_hstring(key + "Style"))).as<wux::Style>();
        auto merged = element.Resources().MergedDictionaries();
        const auto old = element.Style();
        if (old) style.BasedOn(old);
        merged.Append(resources);
        element.Style(style);
        element.ClearValue(dp);

        auto shows = [&](const wf::IInspectable& wanted) { return describe(element.GetAnimationBaseValue(dp), key) == describe(wanted, key); };
        const bool isDark = element.ActualTheme() == wux::ElementTheme::Dark;
        bool now = shows(isDark ? dark : light), then = false;
        inOtherTheme(element, [&] { then = shows(isDark ? light : dark); });
        done = now && then && shows(isDark ? dark : light);
        if (done) return;
        log("themed %s on %s does not follow: %d %d", std::string(property).c_str(), type.c_str(), now, then);
        if (old) element.Style(old);
        else element.ClearValue(wux::FrameworkElement::StyleProperty());
        if (uint32_t index = 0; merged.IndexOf(resources, index)) merged.RemoveAt(index);
    });
    return done;
}

}  // namespace wt
