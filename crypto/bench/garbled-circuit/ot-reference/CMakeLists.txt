cmake_minimum_required(VERSION 3.20)
project(gc_ot_reference_qualification LANGUAGES C CXX)

foreach(required LIBOTE_SOURCE LIBOTE_BUILD DEPENDENCY_ROOT DEPENDENCY_PREFIX)
  if(NOT DEFINED ${required})
    message(FATAL_ERROR "Set ${required} to the separately built pinned backend")
  endif()
endforeach()

option(GC_OT_UPSTREAM_AUDITS "Compile the selected unmodified upstream test translation units" ON)
set(BLAKE3_C_SOURCE "${CMAKE_CURRENT_SOURCE_DIR}/../../../algo/hash/vendor/blake3/c" CACHE PATH "Existing BLAKE3 C source")
add_library(fixture_blake3 STATIC
  "${BLAKE3_C_SOURCE}/blake3.c"
  "${BLAKE3_C_SOURCE}/blake3_dispatch.c"
  "${BLAKE3_C_SOURCE}/blake3_portable.c")
target_compile_definitions(fixture_blake3 PRIVATE
  BLAKE3_NO_SSE2 BLAKE3_NO_SSE41 BLAKE3_NO_AVX2 BLAKE3_NO_AVX512 BLAKE3_USE_NEON=0)
target_include_directories(fixture_blake3 PUBLIC "${BLAKE3_C_SOURCE}")

add_executable(gc_ot_probe native_probe.cpp)
target_compile_features(gc_ot_probe PRIVATE cxx_std_20)
target_include_directories(gc_ot_probe PRIVATE
  "${LIBOTE_BUILD}" "${LIBOTE_SOURCE}"
  "${LIBOTE_BUILD}/cryptoTools" "${LIBOTE_SOURCE}/cryptoTools"
  "${LIBOTE_BUILD}/coproto" "${DEPENDENCY_ROOT}/coproto"
  "${LIBOTE_BUILD}/macoro" "${DEPENDENCY_ROOT}/macoro"
  "${DEPENDENCY_PREFIX}/include")
if(GC_OT_UPSTREAM_AUDITS)
  target_compile_definitions(gc_ot_probe PRIVATE GC_OT_UPSTREAM_AUDITS)
  target_sources(gc_ot_probe PRIVATE
    "${LIBOTE_SOURCE}/libOTe_Tests/BaseOT_Tests.cpp"
    "${LIBOTE_SOURCE}/libOTe_Tests/OT_Tests.cpp"
    "${LIBOTE_SOURCE}/libOTe_Tests/SoftSpoken_Tests.cpp")
endif()
target_link_libraries(gc_ot_probe PRIVATE
  "${LIBOTE_BUILD}/libOTe/liblibOTe.a"
  "${LIBOTE_BUILD}/cryptoTools/cryptoTools/libcryptoTools.a"
  "${LIBOTE_BUILD}/coproto/coproto/libcoproto.a"
  "${LIBOTE_BUILD}/macoro/macoro/libmacoro.a"
  fixture_blake3)
if(NOT CMAKE_CROSSCOMPILING)
  find_package(Threads REQUIRED)
  target_link_libraries(gc_ot_probe PRIVATE Threads::Threads)
endif()
