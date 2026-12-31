#include "app_icons.h"

#include <shobjidl.h>
#include <winrt/Windows.Storage.Streams.h>
#include <winrt/Windows.UI.Xaml.Automation.Peers.h>
#include <winrt/Windows.UI.Xaml.Media.Imaging.h>

#include <algorithm>
#include <chrono>
#include <cmath>
#include <cstdlib>
#include <cstring>

#include "held_value.h"

namespace wt {
namespace {

constexpr int kMaxLooks = 6;
constexpr auto kLookEvery = std::chrono::milliseconds(700);

constexpr size_t kPictureBytes = static_cast<size_t>(kPictureSize) * kPictureSize * 4;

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

// A window without any id is only known by its process: "*PID000007c0".
std::string programOf(const std::string& app) {
    constexpr std::string_view kPrefix = "*PID";
    if (!app.starts_with(kPrefix)) return {};
    const DWORD pid = std::strtoul(app.c_str() + kPrefix.size(), nullptr, 16);
    winrt::handle process(pid ? OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, FALSE, pid) : nullptr);
    wchar_t path[1024];
    DWORD size = ARRAYSIZE(path);
    return process && QueryFullProcessImageNameW(process.get(), 0, path, &size) ? winrt::to_string(std::wstring_view(path, size)) : std::string();
}

bool startsWith(std::wstring_view text, std::wstring_view with) { return text.substr(0, with.size()) == with; }

}  // namespace

struct AppIcons::Button {
    std::unique_ptr<HeldValue> value;
    std::string key;
    App app;
    Choice choice;
    int looks = 0;
    double times = 1;  // how much larger than its place it is shown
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
                    if (b->choice.sure || b->looks >= kMaxLooks) continue;
                    ++b->looks;
                    known_.erase(b->app.id);
                    show(*b);
                    more |= !b->choice.sure && b->looks < kMaxLooks;
                }
                if (!more) timer_.Stop();
            });
        });
    }
    if (!timer_.IsEnabled()) timer_.Start();
}

// The taskbar tells screen readers which app a button is for: "Appid: MSEdge".
// Start has it on its pinned tiles, "W~MSEdge" or "P~Family!App" after "tile-";
// elsewhere it only gives the name.
AppIcons::App AppIcons::appOf(const wux::FrameworkElement& image) {
    App app;
    guarded([&] {
        wux::DependencyObject at = image;
        for (int i = 0; i < 12 && at; ++i, at = wuxm::VisualTreeHelper::GetParent(at)) {
            auto control = at.try_as<wuxc::Control>();
            if (!control) continue;
            const auto type = winrt::get_class_name(at);
            const bool task = type == L"Taskbar.TaskListButton", item = type == winrt::name_of<wuxc::GridViewItem>() || type == winrt::name_of<wuxc::ListViewItem>();
            if (!task && !item && type != winrt::name_of<wuxc::Button>()) continue;
            auto peer = wux::Automation::Peers::FrameworkElementAutomationPeer::CreatePeerForElement(control);
            if (!peer) continue;
            const auto id = peer.GetAutomationId();
            if (app.name.empty()) app.name = winrt::to_string(peer.GetName());
            const std::wstring_view text = id;
            if (startsWith(text, L"Appid: ")) app.id = winrt::to_string(text.substr(7));
            else if (startsWith(text, L"tile-") && text.find(L'~') != text.npos) app.id = winrt::to_string(text.substr(text.find(L'~') + 1));
            if (task || item || !app.id.empty()) return;
        }
    });
    return app;
}

AppIcons::Choice AppIcons::choose(const App& app) {
    if (app.id.empty() && app.name.empty()) return {};
    if (auto it = known_.find(app.id); it != known_.end() && !app.id.empty()) return it->second;
    Choice found{pack_.find(app.id), true};
    if (found.picture < 0) found.picture = pack_.find(programOf(app.id));
    if (found.picture < 0 && !app.id.empty()) found.picture = pack_.find(programBehind(app.id));
    if (found.picture < 0) found.picture = pack_.exact("name:" + app.name);
    if (found.picture < 0) found.picture = pack_.pinned(app.name);
    if (found.picture >= 0 && !pixels_[found.picture]) found.picture = -1;
    if (found.picture < 0) found = {app.id.empty() ? -1 : pack_.exact("wt:other"), false};
    if (found.picture >= 0 && !pixels_[found.picture]) found.picture = -1;
    // Without an id the name decides, and that can change.
    if (!app.id.empty()) known_[app.id] = found;
    return found;
}

wuxm::ImageSource AppIcons::picture(std::string_view key, int size) {
    const int found = pack_.exact(key);
    return found >= 0 && pixels_[found] ? source(found, std::clamp(size, 8, kPictureSize)) : nullptr;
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
        if (button.key.empty()) {
            button.app = appOf(image);
            button.choice = choose(button.app);
        } else {
            const int found = pack_.exact(button.key);
            button.choice = {found >= 0 && pixels_[found] ? found : -1, true};
        }
        if (!button.choice.sure && button.looks < kMaxLooks) lookAgain();
        draw(button);
    });
}

void AppIcons::draw(Button& button) {
    if (button.choice.picture < 0) return button.value->putBack();
    auto image = button.value->element();
    double width = image.Width();
    if (!(width > 0)) width = image.ActualWidth() > 0 ? image.ActualWidth() : 24;
    auto root = image.XamlRoot();
    double scale = (root ? root.RasterizationScale() : 1) * button.times;
    button.value->set(source(button.choice.picture, std::clamp(static_cast<int>(std::lround(width * scale)), 8, kPictureSize)));
}

void AppIcons::enlarge(const wux::FrameworkElement& image, double times) {
    // Without a width of its own the image would grow with its picture.
    if (!(image.Width() > 0)) return;
    for (auto& button : buttons_) {
        if (button->value->element() != image || button->times == times) continue;
        button->times = times;
        if (button->choice.picture >= 0) draw(*button);
        return;
    }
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
            if (onScale) onScale();
        });
    });
}

void AppIcons::use(const std::vector<Place>& places) {
    std::erase_if(buttons_, [&](const auto& b) { return std::none_of(places.begin(), places.end(), [&](const Place& p) { return p.image == b->value->element(); }); });
    for (const auto& place : places) {
        const auto& image = place.image;
        if (!image.try_as<wuxc::Image>()) continue;
        if (std::any_of(buttons_.begin(), buttons_.end(), [&](const auto& b) { return b->value->element() == image; })) continue;
        guarded([&] { watchScale(image.XamlRoot()); });
        auto button = std::make_shared<Button>();
        button->key = place.key;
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
                    auto again = weak.lock();
                    if (again && again->key.empty()) guarded([&] { if (appOf(again->value->element()) != again->app) show(*again); });
                });
        });
        buttons_.push_back(button);
        show(*button);
    }
}

json::Value AppIcons::status() const {
    auto apps = json::Value::object();
    for (const auto& b : buttons_)
        if (const auto& name = !b->key.empty() ? b->key : !b->app.id.empty() ? b->app.id : b->app.name; !name.empty()) apps.set(name, b->choice.picture >= 0);
    return apps;
}

}  // namespace wt
