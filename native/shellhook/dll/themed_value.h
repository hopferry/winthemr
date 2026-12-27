// Puts a colour back so that it keeps following dark and light mode.
//
// A {ThemeResource} set on an element is lost once anything else is written
// there, and code cannot write one. A style can hold one, though, so the two
// colours go into a small style. It lives in XAML and needs nothing from us,
// so it goes on working after the DLL is gone.
#pragma once
#include "common.h"

namespace wt {

// False if these values cannot be written that way; nothing has changed then.
bool putThemedValue(const wux::FrameworkElement& element, const wux::DependencyProperty& dp, std::string_view property, const wf::IInspectable& dark, const wf::IInspectable& light);

}  // namespace wt
