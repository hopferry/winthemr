// Builds XAML brushes from checked values. Glass and radial brushes are drawn
// by the compositor, because XAML has no blur with a free radius.
#pragma once
#include "common.h"
#include "values.h"

namespace wt {

winrt::Windows::UI::Color toXaml(Color c);
wuxm::Brush makeBrush(const Brush& brush);

}  // namespace wt
