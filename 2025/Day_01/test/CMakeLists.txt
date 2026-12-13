set(DIALER_TEST_TARGET dialer.tests)

add_executable(${DIALER_TEST_TARGET} test_dialer.cxx)

target_link_libraries(
  ${DIALER_TEST_TARGET}
  PUBLIC 
    GTest::gtest 
    GTest::gtest_main 
    GTest::gmock_main
    Dialer)

include(GoogleTest)

#gtest_discover_tests(${DIALER_TEST_TARGET})
add_test(NAME ${DIALER_TEST_TARGET} COMMAND ${DIALER_TEST_TARGET})