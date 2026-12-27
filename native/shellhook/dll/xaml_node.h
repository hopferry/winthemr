// Selector matching over live XAML elements.
#pragma once
#include <map>
#include <memory>

#include "common.h"
#include "selector.h"

namespace wt {

class NodeCache;

class XamlNode final : public Node {
public:
    XamlNode(NodeCache& cache, wux::FrameworkElement element);
    std::string_view type() const override { return type_; }
    std::string_view name() const override { return name_; }
    std::string_view automationId() const override;
    int index() const override;
    const Node* parent() const override;
    const wux::FrameworkElement& element() const { return element_; }

private:
    NodeCache& cache_;
    wux::FrameworkElement element_;
    std::string type_, name_;
    mutable std::string automationId_;
    mutable const Node* parent_ = nullptr;
    mutable int index_ = 0;
    mutable bool parentKnown_ = false, idKnown_ = false;
};

// Keeps nodes for the length of one pass, since siblings share their ancestors.
// It holds the elements, so it must not live longer than that.
class NodeCache {
public:
    const XamlNode& get(const wux::FrameworkElement& element);

private:
    std::map<void*, std::unique_ptr<XamlNode>> nodes_;
};

}  // namespace wt
