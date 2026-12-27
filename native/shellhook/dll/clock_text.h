// Shows the taskbar clock in the theme's own format, on every monitor.
#pragma once
#include <memory>
#include <string>
#include <vector>

#include "common.h"

namespace wt {

class ClockText {
public:
    // `format` may hold two lines: the time line and the date line. A single
    // line only changes the time.
    explicit ClockText(std::string format);
    ~ClockText();
    ClockText(const ClockText&) = delete;
    ClockText& operator=(const ClockText&) = delete;

    void use(const std::vector<wux::FrameworkElement>& times, const std::vector<wux::FrameworkElement>& dates);

private:
    struct Line;
    void sync(std::vector<std::shared_ptr<Line>>& lines, const std::vector<wux::FrameworkElement>& elements, const std::string& format);
    void tick();
    void schedule();

    std::string time_, date_;
    bool seconds_;
    std::vector<std::shared_ptr<Line>> times_, dates_;
    winrt::Windows::System::DispatcherQueueTimer timer_{nullptr};
    winrt::event_token token_;
};

}  // namespace wt
