#include "zeus/mission.hpp"

#include <chrono>
#include <fstream>
#include <sstream>
#include <utility>

namespace zeus {
namespace {
std::string make_id() {
    const auto ticks = std::chrono::high_resolution_clock::now().time_since_epoch().count();
    return "zeus-" + std::to_string(ticks);
}
}

Mission::Mission(std::string goal) : id_(make_id()), goal_(std::move(goal)) {}
const std::string& Mission::id() const noexcept { return id_; }
const std::string& Mission::goal() const noexcept { return goal_; }
Status Mission::status() const noexcept { return status_; }
const std::vector<Evidence>& Mission::evidence() const noexcept { return evidence_; }

bool Mission::require(Status expected, const char* action, std::string* error) {
    if (status_ == expected) return true;
    if (error) *error = std::string("cannot ") + action + " while mission is " + to_string(status_);
    return false;
}

bool Mission::approve(std::string* error) {
    if (!require(Status::planned, "approve", error)) return false;
    status_ = Status::approved;
    return true;
}
bool Mission::mark_executed(std::string* error) {
    if (!require(Status::approved, "mark executed", error)) return false;
    status_ = Status::executed;
    return true;
}
bool Mission::mark_tested(std::string* error) {
    if (!require(Status::executed, "mark tested", error)) return false;
    status_ = Status::tested;
    return true;
}
bool Mission::mark_verified(std::string* error) {
    if (!require(Status::tested, "mark verified", error)) return false;
    if (evidence_.empty()) {
        if (error) *error = "verification requires at least one evidence record";
        return false;
    }
    status_ = Status::verified;
    return true;
}
bool Mission::mark_partially_verified(std::string* error) {
    if (status_ != Status::executed && status_ != Status::tested) {
        if (error) *error = "partial verification requires an executed or tested mission";
        return false;
    }
    status_ = Status::partially_verified;
    return true;
}
bool Mission::fail(std::string* error) {
    if (status_ == Status::verified || status_ == Status::failed || status_ == Status::blocked) {
        if (error) *error = "terminal mission state cannot transition to failed";
        return false;
    }
    status_ = Status::failed;
    return true;
}
bool Mission::block(std::string* error) {
    if (status_ == Status::verified || status_ == Status::failed || status_ == Status::blocked) {
        if (error) *error = "terminal mission state cannot transition to blocked";
        return false;
    }
    status_ = Status::blocked;
    return true;
}
bool Mission::add_evidence(Evidence evidence, std::string* error) {
    if (evidence.kind.empty() || evidence.description.empty() || evidence.source.empty()) {
        if (error) *error = "evidence kind, description, and source are required";
        return false;
    }
    if (status_ == Status::verified || status_ == Status::failed || status_ == Status::blocked) {
        if (error) *error = "cannot add evidence after a terminal state";
        return false;
    }
    evidence_.push_back(std::move(evidence));
    return true;
}

JsonlLedger::JsonlLedger(std::filesystem::path path) : path_(std::move(path)) {}
const std::filesystem::path& JsonlLedger::path() const noexcept { return path_; }

bool JsonlLedger::append(const Mission& mission, const std::string& event,
                         const std::string& detail, std::string* error) const {
    if (path_.has_parent_path()) {
        std::error_code ec;
        std::filesystem::create_directories(path_.parent_path(), ec);
        if (ec) {
            if (error) *error = "cannot create ledger directory: " + ec.message();
            return false;
        }
    }
    std::ofstream out(path_, std::ios::app);
    if (!out) {
        if (error) *error = "cannot open ledger for append: " + path_.string();
        return false;
    }
    out << "{\"mission_id\":\"" << json_escape(mission.id())
        << "\",\"goal\":\"" << json_escape(mission.goal())
        << "\",\"event\":\"" << json_escape(event)
        << "\",\"status\":\"" << to_string(mission.status())
        << "\",\"detail\":\"" << json_escape(detail) << "\",\"evidence\":[";
    for (std::size_t i = 0; i < mission.evidence().size(); ++i) {
        const auto& item = mission.evidence()[i];
        if (i != 0) out << ',';
        out << "{\"kind\":\"" << json_escape(item.kind)
            << "\",\"description\":\"" << json_escape(item.description)
            << "\",\"source\":\"" << json_escape(item.source) << "\"}";
    }
    out << "]}\n";
    if (!out.good()) {
        if (error) *error = "failed while writing ledger";
        return false;
    }
    return true;
}

std::string to_string(Status status) {
    switch (status) {
        case Status::planned: return "PLANNED_NOT_EXECUTED";
        case Status::approved: return "APPROVED";
        case Status::executed: return "EXECUTED";
        case Status::tested: return "TESTED";
        case Status::verified: return "VERIFIED";
        case Status::partially_verified: return "PARTIALLY_VERIFIED";
        case Status::failed: return "FAILED";
        case Status::blocked: return "BLOCKED";
    }
    return "UNKNOWN";
}

std::string json_escape(const std::string& value) {
    std::ostringstream out;
    for (const unsigned char ch : value) {
        switch (ch) {
            case '"': out << "\\\""; break;
            case '\\': out << "\\\\"; break;
            case '\b': out << "\\b"; break;
            case '\f': out << "\\f"; break;
            case '\n': out << "\\n"; break;
            case '\r': out << "\\r"; break;
            case '\t': out << "\\t"; break;
            default:
                if (ch < 0x20) {
                    constexpr char hex[] = "0123456789abcdef";
                    out << "\\u00" << hex[(ch >> 4) & 0x0f] << hex[ch & 0x0f];
                } else out << static_cast<char>(ch);
        }
    }
    return out.str();
}
} // namespace zeus
