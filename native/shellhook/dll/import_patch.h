// XAML's diagnostics also start a composition tracker that is not thread safe
// and can corrupt memory in a process with several UI threads, like Explorer.
// XAML skips it when HKLM\Software\Microsoft\XAML\Debug\DisableCompositionDiag
// is 1. Rather than write that machine-wide, we answer this one question
// ourselves: while an object of this class lives, the registry imports of
// Windows.UI.Xaml.dll (nothing else) go through us, and only our own thread's
// question about that value gets a different answer.
//
// The finding is from the Windhawk taskbar styler; see THIRD_PARTY.md.
#pragma once

namespace wt {

class CompositionDiagnosticsOff {
public:
    CompositionDiagnosticsOff();
    ~CompositionDiagnosticsOff();
    CompositionDiagnosticsOff(const CompositionDiagnosticsOff&) = delete;
    CompositionDiagnosticsOff& operator=(const CompositionDiagnosticsOff&) = delete;
    bool used() const;  // whether XAML got our answer, now or on an earlier attach
};

}  // namespace wt
