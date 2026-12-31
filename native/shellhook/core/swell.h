// How a picture on the taskbar grows under the pointer, and how turns of the
// wheel add up. Only numbers; dll/hover.cpp puts them on the real bar.
#pragma once

namespace wt {

// A picture at its normal size, in the bar's own coordinates.
struct PictureSpot {
    double x = 0, bottom = 0;  // the middle of its lower edge
    double width = 0, height = 0;
    double side = 0;           // from its middle to the nearer edge of its button
    double top = 0, floor = 0;  // the visible bar
};

// The largest scale at which it stays inside the bar and its own button, so it
// can never reach a neighbour or the text next to it. 1 = it cannot grow.
double mostScale(const PictureSpot& spot, double magnify);
// The scale at this distance from the pointer.
double wantedScale(double distance, double most);
// It grows upwards. How far it has to come down again to stay inside the bar.
double slipOf(const PictureSpot& spot, double scale);
// The next step towards `wanted`; reaches it exactly after a moment.
double approach(double now, double wanted, double seconds);

// Mice turn by whole notches of 120, touchpads by many small amounts.
class WheelNotches {
public:
    // Whole notches so far, up is positive. The rest is kept for later.
    int add(int delta);
    void forget() { rest_ = 0; }

private:
    int rest_ = 0;
};

}  // namespace wt
