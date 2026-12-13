cmake_minimum_required(VERSION 3.23)

project(2025AOC)

#add_executable(2025AOC)

add_library(2025AOC)

target_sources(2025AOC
  PRIVATE
    main.cxx

  PUBLIC
    FILE_SET utilityHeaders
    TYPE HEADERS
    BASE_DIRS
      include
    FILES
      include/utility.h
)