// Applies a plan to the live tree of one UI thread and can take all of it back.
//
// Every value that was there before is remembered per element, and put back
// when the element leaves the tree, when the style changes and on detach.
#pragma once
#include <xamlom.h>

#include <functional>
#include <memory>
#include <unordered_map>
#include <vector>

#include "common.h"
#include "json.h"
#include "plan.h"

namespace wt {

class XamlNode;

class Styler {
public:
    ~Styler() { clear(); }

    // Takes back the old plan and applies this one to everything on screen.
    void use(Plan plan);
    // Puts every element back and forgets the plan.
    void clear();
    // Windows went dark or light.
    void modeChanged();

    // From the tree watcher.
    void added(InstanceHandle handle, const wf::IInspectable& element);
    void removed(InstanceHandle handle);
    bool holds(InstanceHandle handle) const { return tracked_.contains(handle); }

    // Elements matched by a built-in part, for behaviour beyond plain values.
    std::vector<wux::FrameworkElement> elements(std::string_view label) const;
    // Gives one element another value for a property its rules already set.
    void set(const wux::FrameworkElement& element, Property property, const Value& value);
    // Runs after elements were matched or lost.
    std::function<void()> onChange;

    std::vector<wux::UIElement> roots();
    json::Value status() const;

private:
    struct Slot;
    struct Tracked;

    void flush();
    void consider(const XamlNode& node);
    void walk(class NodeCache& cache, const wux::DependencyObject& from, int depth);
    void noteRoot(const wux::UIElement& element);

    Plan plan_;
    std::vector<size_t> hits_;  // matches per rule since the plan was set
    std::unordered_map<InstanceHandle, std::shared_ptr<Tracked>> tracked_;
    std::vector<std::pair<InstanceHandle, wux::FrameworkElement>> pending_;
    std::vector<wux::XamlRoot> roots_;
    // Cleared with the styler, so a flush still queued then does nothing.
    std::shared_ptr<bool> alive_ = std::make_shared<bool>(true);
    bool flushQueued_ = false;
};

// Colours put back that no longer follow dark and light mode, since loading.
int fixedColors();

InstanceHandle handleOf(const wf::IInspectable& element);

}  // namespace wt
