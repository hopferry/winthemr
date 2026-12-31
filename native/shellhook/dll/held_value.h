// One property of one element that we keep at a value of our own although its
// owner goes on writing it: the clock's text, an app's picture. What the owner
// wrote last is kept and put back at the end.
#pragma once
#include <functional>
#include <memory>

#include "common.h"

namespace wt {

class HeldValue {
public:
    // `overwritten` runs whenever the owner wrote something new; the value is
    // then the owner's until the next set().
    HeldValue(wux::FrameworkElement element, wux::DependencyProperty property, std::function<void()> overwritten);
    ~HeldValue();
    HeldValue(const HeldValue&) = delete;
    HeldValue& operator=(const HeldValue&) = delete;

    const wux::FrameworkElement& element() const { return state_->element; }
    void set(const wf::IInspectable& value);
    void putBack();

private:
    struct State {
        wux::FrameworkElement element{nullptr};
        wux::DependencyProperty property{nullptr};
        std::function<void()> overwritten;
        wf::IInspectable original{nullptr}, last{nullptr};
        wux::Data::Binding binding{nullptr};
        bool ours = false, writing = false;
        void write(const std::function<void()>& f);
    };
    std::shared_ptr<State> state_;
    int64_t token_ = 0;
};

}  // namespace wt
