#include "held_value.h"

namespace wt {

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
            s->ours = false;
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
    s.original = nullptr;
}

}  // namespace wt
