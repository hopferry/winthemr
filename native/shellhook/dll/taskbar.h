// What the taskbar needs beyond fixed values: islands that hug the icons, the
// clock format, and a hidden bar that lets clicks through.
#pragma once
#include <memory>
#include <vector>

#include "clock_text.h"
#include "common.h"
#include "plan.h"
#include "style.h"

namespace wt {

class Styler;

class Taskbar {
public:
    Taskbar(Styler& styler, const TaskbarStyle& style);
    ~Taskbar();
    Taskbar(const Taskbar&) = delete;
    Taskbar& operator=(const Taskbar&) = delete;

    // After elements came or went.
    void refresh();

private:
    struct Island {
        wux::FrameworkElement items{nullptr};
        winrt::event_token token;
    };
    void placeIslands();
    void placeIsland(const wux::FrameworkElement& items);
    void watchWindows();

    Styler& styler_;
    BarMode mode_;
    BarLayout layout_;
    double padding_;
    std::vector<Island> islands_;
    std::unique_ptr<ClockText> clock_;
};

}  // namespace wt
