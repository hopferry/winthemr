#include "files.h"

#include <windows.h>
#include <shlobj.h>

#include <fstream>

namespace wt {

std::filesystem::path hookFolder() {
    wchar_t custom[32768];
    DWORD length = GetEnvironmentVariableW(L"WINTHEMR_DATA", custom, static_cast<DWORD>(std::size(custom)));
    if (length && length < std::size(custom)) return std::filesystem::path(custom) / L"hook";
    PWSTR local = nullptr;
    std::filesystem::path base;
    if (SUCCEEDED(SHGetKnownFolderPath(FOLDERID_LocalAppData, 0, nullptr, &local))) base = local;
    CoTaskMemFree(local);
    return base / L"WinThemr" / L"hook";
}

std::optional<std::string> readFile(const std::filesystem::path& path, size_t limit) {
    std::ifstream file(path, std::ios::binary);
    if (!file) return {};
    std::string text(limit + 1, '\0');
    file.read(text.data(), static_cast<std::streamsize>(text.size()));
    text.resize(static_cast<size_t>(file.gcount()));
    return text;
}

bool writeFile(const std::filesystem::path& path, const std::string& text) {
    std::error_code ignored;
    std::filesystem::create_directories(path.parent_path(), ignored);
    // Written aside and moved over, so nobody ever reads half a file.
    auto temporary = path;
    temporary += L".new";
    {
        std::ofstream file(temporary, std::ios::binary | std::ios::trunc);
        file << text;
        if (!file.flush()) return false;
    }
    return MoveFileExW(temporary.c_str(), path.c_str(), MOVEFILE_REPLACE_EXISTING) != 0;
}

}  // namespace wt
