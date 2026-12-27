#include "clock.h"

#include <cstdio>

namespace wt {
namespace {

// Calls `run(letter, count)` for each run of a format letter and `literal(c)`
// for everything else. Quotes and backslash protect literal text.
template <class Run, class Literal>
void scan(std::string_view f, Run run, Literal literal) {
    for (size_t i = 0; i < f.size();) {
        char c = f[i];
        if (c == '\'' || c == '"') {
            size_t end = f.find(c, i + 1);
            if (end == f.npos) end = f.size();
            for (size_t k = i + 1; k < end; ++k) literal(f[k]);
            i = end + 1;
        } else if (c == '\\' && i + 1 < f.size()) {
            literal(f[i + 1]);
            i += 2;
        } else if (std::string_view("HhmstdMy").find(c) != std::string_view::npos) {
            size_t n = 1;
            while (i + n < f.size() && f[i + n] == c) ++n;
            run(c, static_cast<int>(n));
            i += n;
        } else {
            literal(c);
            ++i;
        }
    }
}

}  // namespace

std::string formatClock(std::string_view format, const ClockTime& t, const ClockNames& names) {
    std::string out;
    auto num = [&](int v, int width) {
        char buffer[16];
        std::snprintf(buffer, sizeof buffer, "%0*d", width, v);
        out += buffer;
    };
    int h12 = t.hour % 12 == 0 ? 12 : t.hour % 12;
    scan(format, [&](char c, int n) {
        int two = n >= 2 ? 2 : 1;
        switch (c) {
            case 'H': num(t.hour, two); break;
            case 'h': num(h12, two); break;
            case 'm': num(t.minute, two); break;
            case 's': num(t.second, two); break;
            case 't': {
                std::string word = names('t', t.hour >= 12);
                out += n == 1 ? word.substr(0, 1) : word;
                break;
            }
            case 'd': if (n >= 3) out += names(n == 3 ? 'd' : 'D', t.weekday); else num(t.day, two); break;
            case 'M': if (n >= 3) out += names(n == 3 ? 'm' : 'M', t.month); else num(t.month, two); break;
            case 'y': if (n <= 2) num(t.year % 100, two); else num(t.year, 4); break;
        }
    }, [&](char c) { out += c; });
    return out;
}

bool clockShowsSeconds(std::string_view format) {
    bool seconds = false;
    scan(format, [&](char c, int) { seconds |= c == 's'; }, [](char) {});
    return seconds;
}

}  // namespace wt
