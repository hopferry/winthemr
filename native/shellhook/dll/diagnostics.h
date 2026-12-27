// Connects to the XAML diagnostics interface (the one Visual Studio's live
// visual tree uses) and reports elements entering and leaving the tree.
#pragma once
#include <xamlom.h>

#include <string>

#include "common.h"

namespace wt {

class Styler;

enum class Phase { Idle, Starting, Ready, Failed };

// Watches this process and feeds `styler`, which belongs to the calling thread.
void startWatching(Styler* styler);
// Stops the reports. Call on the styler's thread; `styler` is not used after.
void stopWatching();
// Blocks until no UI thread can still be inside a report. Call off the UI.
void finishWatching();

Phase watchPhase();
HRESULT watchError();
bool compositionDiagnosticsOff();

HRESULT getClassObject(REFCLSID clsid, REFIID iid, void** out);

}  // namespace wt
