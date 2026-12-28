#include "pictures.h"

#include <windows.h>
#include <wincodec.h>
#include <wrl/client.h>

#include <algorithm>
#include <memory>

namespace wt {
namespace {

using Microsoft::WRL::ComPtr;

constexpr LONGLONG kMaxFileBytes = 16 * 1024 * 1024;
constexpr UINT kMaxSide = 4096;

struct Close { void operator()(HANDLE h) const { if (h != INVALID_HANDLE_VALUE) CloseHandle(h); } };
using Handle = std::unique_ptr<void, Close>;

std::wstring wide(const std::string& text) {
    std::wstring out(MultiByteToWideChar(CP_UTF8, 0, text.data(), static_cast<int>(text.size()), nullptr, 0), L'\0');
    MultiByteToWideChar(CP_UTF8, 0, text.data(), static_cast<int>(text.size()), out.data(), static_cast<int>(out.size()));
    return out;
}

Handle open(const std::filesystem::path& path, DWORD flags) {
    return Handle(CreateFileW(path.c_str(), flags ? 0 : GENERIC_READ, FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE, nullptr, OPEN_EXISTING, flags, nullptr));
}

// Where an open file or folder really is, with every link followed.
std::wstring finalPath(HANDLE file) {
    std::wstring path(32768, L'\0');
    path.resize(GetFinalPathNameByHandleW(file, path.data(), static_cast<DWORD>(path.size()), FILE_NAME_NORMALIZED | VOLUME_NAME_DOS));
    return path;
}

// Fits the picture into the square without stretching it.
bool decode(IWICImagingFactory* factory, HANDLE file, uint8_t* out) {
    ComPtr<IWICBitmapDecoder> decoder;
    ComPtr<IWICBitmapFrameDecode> frame;
    ComPtr<IWICFormatConverter> converter;
    ComPtr<IWICBitmapScaler> scaler;
    GUID format{};
    UINT width = 0, height = 0;
    if (FAILED(factory->CreateDecoderFromFileHandle(reinterpret_cast<ULONG_PTR>(file), nullptr, WICDecodeMetadataCacheOnDemand, &decoder)) ||
        FAILED(decoder->GetContainerFormat(&format)) || format != GUID_ContainerFormatPng || FAILED(decoder->GetFrame(0, &frame)) ||
        FAILED(frame->GetSize(&width, &height)) || !width || !height || width > kMaxSide || height > kMaxSide)
        return false;
    const double scale = static_cast<double>(kPictureSize) / std::max(width, height);
    const UINT w = std::max(1u, static_cast<UINT>(width * scale + 0.5)), h = std::max(1u, static_cast<UINT>(height * scale + 0.5));
    // Premultiplied before scaling, or transparent edges would bleed colour.
    if (FAILED(factory->CreateFormatConverter(&converter)) ||
        FAILED(converter->Initialize(frame.Get(), GUID_WICPixelFormat32bppPBGRA, WICBitmapDitherTypeNone, nullptr, 0, WICBitmapPaletteTypeCustom)) ||
        FAILED(factory->CreateBitmapScaler(&scaler)) || FAILED(scaler->Initialize(converter.Get(), w, h, WICBitmapInterpolationModeFant)))
        return false;
    const UINT stride = kPictureSize * 4, offset = (kPictureSize - h) / 2 * stride + (kPictureSize - w) / 2 * 4;
    return SUCCEEDED(scaler->CopyPixels(nullptr, stride, stride * kPictureSize - offset, out + offset));
}

}  // namespace

std::vector<uint8_t> loadPictures(const IconPack& pack, const std::filesystem::path& folder, std::vector<std::string>& warnings) {
    if (pack.empty()) return {};
    constexpr size_t kBytes = static_cast<size_t>(kPictureSize) * kPictureSize * 4;
    const size_t count = pack.pictures.size();
    std::vector<uint8_t> out(count + count * kBytes);
    ComPtr<IWICImagingFactory> factory;
    CoInitializeEx(nullptr, COINIT_MULTITHREADED);
    if (FAILED(CoCreateInstance(CLSID_WICImagingFactory, nullptr, CLSCTX_INPROC_SERVER, IID_PPV_ARGS(&factory)))) {
        warnings.push_back("Icons could not be read");
        return out;
    }
    std::wstring home = finalPath(open(folder, FILE_FLAG_BACKUP_SEMANTICS).get());
    size_t broken = 0, outside = 0;
    for (size_t i = 0; i < count; ++i) {
        std::filesystem::path path = wide(pack.pictures[i]);
        LARGE_INTEGER size{};
        Handle file = path.is_absolute() ? open(path, 0) : Handle(INVALID_HANDLE_VALUE);
        if (file.get() == INVALID_HANDLE_VALUE) { ++broken; continue; }
        std::wstring real = finalPath(file.get());
        if (home.empty() || real.size() <= home.size() + 1 || _wcsnicmp(real.c_str(), home.c_str(), home.size()) != 0 || real[home.size()] != L'\\') {
            ++outside;
            continue;
        }
        if (GetFileSizeEx(file.get(), &size) && size.QuadPart <= kMaxFileBytes && decode(factory.Get(), file.get(), out.data() + count + i * kBytes)) out[i] = 1;
        else ++broken;
    }
    if (broken) warnings.push_back(std::to_string(broken) + " icons could not be read, those apps keep their own");
    if (outside) warnings.push_back(std::to_string(outside) + " icons are outside the WinThemr folder and were ignored");
    return out;
}

}  // namespace wt
