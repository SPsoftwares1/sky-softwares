#include "monolith/ontology.hpp"

#include <array>
#include <chrono>
#include <filesystem>
#include <iostream>
#include <stdexcept>
#include <string>

namespace {

void require(const bool condition, const char* message) {
    if (!condition) {
        throw std::runtime_error(message);
    }
}

std::filesystem::path temporary_database_path() {
    const auto ticks = std::chrono::steady_clock::now().time_since_epoch().count();
    return std::filesystem::temp_directory_path() /
        ("dk-monolith-test-" + std::to_string(ticks) + ".sqlite");
}

void test_entity_evidence_relationship_round_trip() {
    const auto path = temporary_database_path();
    {
        monolith::OntologyStore store(path);
        const auto robot = store.add_entity(
            "robot", "Cell-01", R"({"manufacturer":"example","model":"arm"})");
        const auto controller = store.add_entity(
            "controller", "PLC-01", R"({"protocol":"ethernet-ip"})");
        const auto evidence = store.add_evidence(
            "https://example.invalid/manual.pdf",
            "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef",
            1796400000,
            0.95);
        const auto edge = store.add_relationship(
            robot, controller, "controlled_by",
            R"({"interface":"cell-network"})", evidence);

        require(robot > 0 && controller > 0 && edge > 0, "inserted IDs must be positive");
        require(store.entity_count() == 2, "entity count must be two");
        require(store.find_entities().size() == 2, "unfiltered entity query must return both entities");
        require(store.find_entities("robot").size() == 1, "kind query must return one robot");
        require(store.integrity_check(), "SQLite integrity check must pass");
    }
    std::filesystem::remove(path);
    std::filesystem::remove(path.string() + "-wal");
    std::filesystem::remove(path.string() + "-shm");
}

void test_rejects_invalid_json() {
    const auto path = temporary_database_path();
    {
        monolith::OntologyStore store(path);
        bool rejected = false;
        try {
            (void)store.add_entity("robot", "Cell-02", R"(["not","an","object"])");
        } catch (const std::invalid_argument&) {
            rejected = true;
        }
        require(rejected, "array attributes must be rejected");
        require(store.entity_count() == 0, "invalid entity must not be inserted");
    }
    std::filesystem::remove(path);
}

void test_rejects_invalid_evidence_confidence() {
    const auto path = temporary_database_path();
    {
        monolith::OntologyStore store(path);
        bool rejected = false;
        try {
            (void)store.add_evidence(
                "https://example.invalid/source",
                "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef",
                1, 1.5);
        } catch (const std::invalid_argument&) {
            rejected = true;
        }
        require(rejected, "confidence outside [0,1] must be rejected");
    }
    std::filesystem::remove(path);
}

} // namespace

int main() {
    try {
        test_entity_evidence_relationship_round_trip();
        test_rejects_invalid_json();
        test_rejects_invalid_evidence_confidence();
        std::cout << "Monolith ontology smoke tests passed\n";
        return 0;
    } catch (const std::exception& error) {
        std::cerr << "Monolith ontology smoke tests failed: " << error.what() << '\n';
        return 1;
    }
}
