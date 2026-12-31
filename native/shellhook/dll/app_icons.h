// Shows the theme's pictures on the app buttons of the taskbar and of Start.
// Only the picture changes; badges, progress and flashing are elements of
// their own.
#pragma once
#include <functional>
#include <map>
#include <memory>
#include <vector>

#include "common.h"
#include "icons.h"
#include "json.h"

namespace wt {

class AppIcons {
public:
    // `pixels` is laid out by the loader's loadPictures. Throws if it does not fit.
    AppIcons(IconPack pack, std::vector<uint8_t> pixels);
    ~AppIcons();
    AppIcons(const AppIcons&) = delete;
    AppIcons& operator=(const AppIcons&) = delete;

    struct Place {
        wux::FrameworkElement image{nullptr};
        std::string key;  // always this picture; empty = whatever app it is
    };
    // The Image elements of all buttons there are now.
    void use(const std::vector<Place>& places);
    // One picture at a size in screen pixels; null if the pack has none.
    wuxm::ImageSource picture(std::string_view key, int size);
    // Draws the picture of one button for a larger scale, or for 1 again.
    void enlarge(const wux::FrameworkElement& image, double times);
    json::Value status() const;

    std::function<void()> onScale;  // a screen has another scale now

private:
    struct Button;
    struct App { std::string id, name; bool operator==(const App&) const = default; };
    // `sure`: another look would not find a better one.
    struct Choice { int picture = -1; bool sure = false; };
    struct Screen { wux::XamlRoot root{nullptr}; winrt::event_token token; double scale = 1; };

    static App appOf(const wux::FrameworkElement& image);
    Choice choose(const App& app);
    wuxm::ImageSource source(int picture, int pixels);
    void watchScale(const wux::XamlRoot& root);
    void show(Button& button);
    void draw(Button& button);
    void lookAgain();

    IconPack pack_;
    std::vector<uint8_t> pixels_;
    std::map<std::string, Choice> known_;  // by id
    std::map<std::pair<int, int>, wuxm::ImageSource> sources_;
    std::vector<std::shared_ptr<Button>> buttons_;
    std::vector<Screen> screens_;
    wux::DispatcherTimer timer_{nullptr};
};

}  // namespace wt
