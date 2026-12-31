#include "swell.h"

#include <algorithm>
#include <cmath>

namespace wt {
namespace {

constexpr double kReach = 90;      // how far from the pointer pictures still grow
constexpr double kEdge = 3;        // stays free above and below
constexpr double kMostAside = 8;   // text can begin this close to a picture
constexpr double kTimeToMove = 0.07;
constexpr double kDone = 0.002;    // less than a tenth of a pixel
constexpr int kNotch = 120;
constexpr int kMostNotches = 10;   // from one event, whatever a driver says

}  // namespace

double mostScale(const PictureSpot& s, double magnify) {
    // Written so that something that is not a number also ends here.
    if (!(s.width >= 8) || !(s.height >= 8) || !(s.side > 0) || !(s.floor > s.top)) return 1;
    const double aside = std::min(2 * s.side - 2, s.width + 2 * kMostAside) / s.width;
    const double tall = (s.floor - s.top - 2 * kEdge) / s.height;
    const double most = std::min({magnify, aside, tall});
    return std::max(1.0, most);
}

double wantedScale(double distance, double most) {
    const double near = 1 - std::abs(distance) / kReach;
    return near > 0 && most > 1 ? 1 + (most - 1) * near * near * (3 - 2 * near) : 1;
}

double slipOf(const PictureSpot& s, double scale) {
    return scale > 1 ? std::max(0.0, s.top + kEdge - (s.bottom - s.height * scale)) : 0;
}

double approach(double now, double wanted, double seconds) {
    const double next = now + (wanted - now) * (1 - std::exp(-std::clamp(seconds, 0.0, 0.1) / kTimeToMove));
    return std::abs(wanted - next) < kDone ? wanted : next;
}

int WheelNotches::add(int delta) {
    delta = std::clamp(delta, -kMostNotches * kNotch, kMostNotches * kNotch);
    if ((delta < 0) != (rest_ < 0)) rest_ = 0;  // turned around
    rest_ += delta;
    const int notches = rest_ / kNotch;
    rest_ -= notches * kNotch;
    return notches;
}

}  // namespace wt
