#include "taskbar.h"

#include <commctrl.h>
#include <dwmapi.h>

#include <algorithm>
#include <cmath>
#include <limits>

namespace wt {
namespace {

constexpr UINT_PTR kSubclassId = 0x57544842;

// Explorer never paints the window below the XAML taskbar, so after a display
// change old white pixels can show through a see-through bar. Black with zero
// alpha is what GDI writes and what the compositor shows as nothing. The cause
// was found by the Windhawk taskbar styler; see THIRD_PARTY.md.
void clearSurface(HWND window) {
    RECT r;
    if (!GetWindowRect(window, &r)) return;
    if (HDC dc = GetDCEx(window, nullptr, DCX_WINDOW | DCX_CACHE)) {
        RECT all{0, 0, r.right - r.left, r.bottom - r.top};
        FillRect(dc, &all, static_cast<HBRUSH>(GetStockObject(BLACK_BRUSH)));
        ReleaseDC(window, dc);
    }
}

// Explorer's window is see-through only as long as Explorer asks for it. When it
// does not, everything around a floating bar is black. Asking for it with an
// empty blur area changes nothing else, and the stock bar fills its window
// anyway, so this is not taken back.
void keepSeeThrough(HWND window) {
    HRGN nothing = CreateRectRgn(0, 0, -1, -1);
    DWM_BLURBEHIND blur{DWM_BB_ENABLE | DWM_BB_BLURREGION, TRUE, nothing, FALSE};
    DwmEnableBlurBehindWindow(window, &blur);
    DeleteObject(nothing);
}

// An empty region hides the window and lets clicks reach what is behind it.
void hideWindow(HWND window) {
    RECT box;
    HRGN now = CreateRectRgn(0, 0, 0, 0);
    bool hidden = GetWindowRgn(window, now) != ERROR && GetRgnBox(now, &box) == NULLREGION;
    DeleteObject(now);
    if (!hidden) SetWindowRgn(window, CreateRectRgn(0, 0, 0, 0), TRUE);
}

LRESULT CALLBACK barProc(HWND window, UINT message, WPARAM wParam, LPARAM lParam, UINT_PTR, DWORD_PTR bar) {
    if (message == WM_PAINT) clearSurface(window);
    LRESULT result = DefSubclassProc(window, message, wParam, lParam);
    // Explorer resets the region when the bar moves or slides in.
    // Explorer may have let a detach through in the meantime.
    DWORD_PTR now = 0;
    if (message == WM_DWMCOMPOSITIONCHANGED || message == WM_DISPLAYCHANGE || message == WM_SETTINGCHANGE || message == WM_THEMECHANGED) {
        keepSeeThrough(window);
        clearSurface(window);
    }
    if (message == WM_NCDESTROY) RemoveWindowSubclass(window, barProc, kSubclassId);
    if (!GetWindowSubclass(window, barProc, kSubclassId, &now) || now != bar) return result;
    auto* self = reinterpret_cast<Taskbar*>(bar);
    if (self->hidden() && (message == WM_WINDOWPOSCHANGED || message == WM_SHOWWINDOW)) hideWindow(window);
    if (message == WM_SETTINGCHANGE && lParam && wcscmp(reinterpret_cast<const wchar_t*>(lParam), L"ImmersiveColorSet") == 0) guarded([&] { self->modeChanged(); });
    return result;
}

template <class F>
void eachBarWindow(F f) {
    EnumThreadWindows(GetCurrentThreadId(), [](HWND window, LPARAM p) -> BOOL {
        wchar_t name[40];
        if (GetClassNameW(window, name, 40) && (wcscmp(name, L"Shell_TrayWnd") == 0 || wcscmp(name, L"Shell_SecondaryTrayWnd") == 0))
            (*reinterpret_cast<F*>(p))(window);
        return TRUE;
    }, reinterpret_cast<LPARAM>(&f));
}

bool isUsual(HWND window) {
    RECT r;
    const UINT dpi = GetDpiForWindow(window);
    if (!dpi || !GetWindowRect(window, &r) || IsRectEmpty(&r)) return true;  // not there yet
    const double width = r.right - r.left, height = r.bottom - r.top;
    return width > height && std::abs(height * 96 / dpi - kBarHeight) <= 2;
}

bool isType(const wux::DependencyObject& o, std::wstring_view type) { return winrt::get_class_name(o) == type; }

// The tray can sit among the icons on newer builds; it has an island of its own.
bool holdsTray(const wux::DependencyObject& item) {
    if (!isType(item, L"Taskbar.TaskbarExtensionElement")) return false;
    wux::DependencyObject at = item;
    for (int i = 0; i < 3 && wuxm::VisualTreeHelper::GetChildrenCount(at) > 0; ++i) {
        at = wuxm::VisualTreeHelper::GetChild(at, 0);
        if (isType(at, L"SystemTray.SystemTrayFrame")) return true;
    }
    return false;
}

}  // namespace

bool usualBars() {
    bool usual = true;
    eachBarWindow([&](HWND window) { usual = usual && isUsual(window); });
    return usual;
}

Taskbar::Taskbar(Styler& styler, const TaskbarStyle& style, std::unique_ptr<AppIcons> icons)
    : styler_(styler), styled_(style.styled), mode_(style.styled ? style.mode : BarMode::Full), layout_(layoutBar(style)), padding_(std::max(4.0, std::min(style.radius, layout_.height / 2) / 2)), icons_(std::move(icons)) {
    if (styled_ && !style.clockFormat.empty() && mode_ != BarMode::Hidden) clock_ = std::make_unique<ClockText>(style.clockFormat);
    if (icons_) {
        glyphs_ = std::make_unique<GlyphIcons>(*icons_);
        icons_->onScale = [this] { glyphs_->draw(); };
    }
    if (style.answers()) hover_ = std::make_unique<Hover>(style.magnify, style.volumeWheel, layout_);
    watchWindows();
}

Taskbar::~Taskbar() {
    for (auto& island : islands_) guarded([&] { island.items.LayoutUpdated(island.token); });
    eachBarWindow([&](HWND window) {
        RemoveWindowSubclass(window, barProc, kSubclassId);
        if (mode_ == BarMode::Hidden) SetWindowRgn(window, nullptr, TRUE);
    });
}

void Taskbar::watchWindows() {
    if (!styled_) return;
    eachBarWindow([&](HWND window) {
        SetWindowSubclass(window, barProc, kSubclassId, reinterpret_cast<DWORD_PTR>(this));
        keepSeeThrough(window);
        clearSurface(window);
        if (hidden()) hideWindow(window);
    });
}

void Taskbar::refresh() {
    guarded([&] { watchWindows(); });  // a new monitor brings a new bar
    if (clock_) guarded([&] { clock_->use(styler_.elements("clock.time"), styler_.elements("clock.date")); });
    if (icons_) guarded([&] {
        std::vector<AppIcons::Place> places;
        for (const auto& image : styler_.elements("task.image")) places.push_back({image, ""});
        for (const auto& image : styler_.elements("widgets.image")) places.push_back({image, "wt:widgets"});
        icons_->use(places);
        glyphs_->use(styler_.elements("task.glyph"));
    });
    if (mode_ == BarMode::Islands) guarded([&] { placeIslands(); });
    if (hover_) guarded([&] { grow(); });
}

// Which pictures there are to grow: ours where we have one, Windows' otherwise.
void Taskbar::grow() {
    std::vector<Hover::Picture> pictures;
    for (const char* part : {"task.image", "widgets.image"})
        for (const auto& image : styler_.elements(part))
            pictures.push_back({image, icons_ ? [this, image](double times) { icons_->enlarge(image, times); } : std::function<void(double)>()});
    for (const auto& player : styler_.elements("task.glyph")) {
        if (auto image = glyphs_ ? glyphs_->imageFor(player) : nullptr) pictures.push_back({image, [this, image](double times) { glyphs_->enlarge(image, times); }});
        else pictures.push_back({player, {}});
    }
    hover_->use(styler_.elements("bar.root"), pictures);
}

void Taskbar::placeIslands() {
    auto lists = styler_.elements("bar.items");
    std::erase_if(islands_, [&](Island& island) {
        if (std::find(lists.begin(), lists.end(), island.items) != lists.end()) return false;
        guarded([&] { island.items.LayoutUpdated(island.token); });
        return true;
    });
    for (const auto& items : lists) {
        if (std::none_of(islands_.begin(), islands_.end(), [&](const Island& i) { return i.items == items; })) {
            auto weak = winrt::make_weak(items);
            islands_.push_back({items, items.LayoutUpdated([this, weak](auto&&, auto&&) {
                guarded([&] { if (auto list = weak.get()) placeIsland(list); });
            })});
        }
        guarded([&] { placeIsland(items); });
    }
}

// Sizes the bar's background to the icons, from the first to the last.
void Taskbar::placeIsland(const wux::FrameworkElement& items) {
    auto root = wuxm::VisualTreeHelper::GetParent(items).try_as<wux::FrameworkElement>();
    if (!root) return;
    double left = std::numeric_limits<double>::max(), right = 0, width = root.ActualWidth();
    int count = wuxm::VisualTreeHelper::GetChildrenCount(items);
    for (int i = 0; i < count; ++i) {
        auto item = wuxm::VisualTreeHelper::GetChild(items, i).try_as<wux::FrameworkElement>();
        if (!item || item.ActualWidth() < 1 || item.Visibility() != wux::Visibility::Visible) continue;
        if (isType(item, L"Taskbar.AugmentedEntryPointButton") || holdsTray(item)) continue;
        double x = item.TransformToVisual(root).TransformPoint({0, 0}).X;
        if (x < 0 || x > width) continue;  // parked for reuse, far outside
        left = std::min(left, x);
        right = std::max(right, x + item.ActualWidth());
    }
    if (right <= left) return;
    // Half pixels are enough; anything finer could keep the layout busy.
    auto round = [](double v) { return std::round(v * 2) / 2; };
    Thickness margin{round(std::max(0.0, left - padding_)), layout_.top, round(std::max(0.0, width - right - padding_)), layout_.bottom};
    for (const auto& surface : styler_.elements("bar.surface")) {
        wux::DependencyObject up = surface;
        for (int i = 0; i < 3 && up && up != root; ++i) up = wuxm::VisualTreeHelper::GetParent(up);
        if (up == root) styler_.set(surface, Property::Margin, margin);
    }
}

}  // namespace wt
