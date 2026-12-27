#include "properties.h"

#include <cmath>
#include <limits>

#include "brushes.h"

namespace wt {
namespace {

template <class T>
bool is(const wux::FrameworkElement& e) { return e.try_as<T>() != nullptr; }

template <class T>
bool sameBoxed(const wf::IInspectable& a, const wf::IInspectable& b, bool& known) {
    auto x = a.try_as<wf::IReference<T>>();
    if (!x) return false;
    known = true;
    auto y = b.try_as<wf::IReference<T>>();
    return y && x.Value() == y.Value();
}

}  // namespace

wux::DependencyProperty dependencyProperty(const wux::FrameworkElement& e, Property property) {
    using namespace wuxc;
    namespace shapes = wux::Shapes;
    using FE = wux::FrameworkElement;
    switch (property) {
        case Property::Background:
            if (is<Control>(e)) return Control::BackgroundProperty();
            if (is<Panel>(e)) return Panel::BackgroundProperty();
            if (is<Border>(e)) return Border::BackgroundProperty();
            if (is<ContentPresenter>(e)) return ContentPresenter::BackgroundProperty();
            break;
        case Property::BorderBrush:
            if (is<Control>(e)) return Control::BorderBrushProperty();
            if (is<Border>(e)) return Border::BorderBrushProperty();
            if (is<Grid>(e)) return Grid::BorderBrushProperty();
            if (is<StackPanel>(e)) return StackPanel::BorderBrushProperty();
            if (is<ContentPresenter>(e)) return ContentPresenter::BorderBrushProperty();
            break;
        case Property::BorderThickness:
            if (is<Control>(e)) return Control::BorderThicknessProperty();
            if (is<Border>(e)) return Border::BorderThicknessProperty();
            if (is<Grid>(e)) return Grid::BorderThicknessProperty();
            if (is<StackPanel>(e)) return StackPanel::BorderThicknessProperty();
            if (is<ContentPresenter>(e)) return ContentPresenter::BorderThicknessProperty();
            break;
        case Property::CornerRadius:
            if (is<Control>(e)) return Control::CornerRadiusProperty();
            if (is<Border>(e)) return Border::CornerRadiusProperty();
            if (is<Grid>(e)) return Grid::CornerRadiusProperty();
            if (is<StackPanel>(e)) return StackPanel::CornerRadiusProperty();
            if (is<ContentPresenter>(e)) return ContentPresenter::CornerRadiusProperty();
            break;
        case Property::Padding:
            if (is<Control>(e)) return Control::PaddingProperty();
            if (is<Border>(e)) return Border::PaddingProperty();
            if (is<Grid>(e)) return Grid::PaddingProperty();
            if (is<StackPanel>(e)) return StackPanel::PaddingProperty();
            if (is<ContentPresenter>(e)) return ContentPresenter::PaddingProperty();
            if (is<TextBlock>(e)) return TextBlock::PaddingProperty();
            break;
        case Property::Foreground:
            if (is<TextBlock>(e)) return TextBlock::ForegroundProperty();
            if (is<Control>(e)) return Control::ForegroundProperty();
            if (is<IconElement>(e)) return IconElement::ForegroundProperty();
            if (is<ContentPresenter>(e)) return ContentPresenter::ForegroundProperty();
            break;
        case Property::FontSize:
            if (is<TextBlock>(e)) return TextBlock::FontSizeProperty();
            if (is<Control>(e)) return Control::FontSizeProperty();
            if (is<FontIcon>(e)) return FontIcon::FontSizeProperty();
            if (is<ContentPresenter>(e)) return ContentPresenter::FontSizeProperty();
            break;
        case Property::FontWeight:
            if (is<TextBlock>(e)) return TextBlock::FontWeightProperty();
            if (is<Control>(e)) return Control::FontWeightProperty();
            if (is<ContentPresenter>(e)) return ContentPresenter::FontWeightProperty();
            break;
        case Property::FontFamily:
            if (is<TextBlock>(e)) return TextBlock::FontFamilyProperty();
            if (is<Control>(e)) return Control::FontFamilyProperty();
            if (is<ContentPresenter>(e)) return ContentPresenter::FontFamilyProperty();
            break;
        case Property::Fill: if (is<shapes::Shape>(e)) return shapes::Shape::FillProperty(); break;
        case Property::Stroke: if (is<shapes::Shape>(e)) return shapes::Shape::StrokeProperty(); break;
        case Property::StrokeThickness: if (is<shapes::Shape>(e)) return shapes::Shape::StrokeThicknessProperty(); break;
        case Property::RadiusX: if (is<shapes::Rectangle>(e)) return shapes::Rectangle::RadiusXProperty(); break;
        case Property::RadiusY: if (is<shapes::Rectangle>(e)) return shapes::Rectangle::RadiusYProperty(); break;
        case Property::Spacing: if (is<StackPanel>(e)) return StackPanel::SpacingProperty(); break;
        case Property::Margin: return FE::MarginProperty();
        case Property::Width: return FE::WidthProperty();
        case Property::Height: return FE::HeightProperty();
        case Property::MinWidth: return FE::MinWidthProperty();
        case Property::MinHeight: return FE::MinHeightProperty();
        case Property::MaxWidth: return FE::MaxWidthProperty();
        case Property::MaxHeight: return FE::MaxHeightProperty();
        case Property::HorizontalAlignment: return FE::HorizontalAlignmentProperty();
        case Property::VerticalAlignment: return FE::VerticalAlignmentProperty();
        case Property::Opacity: return wux::UIElement::OpacityProperty();
        case Property::Visibility: return wux::UIElement::VisibilityProperty();
        case Property::Count: break;
    }
    return nullptr;
}

wf::IInspectable toXaml(Property property, const Value& value) {
    struct Visitor {
        Property property;
        wf::IInspectable operator()(const Brush& b) const { return makeBrush(b); }
        wf::IInspectable operator()(double d) const {
            if (property == Property::FontWeight) return winrt::box_value(winrt::Windows::UI::Text::FontWeight{static_cast<uint16_t>(d)});
            return winrt::box_value(d);
        }
        wf::IInspectable operator()(const Thickness& t) const { return winrt::box_value(wux::Thickness{t.left, t.top, t.right, t.bottom}); }
        wf::IInspectable operator()(const Corners& c) const {
            return winrt::box_value(wux::CornerRadius{c.topLeft, c.topRight, c.bottomRight, c.bottomLeft});
        }
        wf::IInspectable operator()(Auto) const { return winrt::box_value(std::numeric_limits<double>::quiet_NaN()); }
        wf::IInspectable operator()(const Font& f) const { return wuxm::FontFamily(winrt::to_hstring(f.family)); }
        wf::IInspectable operator()(Choice c) const {
            switch (property) {
                case Property::Visibility: return winrt::box_value(static_cast<wux::Visibility>(c.index));
                case Property::HorizontalAlignment: return winrt::box_value(static_cast<wux::HorizontalAlignment>(c.index));
                default: return winrt::box_value(static_cast<wux::VerticalAlignment>(c.index));
            }
        }
    };
    return std::visit(Visitor{property}, value);
}

bool sameValue(const wf::IInspectable& a, const wf::IInspectable& b) {
    if (a == b) return true;
    if (!a || !b) return false;
    // XAML copies a brush before animating it; a copy counts as the same value.
    if (auto x = a.try_as<wuxm::SolidColorBrush>()) {
        auto y = b.try_as<wuxm::SolidColorBrush>();
        return y && x.Color() == y.Color() && x.Opacity() == y.Opacity();
    }
    if (auto x = a.try_as<wf::IReference<double>>()) {
        auto y = b.try_as<wf::IReference<double>>();
        return y && (x.Value() == y.Value() || (std::isnan(x.Value()) && std::isnan(y.Value())));
    }
    bool known = false;
    bool same = sameBoxed<wux::Thickness>(a, b, known) || sameBoxed<wux::CornerRadius>(a, b, known) || sameBoxed<wux::Visibility>(a, b, known) ||
                sameBoxed<wux::HorizontalAlignment>(a, b, known) || sameBoxed<wux::VerticalAlignment>(a, b, known) ||
                sameBoxed<winrt::Windows::UI::Text::FontWeight>(a, b, known);
    return known && same;
}

}  // namespace wt
