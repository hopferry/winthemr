#include "held_value.h"

namespace wt {
namespace {

bool same(const wf::IInspectable& a, const wf::IInspectable& b) {
    if (a == b) return true;
    // Every read of a number or a text gives a new box around it.
    if (auto x = a.try_as<wf::IReference<double>>()) if (auto y = b.try_as<wf::IReference<double>>()) return x.Value() == y.Value();
    if (auto x = a.try_as<wf::IReference<winrt::hstring>>()) if (auto y = b.try_as<wf::IReference<winrt::hstring>>()) return x.Value() == y.Value();
    return false;
}

}  // namespace

void HeldValue::State::write(const std::function<void()>& f) {
    writing = true;
    guarded(f);
    writing = false;
}

HeldValue::HeldValue(wux::FrameworkElement element, wux::DependencyProperty property, std::function<void()> overwritten) : state_(std::make_shared<State>()) {
    state_->element = std::move(element);
    state_->property = std::move(property);
    state_->overwritten = std::move(overwritten);
    std::weak_ptr<State> weak = state_;
    token_ = state_->element.RegisterPropertyChangedCallback(state_->property, [weak](auto&&, auto&&) {
        guarded([&] {
            auto s = weak.lock();
            if (!s || s->writing) return;
            // An animation or a visual state only lies over our value; what was
            // there before us stays the one to put back.
            s->ours = s->ours && same(s->element.ReadLocalValue(s->property), s->last);
            if (s->overwritten) s->overwritten();
        });
    });
}

HeldValue::~HeldValue() {
    guarded([&] { state_->element.UnregisterPropertyChangedCallback(state_->property, token_); });
    putBack();
}

void HeldValue::set(const wf::IInspectable& value) {
    auto& s = *state_;
    if (!s.ours) {
        s.binding = nullptr;
        if (auto e = s.element.GetBindingExpression(s.property)) s.binding = e.ParentBinding();
        s.original = s.element.ReadLocalValue(s.property);
        s.ours = true;
    }
    s.last = value;
    s.write([&] { s.element.SetValue(s.property, value); });
}

void HeldValue::putBack() {
    auto& s = *state_;
    if (!s.ours) return;
    s.ours = false;
    s.write([&] {
        if (s.binding) s.element.SetBinding(s.property, s.binding);
        else if (s.original == wux::DependencyProperty::UnsetValue()) s.element.ClearValue(s.property);
        else s.element.SetValue(s.property, s.original);
    });
    s.original = s.last = nullptr;
}

}  // namespace wt
