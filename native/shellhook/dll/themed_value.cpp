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

std::string describe(const wf::IInspectable& value) {
    if (auto b = value.try_as<wuxm::SolidColorBrush>())
        return "<SolidColorBrush x:Key=\"V\" Color=\"" + hex(b.Color()) + "\" Opacity=\"" + number(b.Opacity()) + "\"/>";
    if (auto b = value.try_as<wuxm::AcrylicBrush>()) {
        std::string text = "<AcrylicBrush x:Key=\"V\" TintColor=\"" + hex(b.TintColor()) + "\" TintOpacity=\"" + number(b.TintOpacity()) + "\" FallbackColor=\"" +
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

bool putThemedValue(const wux::FrameworkElement& element, const wux::DependencyProperty& dp, std::string_view property, const wf::IInspectable& dark, const wf::IInspectable& light) {
    bool done = false;
    guarded([&] {
        auto type = plainType(element), night = describe(dark), day = describe(light);
        if (type.empty() || night.empty() || day.empty()) {
            log("no themed value for %s: %s", winrt::to_string(winrt::get_class_name(element)).c_str(), winrt::to_string(winrt::get_class_name(night.empty() ? dark : light)).c_str());
            return;
        }
        auto text = "<ResourceDictionary xmlns=\"http://schemas.microsoft.com/winfx/2006/xaml/presentation\" xmlns:x=\"http://schemas.microsoft.com/winfx/2006/xaml\">"
                    "<ResourceDictionary.ThemeDictionaries>"
                    "<ResourceDictionary x:Key=\"Default\">" + night + "</ResourceDictionary><ResourceDictionary x:Key=\"Light\">" + day + "</ResourceDictionary>"
                    "</ResourceDictionary.ThemeDictionaries>"
                    "<Style x:Key=\"S\" TargetType=\"" + type + "\"><Setter Property=\"" + std::string(property) + "\" Value=\"{ThemeResource V}\"/></Style></ResourceDictionary>";
        auto resources = wux::Markup::XamlReader::Load(winrt::to_hstring(text)).as<wux::ResourceDictionary>();
        auto style = resources.Lookup(winrt::box_value(L"S")).as<wux::Style>();
        if (auto old = element.Style()) style.BasedOn(old);
        element.Style(style);
        element.ClearValue(dp);
        done = sameValue(element.GetAnimationBaseValue(dp), element.ActualTheme() == wux::ElementTheme::Light ? light : dark) || dark.try_as<wuxm::AcrylicBrush>();
    });
    return done;
}

}  // namespace wt
