cmake_minimum_required(VERSION 3.16)
project(grave_scheduler LANGUAGES CXX)

set(CMAKE_CXX_STANDARD 20)
set(CMAKE_CXX_STANDARD_REQUIRED ON)
set(CMAKE_CXX_EXTENSIONS OFF)

find_package(Threads REQUIRED)
enable_testing()

add_library(grave_scheduler STATIC scheduler.cpp)
target_include_directories(grave_scheduler PUBLIC ${CMAKE_CURRENT_SOURCE_DIR})
target_link_libraries(grave_scheduler PUBLIC Threads::Threads)
target_compile_options(grave_scheduler PRIVATE -Wall -Wextra -Werror)

add_executable(grave_scheduler_tests test_scheduler.cpp)
target_link_libraries(grave_scheduler_tests PRIVATE grave_scheduler)
target_compile_options(grave_scheduler_tests PRIVATE -Wall -Wextra -Werror)
add_test(NAME grave_scheduler_tests COMMAND grave_scheduler_tests)
