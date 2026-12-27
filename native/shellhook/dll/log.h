// A short log for bug reports: <data folder>\logs\hook-<program>.log. It holds
// what the hook did, never window titles, file names or other personal text.
#pragma once

namespace wt {
void openLog(const wchar_t* folder);
void log(const char* format, ...);
}
