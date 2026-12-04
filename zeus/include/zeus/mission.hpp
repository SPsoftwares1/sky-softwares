#pragma once

#include <filesystem>
#include <string>
#include <vector>

namespace zeus {

enum class Status {
    planned,
    approved,
    executed,
    tested,
    verified,
    partially_verified,
    failed,
    blocked
};

struct Evidence {
    std::string kind;
    std::string description;
    std::string source;
};

class Mission {
public:
    explicit Mission(std::string goal);

    const std::string& id() const noexcept;
    const std::string& goal() const noexcept;
    Status status() const noexcept;
    const std::vector<Evidence>& evidence() const noexcept;

    bool approve(std::string* error = nullptr);
    bool mark_executed(std::string* error = nullptr);
    bool mark_tested(std::string* error = nullptr);
    bool mark_verified(std::string* error = nullptr);
    bool mark_partially_verified(std::string* error = nullptr);
    bool fail(std::string* error = nullptr);
    bool block(std::string* error = nullptr);
    bool add_evidence(Evidence evidence, std::string* error = nullptr);

private:
    bool require(Status expected, const char* action, std::string* error);
    std::string id_;
    std::string goal_;
    Status status_{Status::planned};
    std::vector<Evidence> evidence_;
};

class JsonlLedger {
public:
    explicit JsonlLedger(std::filesystem::path path);
    bool append(const Mission& mission, const std::string& event,
                const std::string& detail, std::string* error = nullptr) const;
    const std::filesystem::path& path() const noexcept;

private:
    std::filesystem::path path_;
};

std::string to_string(Status status);
std::string json_escape(const std::string& value);

} // namespace zeus
