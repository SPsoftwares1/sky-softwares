#pragma once

#include <cstdint>
#include <filesystem>
#include <optional>
#include <string>
#include <vector>

struct sqlite3;

namespace monolith {

struct Entity {
    std::int64_t id{};
    std::string kind;
    std::string name;
    std::string attributes_json;
};

struct Evidence {
    std::int64_t id{};
    std::string source_uri;
    std::string sha256;
    std::uint64_t captured_at{};
    double confidence{};
};

class OntologyStore final {
public:
    explicit OntologyStore(const std::filesystem::path& database_path);
    ~OntologyStore();

    OntologyStore(const OntologyStore&) = delete;
    OntologyStore& operator=(const OntologyStore&) = delete;
    OntologyStore(OntologyStore&&) = delete;
    OntologyStore& operator=(OntologyStore&&) = delete;

    [[nodiscard]] std::int64_t add_entity(
        const std::string& kind,
        const std::string& name,
        const std::string& attributes_json = "{}");

    [[nodiscard]] std::int64_t add_evidence(
        const std::string& source_uri,
        const std::string& sha256,
        std::uint64_t captured_at,
        double confidence);

    [[nodiscard]] std::int64_t add_relationship(
        std::int64_t subject_id,
        std::int64_t object_id,
        const std::string& predicate,
        const std::string& properties_json = "{}",
        std::optional<std::int64_t> evidence_id = std::nullopt);

    [[nodiscard]] std::vector<Entity> find_entities(
        std::optional<std::string> kind = std::nullopt);

    [[nodiscard]] std::uint64_t entity_count();
    [[nodiscard]] bool integrity_check();

private:
    sqlite3* db_{nullptr};
    void initialize_schema();
};

} // namespace monolith
