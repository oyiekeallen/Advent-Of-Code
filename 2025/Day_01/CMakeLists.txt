cmake_minimum_required(VERSION 3.23)

project(Day_01 VERSION 0.0.1)

add_executable(Day_01 main.cxx)

target_link_libraries(Day_01 
  PRIVATE Dialer )

enable_testing() # enabled test discovery

include(FetchContent)
FetchContent_Declare(
  googletest
  URL https://github.com/google/googletest/archive/refs/tags/v1.17.0.zip
)

# For Windows: Prevent overriding the parent project's compiler/linker settings
set(gtest_force_shared_crt ON CACHE BOOL "" FORCE)
FetchContent_MakeAvailable(googletest)

add_subdirectory(src)
add_subdirectory(test)
