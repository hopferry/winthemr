// The DLL's life inside one process: a hidden message-only window on the XAML
// thread takes commands from the loader.
#pragma once
#include "common.h"

namespace wt {

// Creates the host window on the calling thread unless there is one already.
void wakeHost();
// Explorer is closing in an orderly way: this was not a crash.
void processEnding();

}  // namespace wt
