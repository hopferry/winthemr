// Reads the icon pack's files for the DLL. Decoding happens here, so a broken
// picture can never harm Explorer.
#pragma once
#include <cstdint>
#include <filesystem>
#include <string>
#include <vector>

#include "icons.h"

namespace wt {

// One byte per picture (1 = usable), then the pixels of all of them. Only takes
// PNG files that really are inside `folder`.
std::vector<uint8_t> loadPictures(const IconPack& pack, const std::filesystem::path& folder, std::vector<std::string>& warnings);

}  // namespace wt
