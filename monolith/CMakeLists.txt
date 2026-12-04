cmake_minimum_required(VERSION 3.20)
project(dk_monolith_ontology VERSION 0.1.0 LANGUAGES CXX)

set(CMAKE_CXX_STANDARD 23)
set(CMAKE_CXX_STANDARD_REQUIRED ON)
set(CMAKE_CXX_EXTENSIONS OFF)

find_package(SQLite3 REQUIRED)
find_package(nlohmann_json 3.11 REQUIRED)

add_library(monolith_ontology
    src/ontology.cpp
)
target_include_directories(monolith_ontology PUBLIC include)
target_link_libraries(monolith_ontology PUBLIC SQLite::SQLite3 nlohmann_json::nlohmann_json)
target_compile_options(monolith_ontology PRIVATE -Wall -Wextra -Wpedantic -Werror)

add_executable(monolith_smoke tests/ontology_test.cpp)
target_link_libraries(monolith_smoke PRIVATE monolith_ontology)
target_compile_options(monolith_smoke PRIVATE -Wall -Wextra -Wpedantic -Werror)

enable_testing()
add_test(NAME monolith_ontology_smoke COMMAND monolith_smoke)
