#include "tree.h"

#include <cmath>

namespace wt {
namespace {

constexpr size_t kMaxNodes = 6000;
constexpr int kMaxDepth = 60;

json::Value describe(const wux::DependencyObject& object, const wux::UIElement& root, size_t& budget, int depth) {
    auto v = json::Value::object();
    v.set("type", winrt::to_string(winrt::get_class_name(object)));
    if (auto e = object.try_as<wux::FrameworkElement>()) {
        guarded([&] {
            if (!e.Name().empty()) v.set("name", winrt::to_string(e.Name()));
            auto id = wux::Automation::AutomationProperties::GetAutomationId(e);
            // Pinned items put the path of the program here.
            std::wstring_view text = id;
            if (!text.empty() && text.size() <= 40 && text.find_first_of(L"\\/:!") == text.npos) v.set("id", winrt::to_string(id));
            if (e.Visibility() != wux::Visibility::Visible) v.set("hidden", true);
            auto at = e.TransformToVisual(root).TransformPoint({0, 0});
            auto box = json::Value::array();
            for (double n : {double{at.X}, double{at.Y}, e.ActualWidth(), e.ActualHeight()}) box.push(std::round(n * 10) / 10);
            v.set("box", std::move(box));
            auto groups = json::Value::object();
            for (const auto& g : wux::VisualStateManager::GetVisualStateGroups(e))
                groups.set(winrt::to_string(g.Name()), g.CurrentState() ? winrt::to_string(g.CurrentState().Name()) : "");
            if (!groups.members().empty()) v.set("states", std::move(groups));
        });
    }
    int count = depth < kMaxDepth ? wuxm::VisualTreeHelper::GetChildrenCount(object) : 0;
    auto children = json::Value::array();
    for (int i = 0; i < count && budget > 0; ++i) {
        --budget;
        children.push(describe(wuxm::VisualTreeHelper::GetChild(object, i), root, budget, depth + 1));
    }
    if (!children.items().empty()) v.set("children", std::move(children));
    return v;
}

}  // namespace

json::Value describeTree(const std::vector<wux::UIElement>& roots) {
    auto out = json::Value::array();
    size_t budget = kMaxNodes;
    for (const auto& root : roots) guarded([&] { out.push(describe(root, root, budget, 0)); });
    return out;
}

}  // namespace wt
