add_library(Dialer dialer.cxx)


target_sources(Dialer
  PRIVATE
    dialer.cxx
  PUBLIC
    FILE_SET dialerHeader
    TYPE HEADERS
    FILES
      dialer.hpp
)