// A taskbar that answers the pointer: pictures grow near it, and the wheel
// turns the volume. Draws only while something moves, and puts every picture
// back as soon as it is at its normal size again.
#pragma once
#include <functional>
#include <memory>
#include <vector>

#include "common.h"
#include "json.h"
#include "plan.h"

namespace wt {

class Hover {
public:
    struct Picture {
        wux::FrameworkElement element{nullptr};
        // Draws it for this scale, so that it is sharp. May be empty.
        std::function<void(double)> sharpen;
    };

    Hover(double magnify, bool volume, const BarLayout& layout);
    ~Hover();
    Hover(const Hover&) = delete;
    Hover& operator=(const Hover&) = delete;

    // The bars of all screens there are now, and the pictures on them.
    void use(const std::vector<wux::FrameworkElement>& bars, const std::vector<Picture>& pictures);
    json::Value status() const;

private:
    struct State;
    // Handlers only hold it weakly, so a late event finds nothing.
    std::shared_ptr<State> state_;
};

}  // namespace wt
