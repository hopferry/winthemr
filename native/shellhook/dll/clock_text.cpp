#include "clock_text.h"

#include <algorithm>
#include <chrono>

#include "clock.h"
#include "held_value.h"

namespace wt {
namespace {

std::string localeText(LCTYPE type) {
    wchar_t buffer[100];
    int n = GetLocaleInfoEx(LOCALE_NAME_USER_DEFAULT, type, buffer, static_cast<int>(std::size(buffer)));
    return n > 1 ? winrt::to_string(std::wstring_view(buffer, n - 1)) : std::string();
}

std::string names(char kind, int n) {
    // Windows counts days from Monday, we count from Sunday.
    LCTYPE day = static_cast<LCTYPE>((n + 6) % 7);
    switch (kind) {
        case 'd': return localeText(LOCALE_SABBREVDAYNAME1 + day);
        case 'D': return localeText(LOCALE_SDAYNAME1 + day);
        case 'm': return localeText(LOCALE_SABBREVMONTHNAME1 + n - 1);
        case 'M': return localeText(LOCALE_SMONTHNAME1 + n - 1);
        default: {
            auto word = localeText(n ? LOCALE_SPM : LOCALE_SAM);
            return !word.empty() ? word : n ? "PM" : "AM";
        }
    }
}

winrt::hstring now(const std::string& format) {
    SYSTEMTIME t;
    GetLocalTime(&t);
    return winrt::to_hstring(formatClock(format, {t.wYear, t.wMonth, t.wDay, t.wDayOfWeek, t.wHour, t.wMinute, t.wSecond}, names));
}

}  // namespace

struct ClockText::Line {
    std::string format;
    std::unique_ptr<HeldValue> value;
    winrt::hstring shown;

    void write(bool always = false) {
        auto text = now(format);
        if (!always && text == shown) return;
        shown = text;
        value->set(winrt::box_value(text));
    }
};

ClockText::ClockText(std::string format) {
    size_t cut = format.find('\n');
    time_ = format.substr(0, cut);
    if (cut != format.npos) date_ = format.substr(cut + 1);
    seconds_ = clockShowsSeconds(format);
}

ClockText::~ClockText() {
    if (timer_) {
        guarded([&] {
            timer_.Stop();
            timer_.Tick(token_);
        });
    }
}

void ClockText::use(const std::vector<wux::FrameworkElement>& times, const std::vector<wux::FrameworkElement>& dates) {
    sync(times_, times, time_);
    sync(dates_, dates, date_);
    if (timer_ || times_.empty()) return;
    auto queue = winrt::Windows::System::DispatcherQueue::GetForCurrentThread();
    if (!queue) return;
    timer_ = queue.CreateTimer();
    timer_.IsRepeating(false);
    token_ = timer_.Tick([this](auto&&, auto&&) { guarded([&] { tick(); }); });
    schedule();
}

void ClockText::sync(std::vector<std::shared_ptr<Line>>& lines, const std::vector<wux::FrameworkElement>& elements, const std::string& format) {
    if (format.empty()) return;
    std::erase_if(lines, [&](const std::shared_ptr<Line>& line) {
        return std::find(elements.begin(), elements.end(), line->value->element()) == elements.end();
    });
    for (const auto& element : elements) {
        if (!element.try_as<wuxc::TextBlock>()) continue;
        if (std::any_of(lines.begin(), lines.end(), [&](const auto& line) { return line->value->element() == element; })) continue;
        auto line = std::make_shared<Line>();
        std::weak_ptr<Line> weak = line;
        line->format = format;
        // Explorer writes its own text every minute.
        line->value = std::make_unique<HeldValue>(element, wuxc::TextBlock::TextProperty(), [weak] {
            if (auto l = weak.lock()) l->write(true);
        });
        lines.push_back(line);
        line->write();
    }
}

void ClockText::tick() {
    for (auto* lines : {&times_, &dates_})
        for (auto& line : *lines) guarded([&] { line->write(); });
    schedule();
}

// Sleeps until the text can change next: one wake-up per minute, or per second
// when seconds are shown.
void ClockText::schedule() {
    SYSTEMTIME t;
    GetLocalTime(&t);
    int wait = 1000 - t.wMilliseconds + (seconds_ ? 0 : (59 - t.wSecond) * 1000);
    timer_.Interval(std::chrono::milliseconds(wait + 15));
    timer_.Start();
}

}  // namespace wt
