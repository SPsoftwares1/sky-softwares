cmake_minimum_required(VERSION 3.20)
project(zeus_pce VERSION 0.1.0 LANGUAGES CXX)

set(CMAKE_CXX_STANDARD 20)
set(CMAKE_CXX_STANDARD_REQUIRED ON)
set(CMAKE_CXX_EXTENSIONS OFF)

add_library(zeus_core src/mission.cpp)
target_include_directories(zeus_core PUBLIC include)
target_compile_options(zeus_core PRIVATE -Wall -Wextra -Wpedantic)

add_executable(zeus src/main.cpp)
target_link_libraries(zeus PRIVATE zeus_core)

include(CTest)
if(BUILD_TESTING)
  add_executable(zeus_tests tests/mission_tests.cpp)
  target_link_libraries(zeus_tests PRIVATE zeus_core)
  add_test(NAME zeus_mission_state_machine COMMAND zeus_tests)
endif()
