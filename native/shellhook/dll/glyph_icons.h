// Start, the desktop switcher and the magnifier on the taskbar are animations,
// not pictures. Theirs is kept, but unseen, and ours goes into the empty tile
// behind it.
#pragma once
#include <memory>
#include <vector>

#include "app_icons.h"
#include "common.h"

namespace wt {

class GlyphIcons {
public:
    explicit GlyphIcons(AppIcons& icons) : icons_(icons) {}
    ~GlyphIcons();
    GlyphIcons(const GlyphIcons&) = delete;
    GlyphIcons& operator=(const GlyphIcons&) = delete;

    // The animations of all buttons there are now.
    void use(const std::vector<wux::FrameworkElement>& players);
    void draw();
    // Our picture in place of one animation; null if that is still shown.
    wux::FrameworkElement imageFor(const wux::FrameworkElement& player) const;
    // Draws one of our pictures for a larger scale, or for 1 again.
    void enlarge(const wux::FrameworkElement& image, double times);
    json::Value status() const;

private:
    struct Spot;
    void draw(Spot& spot);

    AppIcons& icons_;
    std::vector<std::shared_ptr<Spot>> spots_;
};

}  // namespace wt
