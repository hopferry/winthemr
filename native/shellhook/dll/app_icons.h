// Shows the theme's pictures on the taskbar's app buttons. Only the picture
// changes; badges, progress and flashing are elements of their own.
#pragma once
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

    // The Image elements of all app buttons there are now.
    void use(const std::vector<wux::FrameworkElement>& images);
    json::Value status() const;

private:
    struct Button;
    struct Screen { wux::XamlRoot root{nullptr}; winrt::event_token token; double scale = 1; };

    int pictureFor(const std::string& app);
    wuxm::ImageSource source(int picture, int pixels);
    void watchScale(const wux::XamlRoot& root);
    void show(Button& button);
    void lookAgain();

    IconPack pack_;
    std::vector<uint8_t> pixels_;
    std::map<std::string, int> known_;  // app -> picture, -1 = none
    std::map<std::pair<int, int>, wuxm::ImageSource> sources_;
    std::vector<std::shared_ptr<Button>> buttons_;
    std::vector<Screen> screens_;
    wux::DispatcherTimer timer_{nullptr};
};

}  // namespace wt
