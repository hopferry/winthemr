// Maps the allowed property names to the real XAML property of an element, and
// checked values to what that property takes.
#pragma once
#include "common.h"
#include "values.h"

namespace wt {

// Null when the element does not have the property.
wux::DependencyProperty dependencyProperty(const wux::FrameworkElement& element, Property property);
wf::IInspectable toXaml(Property property, const Value& value);

// Equality of two local values, by content for boxed values and solid brushes.
bool sameValue(const wf::IInspectable& a, const wf::IInspectable& b);

}  // namespace wt
