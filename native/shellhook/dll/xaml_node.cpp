#include "xaml_node.h"

namespace wt {

XamlNode::XamlNode(NodeCache& cache, wux::FrameworkElement element)
    : cache_(cache), element_(std::move(element)), type_(winrt::to_string(winrt::get_class_name(element_))), name_(winrt::to_string(element_.Name())) {}

std::string_view XamlNode::automationId() const {
    if (!idKnown_) {
        idKnown_ = true;
        automationId_ = winrt::to_string(wux::Automation::AutomationProperties::GetAutomationId(element_));
    }
    return automationId_;
}

int XamlNode::index() const {
    if (!index_) {
        index_ = -1;
        if (auto parent = wuxm::VisualTreeHelper::GetParent(element_)) {
            int count = wuxm::VisualTreeHelper::GetChildrenCount(parent);
            for (int i = 0; i < count; ++i) {
                if (wuxm::VisualTreeHelper::GetChild(parent, i) == element_) {
                    index_ = i + 1;
                    break;
                }
            }
        }
    }
    return index_;
}

const Node* XamlNode::parent() const {
    if (!parentKnown_) {
        parentKnown_ = true;
        if (auto parent = wuxm::VisualTreeHelper::GetParent(element_).try_as<wux::FrameworkElement>()) parent_ = &cache_.get(parent);
    }
    return parent_;
}

const XamlNode& NodeCache::get(const wux::FrameworkElement& element) {
    auto& slot = nodes_[winrt::get_abi(element)];
    if (!slot) slot = std::make_unique<XamlNode>(*this, element);
    return *slot;
}

}  // namespace wt
