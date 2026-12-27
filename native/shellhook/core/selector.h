// Selectors name elements of the taskbar's or Start's visual tree:
//
//   Type#Name[2][AutomationProperties.AutomationId=StartButton]@StateGroup
//
// `A > B` is a direct child, `A B` any descendant, `A, B` either one. A type
// without a namespace (`Grid`) matches that last part of any full class name.
// `*` matches every type and `:root` the top element. `@Group` names the visual
// state group that `Property@State` values of the same rule follow.
#pragma once
#include <memory>
#include <string>
#include <string_view>
#include <vector>

namespace wt {

inline constexpr size_t kMaxSelectorBytes = 2000;
inline constexpr size_t kMaxCompounds = 24;

// The view of one element that matching needs. The hook implements it over
// XAML, the tests over a plain struct.
class Node {
public:
    virtual ~Node() = default;
    virtual std::string_view type() const = 0;
    virtual std::string_view name() const = 0;
    virtual std::string_view automationId() const = 0;
    virtual int index() const = 0;  // 1-based place among its siblings
    virtual const Node* parent() const = 0;
};

struct Compound {
    std::string type;  // empty = any
    std::string name;
    std::string automationId;
    std::string stateGroup;
    int index = 0;  // 0 = any
    bool root = false;
    bool child = false;  // direct child of the compound before it
    bool matches(const Node& node) const;
};

struct Selector {
    std::vector<Compound> compounds;
    bool matches(const Node& node) const;
    // The ancestor-or-self that carries `@Group`, or null.
    const Node* stateOwner(const Node& node, std::string& group) const;
};

// Every alternative of a comma list. Empty with `error` set if any is wrong.
std::vector<Selector> parseSelectors(std::string_view text, std::string& error);

}  // namespace wt
