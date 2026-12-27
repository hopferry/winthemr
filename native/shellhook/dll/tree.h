// Lists the live tree as JSON, to find selectors and to adapt to new builds.
// It never includes text shown on screen.
#pragma once
#include "common.h"
#include "json.h"

namespace wt {
json::Value describeTree(const std::vector<wux::UIElement>& roots);
}
