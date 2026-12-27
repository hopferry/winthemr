// Turns a style into rules on the visual tree. All element names the hook knows
// live in one table (plan.cpp) with the Windows builds they belong to.
#pragma once
#include <string>
#include <vector>

#include "selector.h"
#include "style.h"

namespace wt {

struct Setter {
    Property property{};
    std::string state;  // visual state this value is for, empty = always
    Value value;
};

struct Rule {
    std::string label;  // shown in `status` next to the number of matches
    std::vector<Selector> selectors;
    std::vector<Setter> setters;
};

struct Plan {
    std::vector<Rule> rules;
    std::vector<std::string> warnings;
};

Plan planTaskbar(const TaskbarStyle& style, int build);
Plan planStart(const StartStyle& style, int build);

// Selector text for a part the hook also uses outside of rules.
std::string partSelector(std::string_view part, int build);

}  // namespace wt
