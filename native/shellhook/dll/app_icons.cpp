#include "app_icons.h"

#include <shobjidl.h>
#include <winrt/Windows.Storage.Streams.h>
#include <winrt/Windows.UI.Xaml.Automation.Peers.h>
#include <winrt/Windows.UI.Xaml.Media.Imaging.h>

#include <algorithm>
#include <chrono>
#include <cmath>
#include <cstring>

#include "held_value.h"

namespace wt {
namespace {

constexpr int kMaxLooks = 6;
constexpr auto kLookEvery = std::chrono::milliseconds(700);

constexpr size_t kPictureBytes = static_cast<size_t>(kPictureSize) * kPictureSize * 4;

// The taskbar tells screen readers which app a button is for: "Appid: MSEdge".
std::string appOf(const wux::FrameworkElement& image) {
    std::string app;
    guarded([&] {
        wux::DependencyObject at = image;
        for (int i = 0; i < 6 && at && winrt::get_class_name(at) != L"Taskbar.TaskListButton"; ++i) at = wuxm::VisualTreeHelper::GetParent(at);
        auto button = at.try_as<wux::UIElement>();
        if (!button) return;
        auto peer = wux::Automation::Peers::FrameworkElementAutomationPeer::CreatePeerForElement(button);
        if (!peer) return;
        std::string id = winrt::to_string(peer.GetAutomationId());
        constexpr std::string_view kPrefix = "Appid: ";
        if (id.starts_with(kPrefix)) app = id.substr(kPrefix.size());
    });
    return app;
}

// Programs without an id of their own get a made-up one from their shortcut,
// which still knows the program.
std::string programBehind(const std::string& app) {
    std::string program;
    guarded([&] {
        winrt::com_ptr<IShellItem2> item;
        auto path = L"shell:AppsFolder\\" + winrt::to_hstring(app);
        if (FAILED(SHCreateItemFromParsingName(path.c_str(), nullptr, IID_PPV_ARGS(item.put())))) return;
        static constexpr PROPERTYKEY kLinkTarget{{0xb9b4b3fc, 0x2b51, 0x4a42, {0xb5, 0xd8, 0x32, 0x41, 0x46, 0xaf, 0xcf, 0x25}}, 2};
        PWSTR target = nullptr;
        if (SUCCEEDED(item->GetString(kLinkTarget, &target))) program = winrt::to_string(target);
        CoTaskMemFree(target);
    });
    return program;
}

}  // namespace

struct AppIcons::Button {
    std::unique_ptr<HeldValue> value;
    std::string app;
    int picture = -1;
    int looks = 0;
};

AppIcons::AppIcons(IconPack pack, std::vector<uint8_t> pixels) : pack_(std::move(pack)), pixels_(std::move(pixels)) {
    if (pixels_.size() != pack_.pictures.size() * (1 + kPictureBytes)) throw winrt::hresult_invalid_argument();
}

AppIcons::~AppIcons() {
    if (timer_) guarded([&] { timer_.Stop(); });
    for (auto& s : screens_) guarded([&] { s.root.Changed(s.token); });
}

// A new button can be there before Windows knows which program is behind its
// id, so buttons without a picture get a few more looks.
void AppIcons::lookAgain() {
    if (!timer_) {
        timer_ = wux::DispatcherTimer();
        timer_.Interval(kLookEvery);
        timer_.Tick([this](auto&&, auto&&) {
            guarded([&] {
                bool more = false;
                for (auto& b : buttons_) {
                    if (b->picture >= 0 || b->looks >= kMaxLooks) continue;
                    ++b->looks;
                    known_.erase(b->app);
                    show(*b);
                    more |= b->picture < 0 && b->looks < kMaxLooks;
                }
                if (!more) timer_.Stop();
            });
        });
    }
    if (!timer_.IsEnabled()) timer_.Start();
}

int AppIcons::pictureFor(const std::string& app) {
    if (app.empty()) return -1;
    if (auto it = known_.find(app); it != known_.end()) return it->second;
    int picture = pack_.find(app);
    if (picture < 0) picture = pack_.find(programBehind(app));
    if (picture >= 0 && !pixels_[picture]) picture = -1;
    return known_[app] = picture;
}

// Drawn at the exact number of screen pixels, so nothing is scaled twice.
wuxm::ImageSource AppIcons::source(int picture, int size) {
    if (auto it = sources_.find({picture, size}); it != sources_.end()) return it->second;
    auto scaled = scalePicture(pixels_.data() + pack_.pictures.size() + picture * kPictureBytes, kPictureSize, size);
    wuxm::Imaging::WriteableBitmap bitmap(size, size);
    auto buffer = bitmap.PixelBuffer();
    if (buffer.Length() != scaled.size()) throw winrt::hresult_error(E_UNEXPECTED);
    std::memcpy(buffer.data(), scaled.data(), scaled.size());
    bitmap.Invalidate();
    return sources_.emplace(std::pair(picture, size), bitmap).first->second;
}

void AppIcons::show(Button& button) {
    guarded([&] {
        auto image = button.value->element();
        button.app = appOf(image);
        button.picture = pictureFor(button.app);
        if (button.picture < 0) {
            if (button.looks < kMaxLooks) lookAgain();
            return button.value->putBack();
        }
        double width = image.Width();
        if (!(width > 0)) width = image.ActualWidth() > 0 ? image.ActualWidth() : 24;
        auto root = image.XamlRoot();
        double scale = root ? root.RasterizationScale() : 1;
        button.value->set(source(button.picture, std::clamp(static_cast<int>(std::lround(width * scale)), 8, kPictureSize)));
    });
}

void AppIcons::watchScale(const wux::XamlRoot& root) {
    if (!root || std::any_of(screens_.begin(), screens_.end(), [&](const Screen& s) { return s.root == root; })) return;
    size_t index = screens_.size();
    screens_.push_back({root, {}, root.RasterizationScale()});
    screens_[index].token = root.Changed([this, index](const wux::XamlRoot& sender, auto&&) {
        guarded([&] {
            // Also reports every change of size.
            double scale = sender.RasterizationScale();
            if (scale == screens_[index].scale) return;
            screens_[index].scale = scale;
            sources_.clear();
            for (auto& button : buttons_) show(*button);
        });
    });
}

void AppIcons::use(const std::vector<wux::FrameworkElement>& images) {
    std::erase_if(buttons_, [&](const auto& b) { return std::find(images.begin(), images.end(), b->value->element()) == images.end(); });
    for (const auto& image : images) {
        if (!image.try_as<wuxc::Image>()) continue;
        if (std::any_of(buttons_.begin(), buttons_.end(), [&](const auto& b) { return b->value->element() == image; })) continue;
        guarded([&] { watchScale(image.XamlRoot()); });
        auto button = std::make_shared<Button>();
        std::weak_ptr<Button> weak = button;
        button->value = std::make_unique<HeldValue>(image, wuxc::Image::SourceProperty(), [this, weak] {
            auto b = weak.lock();
            if (!b) return;
            b->looks = 0;
            show(*b);
            // The taskbar reuses its buttons. If it sets the picture before it
            // says which app this is now, the second look gets it right.
            if (auto queue = winrt::Windows::System::DispatcherQueue::GetForCurrentThread())
                queue.TryEnqueue(winrt::Windows::System::DispatcherQueuePriority::Low, [this, weak] {
                    if (auto again = weak.lock()) guarded([&] { if (appOf(again->value->element()) != again->app) show(*again); });
                });
        });
        buttons_.push_back(button);
        show(*button);
    }
}

json::Value AppIcons::status() const {
    auto apps = json::Value::object();
    for (const auto& b : buttons_)
        if (!b->app.empty()) apps.set(b->app, b->picture >= 0);
    return apps;
}

}  // namespace wt
