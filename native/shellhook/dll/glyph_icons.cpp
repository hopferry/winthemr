#include "glyph_icons.h"

#include <winrt/Windows.UI.Xaml.Automation.Peers.h>

#include <algorithm>
#include <cmath>

#include "held_value.h"

namespace wt {
namespace {

// The magnifier in the search box is drawn at 16, too small for a picture.
constexpr double kSmallest = 20;

std::string keyOf(const wux::FrameworkElement& player) {
    wux::DependencyObject at = player;
    for (int i = 0; i < 6 && at; ++i, at = wuxm::VisualTreeHelper::GetParent(at)) {
        const auto type = winrt::get_class_name(at);
        if (std::wstring_view(type).starts_with(L"SearchUx.")) return "wt:search";
        if (type != L"Taskbar.ExperienceToggleButton") continue;
        const auto id = wux::Automation::AutomationProperties::GetAutomationId(at);
        return id == L"StartButton" ? "wt:start" : id == L"TaskViewButton" ? "wt:taskview" : "";
    }
    return {};
}

wuxc::Border tileBeside(const wux::FrameworkElement& player) {
    auto parent = wuxm::VisualTreeHelper::GetParent(player);
    const int count = parent ? wuxm::VisualTreeHelper::GetChildrenCount(parent) : 0;
    for (int i = 0; i < count; ++i) {
        auto border = wuxm::VisualTreeHelper::GetChild(parent, i).try_as<wuxc::Border>();
        if (border && border.Name() == L"BackgroundElement") return border;
    }
    return nullptr;
}

}  // namespace

struct GlyphIcons::Spot {
    wux::FrameworkElement player{nullptr};
    std::string key;
    wuxc::Border tile{nullptr};
    wuxc::Image image{nullptr};
    std::unique_ptr<HeldValue> unseen;
    double times = 1;  // how much larger than its place it is shown
    winrt::event_token playerSize{}, tileSize{};

    ~Spot() {
        guarded([&] { player.SizeChanged(playerSize); });
        guarded([&] { tile.SizeChanged(tileSize); });
        guarded([&] { if (tile.Child() == image) tile.Child(nullptr); });
    }
};

GlyphIcons::~GlyphIcons() = default;

void GlyphIcons::use(const std::vector<wux::FrameworkElement>& players) {
    std::erase_if(spots_, [&](const auto& s) { return std::find(players.begin(), players.end(), s->player) == players.end(); });
    for (const auto& player : players) {
        if (std::any_of(spots_.begin(), spots_.end(), [&](const auto& s) { return s->player == player; })) continue;
        guarded([&] {
            const std::string key = keyOf(player);
            auto tile = key.empty() || !icons_.picture(key, 24) ? nullptr : tileBeside(player);
            if (!tile || tile.Child()) return;
            auto spot = std::make_shared<Spot>();
            spot->player = player;
            spot->key = key;
            spot->tile = tile;
            spot->image = wuxc::Image();
            spot->image.IsHitTestVisible(false);
            wux::Automation::AutomationProperties::SetAccessibilityView(spot->image, wux::Automation::Peers::AccessibilityView::Raw);
            std::weak_ptr<Spot> weak = spot;
            auto again = [this, weak](auto&&, auto&&) { guarded([&] { if (auto s = weak.lock()) draw(*s); }); };
            spot->playerSize = player.SizeChanged(again);
            spot->tileSize = tile.SizeChanged(again);
            auto hide = [weak] { if (auto s = weak.lock()) s->unseen->set(winrt::box_value(0.0)); };
            spot->unseen = std::make_unique<HeldValue>(player, wux::UIElement::OpacityProperty(), hide);
            tile.Child(spot->image);
            // Only kept once it shows: otherwise it goes again right here and
            // the animation stays as it is.
            draw(*spot);
            spot->unseen->set(winrt::box_value(0.0));
            spots_.push_back(spot);
        });
    }
}

void GlyphIcons::draw() {
    for (auto& spot : spots_) guarded([&] { draw(*spot); });
}

// Where the animation is: in the middle of a button, or left of the text in the
// search box.
void GlyphIcons::draw(Spot& spot) {
    const double width = spot.player.ActualWidth();
    const bool shown = width > 0 && spot.player.Visibility() == wux::Visibility::Visible;
    spot.image.Visibility(shown ? wux::Visibility::Visible : wux::Visibility::Collapsed);
    if (!shown) return;
    const double size = std::max(width, kSmallest);
    auto root = spot.player.XamlRoot();
    spot.image.Width(size);
    spot.image.Height(size);
    spot.image.VerticalAlignment(wux::VerticalAlignment::Center);
    if (spot.tile.ActualWidth() > 2 * spot.tile.ActualHeight()) {
        const double left = spot.player.TransformToVisual(spot.tile).TransformPoint({0, 0}).X - spot.tile.BorderThickness().Left - spot.tile.Padding().Left;
        spot.image.HorizontalAlignment(wux::HorizontalAlignment::Left);
        spot.image.Margin({std::max(0.0, left - (size - width) / 2), 0, 0, 0});
    } else {
        spot.image.HorizontalAlignment(wux::HorizontalAlignment::Center);
        spot.image.Margin({});
    }
    spot.image.Source(icons_.picture(spot.key, static_cast<int>(std::lround(size * spot.times * (root ? root.RasterizationScale() : 1)))));
}

wux::FrameworkElement GlyphIcons::imageFor(const wux::FrameworkElement& player) const {
    for (const auto& spot : spots_)
        if (spot->player == player) return spot->image;
    return nullptr;
}

void GlyphIcons::enlarge(const wux::FrameworkElement& image, double times) {
    for (auto& spot : spots_) {
        if (spot->image != image || spot->times == times) continue;
        spot->times = times;
        draw(*spot);
        return;
    }
}

json::Value GlyphIcons::status() const {
    auto out = json::Value::object();
    for (const auto& s : spots_) out.set(s->key, true);
    return out;
}

}  // namespace wt
