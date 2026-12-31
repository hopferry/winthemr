cmake_minimum_required(VERSION 3.25)
project(winthemr_shellhook CXX)

set(CMAKE_CXX_STANDARD 20)
set(CMAKE_CXX_STANDARD_REQUIRED ON)
set(CMAKE_CXX_EXTENSIONS OFF)

if(MSVC)
    # Static runtime: Explorer and Start should not have to load anything else.
    set(CMAKE_MSVC_RUNTIME_LIBRARY "MultiThreaded$<$<CONFIG:Debug>:Debug>")
    add_compile_options(/W4 /permissive- /utf-8 /EHsc /guard:cf /Zi /MP)
    add_compile_definitions(UNICODE _UNICODE NOMINMAX WIN32_LEAN_AND_MEAN _WIN32_WINNT=0x0A00 WINVER=0x0A00)
    add_link_options(/guard:cf /DYNAMICBASE /NXCOMPAT /DEBUG:FULL /OPT:REF /OPT:ICF /INCREMENTAL:NO)
endif()

# The portable part: parsing, selectors, plan, clock, crash guard.
add_library(shellhook_core STATIC
    core/clock.cpp core/guard.cpp core/icons.cpp core/json.cpp core/plan.cpp core/selector.cpp core/style.cpp core/swell.cpp core/values.cpp)
target_include_directories(shellhook_core PUBLIC core)

add_executable(shellhook_tests tests/tests.cpp)
target_link_libraries(shellhook_tests PRIVATE shellhook_core)
enable_testing()
add_test(NAME shellhook_tests COMMAND shellhook_tests)

if(WIN32)
    add_library(winthemr_shell SHARED
        dll/app_icons.cpp dll/brushes.cpp dll/clock_text.cpp dll/diagnostics.cpp dll/dllmain.cpp dll/glyph_icons.cpp dll/held_value.cpp dll/host.cpp dll/hover.cpp dll/import_patch.cpp dll/log.cpp dll/properties.cpp
        dll/styler.cpp dll/taskbar.cpp dll/themed_value.cpp dll/tree.cpp dll/xaml_node.cpp dll/winthemr_shell.def)
    target_include_directories(winthemr_shell PRIVATE . dll)
    target_precompile_headers(winthemr_shell PRIVATE dll/common.h)
    set_source_files_properties(dll/dllmain.cpp dll/import_patch.cpp dll/log.cpp PROPERTIES SKIP_PRECOMPILE_HEADERS ON)
    target_link_libraries(winthemr_shell PRIVATE shellhook_core windowsapp d2d1 dxguid user32 gdi32 dwmapi advapi32 comctl32 shell32 ole32)

    add_executable(winthemr-hook loader/files.cpp loader/main.cpp loader/pictures.cpp loader/target.cpp)
    target_include_directories(winthemr-hook PRIVATE . loader)
    target_link_libraries(winthemr-hook PRIVATE shellhook_core user32 advapi32 shell32 ole32 windowscodecs)
endif()
