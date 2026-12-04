cmake_minimum_required(VERSION 3.20)
project(flecs_c2rust_validation LANGUAGES C CXX)

if(NOT DEFINED FLECS_ROOT OR NOT IS_DIRECTORY "${FLECS_ROOT}/test")
  message(FATAL_ERROR "FLECS_ROOT must point to the original Flecs v4.2.0 checkout")
endif()
if(NOT DEFINED FLECS_RUST_STATICLIB OR NOT EXISTS "${FLECS_RUST_STATICLIB}")
  message(FATAL_ERROR "FLECS_RUST_STATICLIB must point to the unmodified C2Rust static library")
endif()

enable_testing()
add_library(flecs_static STATIC IMPORTED GLOBAL)
set_target_properties(flecs_static PROPERTIES
  IMPORTED_LOCATION "${FLECS_RUST_STATICLIB}"
  INTERFACE_INCLUDE_DIRECTORIES "${FLECS_ROOT}/include"
  INTERFACE_COMPILE_DEFINITIONS "flecs_STATIC"
  INTERFACE_LINK_LIBRARIES "pthread;dl;m"
)

# Flecs test/CMakeLists.txt iterates FLECS_TARGETS and links that target.
# Do not link the original 174 C implementation units: test the Rust replacement.
set(FLECS_TARGETS flecs_static)
add_subdirectory("${FLECS_ROOT}/test" "${CMAKE_CURRENT_BINARY_DIR}/flecs-tests")
