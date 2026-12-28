// Puts a colour back so that it keeps following dark and light mode.
//
// A {ThemeResource} set on an element is lost once anything else is written
// there, and code cannot write one. A style can hold one, though, so the two
// colours go into a small style, kept in the element's own resources because
// only those are told about a change of mode. All of it lives in XAML and needs
// nothing from us, so it goes on working after the DLL is gone.
#pragma once
#include <functional>

#include "common.h"

namespace wt {

// Gives an element the other theme while `f` runs. Nothing is drawn in between.
void inOtherTheme(const wux::FrameworkElement& element, const std::function<void()>& f);

// False if these values cannot be written that way, which is tried out at once;
// nothing has changed then.
bool putThemedValue(const wux::FrameworkElement& element, const wux::DependencyProperty& dp, std::string_view property, const wf::IInspectable& dark, const wf::IInspectable& light);

}  // namespace wt
