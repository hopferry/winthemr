// Clock formats such as "HH:mm" or "ddd d MMM", in the notation of Windows and
// .NET. A line break splits the text into the time line and the date line.
#pragma once
#include <functional>
#include <string>
#include <string_view>

namespace wt {

struct ClockTime {
    int year = 2000, month = 1, day = 1, weekday = 0;  // weekday 0 = Sunday
    int hour = 0, minute = 0, second = 0;
};

// Localised words. `kind`: 'd' short day, 'D' day, 'm' short month, 'M' month,
// 't' AM/PM; `n` is the weekday, the month (1..12) or 0/1 for AM/PM.
using ClockNames = std::function<std::string(char kind, int n)>;

std::string formatClock(std::string_view format, const ClockTime& time, const ClockNames& names);
bool clockShowsSeconds(std::string_view format);

}  // namespace wt
