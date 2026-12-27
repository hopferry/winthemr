// The loader's files in the data folder: the style and the crash guard notes.
#pragma once
#include <filesystem>
#include <optional>
#include <string>

namespace wt {

std::filesystem::path hookFolder();
std::optional<std::string> readFile(const std::filesystem::path& path, size_t limit);
bool writeFile(const std::filesystem::path& path, const std::string& text);

}  // namespace wt
