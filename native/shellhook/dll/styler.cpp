#include "styler.h"

#include <algorithm>

#include "log.h"
#include "properties.h"
#include "themed_value.h"
#include "xaml_node.h"

namespace wt {
namespace {

constexpr int kMaxTreeDepth = 200;

// Explorer may write a property we styled, and we write it again. Should the
// two ever start a loop, the property is left to Explorer.
constexpr int kMaxRewrites = 30;
constexpr ULONGLONG kRewriteWindowMs = 1000;

struct Original {
    wf::IInspectable value{nullptr};
    wux::Data::Binding binding{nullptr};
    bool templateBound = false;
    // A visual state had put something else on top of the value.
    bool covered = false;
    wf::IInspectable shown{nullptr};
    // The same two under the other theme. A {ThemeResource} reads as a plain
    // value and is lost once we write ours, yet Windows may have changed
    // between dark and light by the time it is put back.
    wux::ElementTheme theme = wux::ElementTheme::Default;
    wf::IInspectable otherValue{nullptr}, otherShown{nullptr};
};

// Follows the theme from then on if possible, and is right for the theme of the
// moment otherwise. Start in particular hears of a new mode late, often only
// after we are gone.
void putForTheme(const wux::FrameworkElement& e, const wux::DependencyProperty& dp, Property property, const Original& o, const wf::IInspectable& value,
                 const wf::IInspectable& other) {
    if (other && !sameValue(value, other)) {
        bool dark = o.theme == wux::ElementTheme::Dark;
        if (putThemedValue(e, dp, propertyName(property), dark ? value : other, dark ? other : value)) return;
    }
    e.SetValue(dp, other && e.ActualTheme() != o.theme ? other : value);
}

// Gives this one element the other theme while `f` runs. Nothing is drawn in
// between.
template <class F>
void inOtherTheme(const wux::FrameworkElement& e, F&& f) {
    guarded([&] {
        const auto property = wux::FrameworkElement::RequestedThemeProperty();
        auto before = e.ReadLocalValue(property);
        if (before && before.try_as<wux::Data::BindingExpressionBase>()) return;
        e.RequestedTheme(e.ActualTheme() == wux::ElementTheme::Dark ? wux::ElementTheme::Light : wux::ElementTheme::Dark);
        guarded(f);
        if (before == wux::DependencyProperty::UnsetValue()) e.ClearValue(property);
        else e.SetValue(property, before);
    });
}

// Asks XAML what the value would be under the other theme.
void readOtherTheme(const wux::FrameworkElement& e, const wux::DependencyProperty& dp, Original& o) {
    o.theme = e.ActualTheme();
    inOtherTheme(e, [&] {
        o.otherValue = e.ReadLocalValue(dp);
        o.otherShown = e.GetValue(dp);
    });
}

// DBG
std::string dbg(const wf::IInspectable& v) {
    if (!v) return "null";
    std::string n = winrt::to_string(winrt::get_class_name(v));
    n = n.substr(n.rfind('.') + 1);
    char t[90];
    if (auto b = v.try_as<wuxm::SolidColorBrush>()) { auto c = b.Color(); sprintf_s(t, " %02X%02X%02X%02X", c.A, c.R, c.G, c.B); n += t; }
    if (auto b = v.try_as<wuxm::AcrylicBrush>()) { auto c = b.TintColor(), f = b.FallbackColor(); sprintf_s(t, " tint %02X%02X%02X%02X %.2f fall %02X%02X%02X%02X", c.A, c.R, c.G, c.B, b.TintOpacity(), f.A, f.R, f.G, f.B); n += t; }
    sprintf_s(t, " @%llx", reinterpret_cast<unsigned long long>(winrt::get_abi(v)) & 0xffffff);
    return n + t;
}
void dbgState(const char* when, const wux::FrameworkElement& e, const wux::DependencyProperty& dp) {
    if (!(e.Name() == L"AcrylicBorder" && dp == wuxc::Border::BackgroundProperty()) && !(e.Name() == L"RunningIndicator" && dp == wux::Shapes::Shape::FillProperty())) return;
    guarded([&] {
        log("DBG %s theme %d local %s | base %s | shown %s", when, static_cast<int>(e.ActualTheme()), dbg(e.ReadLocalValue(dp)).c_str(), dbg(e.GetAnimationBaseValue(dp)).c_str(), dbg(e.GetValue(dp)).c_str());
    });
}

// Reading and restoring bound values follows the approach of the Windhawk
// taskbar styler (see THIRD_PARTY.md): a {TemplateBinding} reads as null, has
// no binding object and cannot be set again from code.
Original readOriginal(const wux::FrameworkElement& e, const wux::DependencyProperty& dp) {
    dbgState("capture", e, dp);
    if (e.Name() == L"AcrylicBorder" || e.Name() == L"RunningIndicator") inOtherTheme(e, [&] { dbgState("capture-other", e, dp); });
    Original o{e.ReadLocalValue(dp)};
    if (o.value && !o.value.try_as<wux::Data::BindingExpressionBase>()) {
        o.shown = e.GetValue(dp);
        o.covered = !sameValue(o.shown, e.GetAnimationBaseValue(dp));
        if (o.value.try_as<wuxm::Brush>() || (o.covered && o.shown.try_as<wuxm::Brush>())) readOtherTheme(e, dp, o);
        return o;
    }
    if (auto expression = e.GetBindingExpression(dp)) o.binding = expression.ParentBinding();
    o.value = e.GetAnimationBaseValue(dp);
    o.templateBound = !o.binding && o.value;
    return o;
}

bool rebindToTemplate(const wux::FrameworkElement& e, const wux::DependencyProperty& dp, Property property, const wf::IInspectable& value) {
    // Templates often bind these to a property with another name, so guessing
    // would be wrong.
    switch (property) {
        case Property::Fill: case Property::Stroke: case Property::StrokeThickness: case Property::Margin: case Property::Opacity:
        case Property::Visibility: case Property::HorizontalAlignment: case Property::VerticalAlignment:
            return false;
        default: break;
    }
    return guarded([&] {
        wux::Data::RelativeSource source;
        source.Mode(wux::Data::RelativeSourceMode::TemplatedParent);
        wux::Data::Binding binding;
        binding.RelativeSource(source);
        binding.Path(wux::PropertyPath(winrt::to_hstring(propertyName(property))));
        e.SetBinding(dp, binding);
        if (!sameValue(e.GetAnimationBaseValue(dp), value)) throw winrt::hresult_error(E_FAIL);
    });
}

void putBack(const wux::FrameworkElement& e, const wux::DependencyProperty& dp, Property property, const Original& o) {
    if (o.binding && guarded([&] { e.SetBinding(dp, o.binding); })) return;
    if (o.templateBound && rebindToTemplate(e, dp, property, o.value)) return;
    guarded([&] {
        if (o.value == wux::DependencyProperty::UnsetValue()) e.ClearValue(dp);
        else putForTheme(e, dp, property, o, o.value, o.otherValue);
    });
}

// Writing a property ends what a visual state had put on it, and XAML only
// does that part again when the state is entered anew. False if there is no
// current state to enter.
bool replayStates(const wux::FrameworkElement& from) {
    bool replayed = false;
    guarded([&] {
        wux::DependencyObject at = from;
        for (int i = 0; i < 6 && at; ++i, at = wuxm::VisualTreeHelper::GetParent(at)) {
            auto root = at.try_as<wux::FrameworkElement>();
            auto control = root ? wuxm::VisualTreeHelper::GetParent(root).try_as<wuxc::Control>() : nullptr;
            if (!control) continue;
            for (const auto& group : wux::VisualStateManager::GetVisualStateGroups(root)) {
                auto name = group.Name();
                // Only groups that are about looks; others move content around.
                if (name != L"CommonStates" && name != L"RunningIndicatorStates" && name != L"AcrylicStates" && name != L"AcrylicThemeStates") continue;
                auto current = group.CurrentState();
                if (!current) continue;
                for (const auto& other : group.States()) {
                    if (other.Name() == current.Name()) continue;
                    wux::VisualStateManager::GoToState(control, other.Name(), false);
                    wux::VisualStateManager::GoToState(control, current.Name(), false);
                    replayed = true;
                    break;
                }
            }
            return;
        }
    });
    return replayed;
}

// Before animating it, XAML replaces a compositor brush with a bare copy that
// paints nothing. Such a copy is never the original.
bool isEmptyBrushCopy(const wf::IInspectable& v) {
    return v && winrt::get_class_name(v) == winrt::name_of<wuxm::XamlCompositionBrushBase>();
}

wux::VisualStateGroup findStateGroup(const wux::FrameworkElement& e, std::string_view name) {
    auto wanted = winrt::to_hstring(name);
    for (const auto& group : wux::VisualStateManager::GetVisualStateGroups(e))
        if (group.Name() == wanted) return group;
    return nullptr;
}

}  // namespace

InstanceHandle handleOf(const wf::IInspectable& element) {
    return reinterpret_cast<InstanceHandle>(winrt::get_abi(element.as<wf::IInspectable>()));
}

struct Styler::Slot {
    struct Option { int group; std::string state; Value value; };
    Property property{};
    wux::DependencyProperty dp{nullptr};
    std::vector<Option> options;  // later ones win
    int current = -1;             // option in place, -1 = original value
    Original original;
    wf::IInspectable applied{nullptr};
    int64_t token = 0;
    int rewrites = 0;
    ULONGLONG windowStart = 0;
    bool replay = false;  // a visual state may have to be applied again
};

struct Styler::Tracked : std::enable_shared_from_this<Tracked> {
    struct Group { wux::VisualStateGroup group{nullptr}; winrt::event_token token; std::string state; };
    wux::FrameworkElement element{nullptr};
    std::vector<size_t> rules;
    std::vector<Slot> slots;
    std::vector<Group> groups;
    bool writing = false;

    int groupIndex(const wux::VisualStateGroup& group) {
        for (size_t i = 0; i < groups.size(); ++i)
            if (groups[i].group == group) return static_cast<int>(i);
        auto state = group.CurrentState();
        groups.push_back({group, {}, state ? winrt::to_string(state.Name()) : ""});
        return static_cast<int>(groups.size()) - 1;
    }

    Slot& slot(Property property, const wux::DependencyProperty& dp) {
        for (auto& s : slots)
            if (s.property == property) return s;
        slots.push_back({property, dp});
        return slots.back();
    }

    void write(Slot& s, const wf::IInspectable& value) {
        writing = true;
        guarded([&] { element.SetValue(s.dp, value); });
        writing = false;
    }

    void refresh(Slot& s) {
        int want = -1;
        for (size_t i = 0; i < s.options.size(); ++i) {
            const auto& o = s.options[i];
            if (o.group < 0 || groups[o.group].state == o.state) want = static_cast<int>(i);
        }
        if (want == s.current) return;
        if (want < 0) {
            restore(s);
            return;
        }
        if (s.current < 0) {
            s.original = readOriginal(element, s.dp);
            s.replay |= s.original.covered;
        }
        s.current = want;
        s.applied = toXaml(s.property, s.options[want].value);
        write(s, s.applied);
    }

    void restore(Slot& s) {
        if (s.current < 0) return;
        s.current = -1;
        s.applied = nullptr;
        writing = true;
        dbgState("before", element, s.dp);
        putBack(element, s.dp, s.property, s.original);
        dbgState("restored", element, s.dp);
        writing = false;
    }

    // Someone else changed the property.
    void changed(Slot& s) {
        if (writing || s.current < 0) return;
        auto now = element.ReadLocalValue(s.dp);
        bool kept = sameValue(now, s.applied);
        dbgState("changed", element, s.dp);
        // A visual state leaves our value alone and lays its own on top.
        if (kept && sameValue(element.GetValue(s.dp), s.applied)) return;
        writing = true;
        if (!kept && !isEmptyBrushCopy(now)) s.original = readOriginal(element, s.dp);
        writing = false;
        s.replay = true;
        ULONGLONG tick = GetTickCount64();
        if (tick - s.windowStart > kRewriteWindowMs) { s.windowStart = tick; s.rewrites = 0; }
        if (++s.rewrites > kMaxRewrites) return;
        // A fresh value, because a compositor brush that was animated away has
        // been closed.
        s.applied = toXaml(s.property, s.options[s.current].value);
        write(s, s.applied);
    }

    void start() {
        std::weak_ptr<Tracked> weak = shared_from_this();
        for (size_t i = 0; i < slots.size(); ++i) {
            guarded([&] { refresh(slots[i]); });
            guarded([&] {
                slots[i].token = element.RegisterPropertyChangedCallback(slots[i].dp, [weak, i](auto&&, auto&&) {
                    guarded([&] { if (auto self = weak.lock(); self && i < self->slots.size()) self->changed(self->slots[i]); });
                });
            });
        }
        for (size_t i = 0; i < groups.size(); ++i) {
            guarded([&] {
                groups[i].token = groups[i].group.CurrentStateChanged([weak, i](auto&&, const wux::VisualStateChangedEventArgs& e) {
                    guarded([&] {
                        auto self = weak.lock();
                        if (!self || i >= self->groups.size()) return;
                        auto state = e.NewState();
                        self->groups[i].state = state ? winrt::to_string(state.Name()) : "";
                        for (auto& s : self->slots) guarded([&] { self->refresh(s); });
                    });
                });
            });
        }
    }

    void stop() {
        for (auto& g : groups)
            if (g.token) guarded([&] { g.group.CurrentStateChanged(g.token); });
        for (auto& s : slots) {
            if (s.token) guarded([&] { element.UnregisterPropertyChangedCallback(s.dp, s.token); });
            guarded([&] { restore(s); });
        }
        groups.clear();
    }

    // Once every element has its own values back.
    void settle() {
        bool wanted = std::any_of(slots.begin(), slots.end(), [](const Slot& s) { return s.replay; });
        if (wanted && !replayStates(element)) {
            // Explorer drives this one by hand, so what it showed is the best guess.
            for (auto& s : slots)
                if (s.original.covered) guarded([&] { putForTheme(element, s.dp, s.property, s.original, s.original.shown, s.original.otherShown); });
        }
        // Some brushes follow the theme from inside. While ours was in place
        // they missed every change, and only a new change makes them look.
        if (std::any_of(slots.begin(), slots.end(), [](const Slot& s) { return s.original.value.try_as<wuxm::Brush>() || s.original.covered; }))
            inOtherTheme(element, [&] { for (auto& s : slots) dbgState("flipped", element, s.dp); });
        for (auto& s : slots) dbgState("settled", element, s.dp);
        slots.clear();
    }
};

void Styler::use(Plan plan) {
    clear();
    alive_ = std::make_shared<bool>(true);
    plan_ = std::move(plan);
    hits_.assign(plan_.rules.size(), 0);
    NodeCache cache;
    for (const auto& root : roots()) guarded([&] { walk(cache, root, 0); });
    if (onChange) guarded(onChange);
}

void Styler::clear() {
    *alive_ = false;
    flushQueued_ = false;
    pending_.clear();
    // Moved out first: putting values back can bring elements in and out.
    auto tracked = std::move(tracked_);
    tracked_.clear();
    plan_ = {};
    hits_.clear();
    for (auto& [handle, t] : tracked) t->stop();
    for (auto& [handle, t] : tracked) t->settle();
}

void Styler::walk(NodeCache& cache, const wux::DependencyObject& from, int depth) {
    if (!from || depth > kMaxTreeDepth) return;
    if (auto element = from.try_as<wux::FrameworkElement>()) consider(cache.get(element));
    int count = wuxm::VisualTreeHelper::GetChildrenCount(from);
    for (int i = 0; i < count; ++i) walk(cache, wuxm::VisualTreeHelper::GetChild(from, i), depth + 1);
}

void Styler::added(InstanceHandle handle, const wf::IInspectable& inspectable) {
    auto element = inspectable.try_as<wux::FrameworkElement>();
    if (!element) return;
    pending_.emplace_back(handle, element);
    if (flushQueued_) return;
    // Not now: XAML is in the middle of building this part of the tree, and
    // Explorer's own setup code has not run on it yet.
    auto queue = winrt::Windows::System::DispatcherQueue::GetForCurrentThread();
    flushQueued_ = queue && queue.TryEnqueue(winrt::Windows::System::DispatcherQueuePriority::High, [this, alive = alive_] {
        if (*alive) guarded([&] { flush(); });
    });
}

void Styler::removed(InstanceHandle handle) {
    std::erase_if(pending_, [&](const auto& p) { return p.first == handle; });
    auto it = tracked_.find(handle);
    if (it == tracked_.end()) return;
    auto t = std::move(it->second);
    tracked_.erase(it);
    t->stop();
}

void Styler::flush() {
    flushQueued_ = false;
    auto pending = std::move(pending_);
    pending_.clear();
    NodeCache cache;
    for (const auto& [handle, element] : pending) {
        guarded([&] {
            noteRoot(element);
            consider(cache.get(element));
        });
    }
    if (onChange) guarded(onChange);
}

void Styler::consider(const XamlNode& node) {
    InstanceHandle handle = handleOf(node.element());
    if (tracked_.contains(handle)) return;
    std::shared_ptr<Tracked> t;
    for (size_t r = 0; r < plan_.rules.size(); ++r) {
        const auto& rule = plan_.rules[r];
        auto match = std::find_if(rule.selectors.begin(), rule.selectors.end(), [&](const Selector& s) { return s.matches(node); });
        if (match == rule.selectors.end()) continue;
        ++hits_[r];
        if (!t) {
            t = std::make_shared<Tracked>();
            t->element = node.element();
        }
        t->rules.push_back(r);
        int group = -1;
        std::string groupName;
        if (const auto* owner = static_cast<const XamlNode*>(match->stateOwner(node, groupName)))
            if (auto g = findStateGroup(owner->element(), groupName)) group = t->groupIndex(g);
        for (const auto& setter : rule.setters) {
            if (!setter.state.empty() && group < 0) continue;
            if (auto dp = dependencyProperty(node.element(), setter.property))
                t->slot(setter.property, dp).options.push_back({setter.state.empty() ? -1 : group, setter.state, setter.value});
        }
    }
    if (!t) return;
    tracked_.emplace(handle, t);
    t->start();
}

void Styler::noteRoot(const wux::UIElement& element) {
    auto root = element.XamlRoot();
    if (!root || (!roots_.empty() && roots_.back() == root)) return;
    // Flyouts come and go with roots of their own; forget the empty ones.
    std::erase_if(roots_, [&](const wux::XamlRoot& r) { return r == root || !r.Content(); });
    roots_.push_back(root);
}

std::vector<wux::UIElement> Styler::roots() {
    std::vector<wux::UIElement> out;
    for (const auto& root : roots_) {
        guarded([&] {
            if (auto content = root.Content()) {
                // Content can sit below frames of its own; start at the top.
                wux::DependencyObject top = content;
                while (auto up = wuxm::VisualTreeHelper::GetParent(top)) top = up;
                out.push_back(top.as<wux::UIElement>());
            }
            for (const auto& popup : wuxm::VisualTreeHelper::GetOpenPopupsForXamlRoot(root))
                if (auto child = popup.Child()) out.push_back(child);
        });
    }
    return out;
}

std::vector<wux::FrameworkElement> Styler::elements(std::string_view label) const {
    std::vector<wux::FrameworkElement> out;
    for (const auto& [handle, t] : tracked_)
        for (size_t r : t->rules)
            if (plan_.rules[r].label == label) { out.push_back(t->element); break; }
    return out;
}

void Styler::set(const wux::FrameworkElement& element, Property property, const Value& value) {
    auto it = tracked_.find(handleOf(element));
    if (it == tracked_.end()) return;
    auto t = it->second;
    for (auto& s : t->slots) {
        if (s.property != property || s.options.empty()) continue;
        // The first option is the built-in one; a rule after it still wins.
        auto& option = s.options.front();
        if (option.value == value) return;
        option.value = value;
        if (s.current != 0) return;
        s.applied = toXaml(property, value);
        t->write(s, s.applied);
        return;
    }
}

json::Value Styler::status() const {
    auto matched = json::Value::object();
    for (size_t i = 0; i < plan_.rules.size(); ++i) matched.set(plan_.rules[i].label, hits_[i]);
    auto v = json::Value::object();
    v.set("elements", tracked_.size());
    v.set("matched", std::move(matched));
    return v;
}

}  // namespace wt
