// What the taskbar needs beyond fixed values: islands that hug the icons, the
// clock format, app pictures, and a hidden bar that lets clicks through.
#pragma once
#include <memory>
#include <vector>

#include "app_icons.h"
#include "clock_text.h"
#include "common.h"
#include "glyph_icons.h"
#include "hover.h"
#include "plan.h"
#include "style.h"
#include "styler.h"

namespace wt {

// Whether the bars on all screens have the usual shape, which layouts are made for.
bool usualBars();

class Taskbar {
public:
    // `icons` may be null.
    Taskbar(Styler& styler, const TaskbarStyle& style, std::unique_ptr<AppIcons> icons);
    ~Taskbar();
    Taskbar(const Taskbar&) = delete;
    Taskbar& operator=(const Taskbar&) = delete;

    // After elements came or went.
    void refresh();
    void modeChanged() { styler_.modeChanged(); }
    bool hidden() const { return mode_ == BarMode::Hidden; }
    json::Value apps() const { return icons_ ? icons_->status() : json::Value::object(); }
    json::Value buttons() const { return glyphs_ ? glyphs_->status() : json::Value::object(); }
    json::Value hover() const { return hover_ ? hover_->status() : json::Value::object(); }

private:
    struct Island {
        wux::FrameworkElement items{nullptr};
        winrt::event_token token;
    };
    void placeIslands();
    void placeIsland(const wux::FrameworkElement& items);
    void watchWindows();
    void grow();

    Styler& styler_;
    bool styled_;
    BarMode mode_;
    BarLayout layout_;
    double padding_;
    std::vector<Island> islands_;
    std::unique_ptr<ClockText> clock_;
    std::unique_ptr<AppIcons> icons_;
    std::unique_ptr<GlyphIcons> glyphs_;  // draws with icons_, so it goes first
    std::unique_ptr<Hover> hover_;  // moves the pictures of both
};

}  // namespace wt
