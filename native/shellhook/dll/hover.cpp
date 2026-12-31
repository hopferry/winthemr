#include "hover.h"

#include <winrt/Windows.Devices.Input.h>
#include <winrt/Windows.UI.Input.h>
#include <winrt/Windows.UI.Xaml.Input.h>

#include <algorithm>
#include <chrono>
#include <cmath>
#include <cstdlib>
#include <utility>

#include "held_value.h"
#include "swell.h"

namespace wt {
namespace {

namespace wuxi = winrt::Windows::UI::Xaml::Input;
using Clock = std::chrono::steady_clock;

bool animationsOn() {
    BOOL on = TRUE;
    return !SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION, 0, &on, 0) || on;
}

// Newer builds of Windows have a use of their own for the wheel there.
bool overTray(const wf::IInspectable& source) {
    auto at = source.try_as<wux::DependencyObject>();
    for (int i = 0; i < 40 && at; ++i, at = wuxm::VisualTreeHelper::GetParent(at))
        if (std::wstring_view(winrt::get_class_name(at)).starts_with(L"SystemTray.")) return true;
    return false;
}

// The same as the keys on a keyboard, with the display Windows shows for them.
void turnVolume(int notches) {
    const WORD key = notches > 0 ? VK_VOLUME_UP : VK_VOLUME_DOWN;
    INPUT tap[2]{};
    tap[0].type = tap[1].type = INPUT_KEYBOARD;
    tap[0].ki.wVk = tap[1].ki.wVk = key;
    tap[1].ki.dwFlags = KEYEVENTF_KEYUP;
    for (int i = std::abs(notches); i > 0; --i) SendInput(2, tap, sizeof(INPUT));
}

// The button around a picture, which is what sits in the bar's list.
wux::FrameworkElement buttonAround(const wux::FrameworkElement& picture) {
    wux::DependencyObject at = picture;
    for (int i = 0; i < 20 && at; ++i) {
        auto parent = wuxm::VisualTreeHelper::GetParent(at);
        if (auto e = parent.try_as<wux::FrameworkElement>(); e && e.Name() == L"TaskbarFrameRepeater") return at.try_as<wux::FrameworkElement>();
        at = parent;
    }
    return nullptr;
}

}  // namespace

struct Hover::State : std::enable_shared_from_this<State> {
    struct Item {
        Picture picture;
        wux::FrameworkElement button{nullptr};
        std::unique_ptr<HeldValue> held;
        wuxm::CompositeTransform transform{nullptr};
        double scale = 1, slip = 0;
        // Explorer has a transform of its own there; one of its animations
        // could be looking for it, so ours stays away.
        bool taken = false;
    };
    struct Bar {
        wux::FrameworkElement root{nullptr};
        std::vector<std::pair<wux::RoutedEvent, wf::IInspectable>> handlers;
        std::vector<std::unique_ptr<Item>> items;
        double pointer = 0;
        bool inside = false;
        WheelNotches wheel;
    };
    using Args = wuxi::PointerRoutedEventArgs;

    double magnify = 1;
    bool volume = false;
    BarLayout layout;
    std::vector<std::shared_ptr<Bar>> bars;
    winrt::event_token frames{};
    bool moving = false;
    size_t notches = 0;  // sent so far, for `status`
    Clock::time_point last{};

    // ------------------------------------------------------------- pointer

    // Also hears events that a button has already dealt with.
    void listen(const std::shared_ptr<Bar>& bar, const wux::RoutedEvent& event, void (State::*answer)(Bar&, const Args&)) {
        std::weak_ptr<State> self = weak_from_this();
        std::weak_ptr<Bar> at = bar;
        wuxi::PointerEventHandler handler([self, at, answer](const wf::IInspectable&, const Args& e) {
            guarded([&] {
                auto state = self.lock();
                auto here = at.lock();
                if (state && here) (state.get()->*answer)(*here, e);
            });
        });
        // Taking it off again needs this very box.
        wf::IInspectable boxed = winrt::box_value(handler);
        bar->root.AddHandler(event, boxed, true);
        bar->handlers.emplace_back(event, boxed);
    }

    void moved(Bar& bar, const Args& e) {
        if (e.Pointer().PointerDeviceType() == winrt::Windows::Devices::Input::PointerDeviceType::Touch) return left(bar, e);
        if (!bar.inside && !animationsOn()) return;
        bar.pointer = e.GetCurrentPoint(bar.root).Position().X;
        bar.inside = true;
        start();
    }

    // Also comes when the pointer goes from one button to the next. Then the
    // move that follows at once brings it back.
    void left(Bar& bar, const Args&) {
        bar.wheel.forget();
        if (!std::exchange(bar.inside, false)) return;
        start();
    }

    void turned(Bar& bar, const Args& e) {
        const auto wheel = e.GetCurrentPoint(bar.root).Properties();
        if (wheel.IsHorizontalMouseWheel() || overTray(e.OriginalSource())) return;
        if (const int turns = bar.wheel.add(wheel.MouseWheelDelta())) {
            turnVolume(turns);
            notches += static_cast<size_t>(std::abs(turns));
        }
    }

    // -------------------------------------------------------------- frames

    void start() {
        if (moving) return;
        last = Clock::now();
        std::weak_ptr<State> self = weak_from_this();
        frames = wuxm::CompositionTarget::Rendering([self](auto&&, auto&&) {
            guarded([&] { if (auto state = self.lock()) state->frame(); });
        });
        moving = true;
    }

    void stop() {
        if (!std::exchange(moving, false)) return;
        guarded([&] { wuxm::CompositionTarget::Rendering(frames); });
    }

    void frame() {
        const auto now = Clock::now();
        const double seconds = std::chrono::duration<double>(now - last).count();
        last = now;
        bool more = false;
        for (auto& bar : bars)
            for (auto& item : bar->items)
                // Whatever goes wrong with one picture must not keep us drawing.
                if (!guarded([&] { more |= step(*bar, *item, seconds); })) putBack(*item);
        if (!more) stop();
    }

    // Whether it has further to go.
    bool step(const Bar& bar, Item& item, double seconds) {
        if (item.taken || (!bar.inside && item.scale == 1)) return false;
        const PictureSpot spot = spotOf(bar, item);
        const double most = mostScale(spot, magnify);
        const double wanted = bar.inside ? wantedScale(bar.pointer - spot.x, most) : 1;
        const double next = approach(std::min(item.scale, most), wanted, seconds);
        if (next == 1) putBack(item);
        else if (next != item.scale) show(item, spot, next, most);
        return !item.taken && next != wanted;
    }

    PictureSpot spotOf(const Bar& bar, const Item& item) const {
        const auto& e = item.picture.element;
        const double height = bar.root.ActualHeight();
        // A small bar, or one at the side of the screen, is left alone.
        if (e.Visibility() != wux::Visibility::Visible || std::abs(height - kBarHeight) > 2 || bar.root.ActualWidth() < height) return {};
        PictureSpot s;
        s.width = e.ActualWidth();
        s.height = e.ActualHeight();
        // Our transform keeps this one point where it was, except for the slip.
        const auto foot = e.TransformToVisual(bar.root).TransformPoint({static_cast<float>(s.width / 2), static_cast<float>(s.height)});
        const double edge = item.button.TransformToVisual(bar.root).TransformPoint({0, 0}).X;
        s.x = foot.X;
        s.bottom = foot.Y - item.slip;
        s.side = std::min(s.x - edge, edge + item.button.ActualWidth() - s.x);
        s.top = layout.top;
        s.floor = height - layout.bottom;
        return s;
    }

    void show(Item& item, const PictureSpot& spot, double scale, double most) {
        const auto& e = item.picture.element;
        const auto property = wux::UIElement::RenderTransformProperty();
        const bool first = item.scale == 1;
        if (first) {
            if (e.ReadLocalValue(property) != wux::DependencyProperty::UnsetValue()) {
                item.taken = true;
                return;
            }
            if (!item.transform) item.transform = wuxm::CompositeTransform();
            if (!item.held) item.held = std::make_unique<HeldValue>(e, property, [own = &item] {
                // Not if only our own transform changed inside.
                if (own->picture.element.ReadLocalValue(wux::UIElement::RenderTransformProperty()) == wf::IInspectable(own->transform)) return;
                own->taken = true;
                own->scale = 1;
                own->slip = 0;
            });
            if (item.picture.sharpen) guarded([&] { item.picture.sharpen(most); });
        }
        item.scale = scale;
        item.slip = slipOf(spot, scale);
        item.transform.CenterX(spot.width / 2);
        item.transform.CenterY(spot.height);
        item.transform.ScaleX(scale);
        item.transform.ScaleY(scale);
        item.transform.TranslateY(item.slip);
        if (first) item.held->set(item.transform);
    }

    void putBack(Item& item) {
        if (item.scale == 1) return;
        item.scale = 1;
        item.slip = 0;
        if (item.held) item.held->putBack();
        if (item.picture.sharpen) guarded([&] { item.picture.sharpen(1); });
    }

    // ---------------------------------------------------------------- bars

    void letGo(Bar& bar) {
        for (auto& [event, handler] : bar.handlers) guarded([&] { bar.root.RemoveHandler(event, handler); });
        bar.handlers.clear();
        for (auto& item : bar.items) guarded([&] { putBack(*item); });
        bar.items.clear();
    }
};

Hover::Hover(double magnify, bool volume, const BarLayout& layout) : state_(std::make_shared<State>()) {
    state_->magnify = magnify;
    state_->volume = volume;
    state_->layout = layout;
}

Hover::~Hover() {
    state_->stop();
    for (auto& bar : state_->bars) state_->letGo(*bar);
    state_->bars.clear();
}

void Hover::use(const std::vector<wux::FrameworkElement>& roots, const std::vector<Picture>& pictures) {
    auto& bars = state_->bars;
    std::erase_if(bars, [&](const auto& bar) {
        if (std::find(roots.begin(), roots.end(), bar->root) != roots.end()) return false;
        state_->letGo(*bar);
        return true;
    });
    for (const auto& root : roots) {
        if (std::any_of(bars.begin(), bars.end(), [&](const auto& bar) { return bar->root == root; })) continue;
        auto bar = std::make_shared<State::Bar>();
        bar->root = root;
        bars.push_back(bar);
        guarded([&] {
            if (state_->volume) state_->listen(bar, wux::UIElement::PointerWheelChangedEvent(), &State::turned);
            state_->listen(bar, wux::UIElement::PointerExitedEvent(), &State::left);
            if (state_->magnify <= 1) return;
            state_->listen(bar, wux::UIElement::PointerCanceledEvent(), &State::left);
            state_->listen(bar, wux::UIElement::PointerMovedEvent(), &State::moved);
        });
    }
    if (state_->magnify <= 1) return;
    for (auto& bar : bars) {
        std::erase_if(bar->items, [&](const auto& item) {
            if (std::any_of(pictures.begin(), pictures.end(), [&](const Picture& p) { return p.element == item->picture.element; })) return false;
            guarded([&] { state_->putBack(*item); });
            return true;
        });
        for (const auto& picture : pictures) {
            if (std::any_of(bar->items.begin(), bar->items.end(), [&](const auto& item) { return item->picture.element == picture.element; })) continue;
            guarded([&] {
                if (picture.element.XamlRoot() != bar->root.XamlRoot()) return;
                auto item = std::make_unique<State::Item>();
                item->button = buttonAround(picture.element);
                item->picture = picture;
                if (item->button) bar->items.push_back(std::move(item));
            });
        }
    }
}

json::Value Hover::status() const {
    size_t pictures = 0, taken = 0;
    double largest = 1;
    for (const auto& bar : state_->bars)
        for (const auto& item : bar->items) {
            ++pictures;
            taken += item->taken;
            largest = std::max(largest, item->scale);
        }
    auto out = json::Value::object();
    out.set("bars", state_->bars.size()).set("pictures", pictures).set("taken", taken).set("largest", largest).set("moving", state_->moving).set("notches", state_->notches);
    return out;
}

}  // namespace wt
