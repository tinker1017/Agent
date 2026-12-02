cmake_minimum_required(VERSION 3.22)
project(RehabDesktop LANGUAGES CXX)

find_package(Qt6 6.2 REQUIRED COMPONENTS Quick)
find_program(CARGO_EXECUTABLE cargo REQUIRED)

add_executable(rehab-desktop main.cpp)
target_compile_features(rehab-desktop PRIVATE cxx_std_17)
target_link_libraries(rehab-desktop PRIVATE Qt6::Quick)
target_include_directories(rehab-desktop PRIVATE ../crates/rehab-ffi/include)
qt_add_resources(rehab-desktop qml PREFIX "/" FILES Main.qml)
if(MSVC)
    target_compile_options(rehab-desktop PRIVATE /utf-8)
endif()

# The native Cargo and Qt kits must have the same architecture.
set(ffi_name "${CMAKE_SHARED_LIBRARY_PREFIX}rehab_ffi${CMAKE_SHARED_LIBRARY_SUFFIX}")
set(cargo_out "${CMAKE_CURRENT_BINARY_DIR}/cargo")
set(bin_dir "${CMAKE_CURRENT_BINARY_DIR}/bin/$<CONFIG>")
set_target_properties(rehab-desktop PROPERTIES RUNTIME_OUTPUT_DIRECTORY "${bin_dir}")
target_compile_definitions(rehab-desktop PRIVATE REHAB_LIBRARY_NAME="${ffi_name}")
add_custom_target(build-rust-ffi
    COMMAND "${CARGO_EXECUTABLE}" build --release --locked --offline -p rehab-ffi --target-dir "${cargo_out}"
    COMMAND "${CMAKE_COMMAND}" -E make_directory "${bin_dir}"
    COMMAND "${CMAKE_COMMAND}" -E copy_if_different "${cargo_out}/release/${ffi_name}" "${bin_dir}/${ffi_name}"
    WORKING_DIRECTORY "${CMAKE_CURRENT_SOURCE_DIR}/.."
    VERBATIM
)
add_dependencies(rehab-desktop build-rust-ffi)

enable_testing()
add_test(NAME qt-rust-sources
    COMMAND rehab-desktop --check --sources "${CMAKE_CURRENT_SOURCE_DIR}/../examples/sources")
set_tests_properties(qt-rust-sources PROPERTIES
    ENVIRONMENT "QT_QPA_PLATFORM=offscreen;QT_QUICK_BACKEND=software;QT_FORCE_STDERR_LOGGING=1"
    PASS_REGULAR_EXPRESSION "markdown=1 html=1")
