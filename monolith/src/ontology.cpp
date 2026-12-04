#include "monolith/ontology.hpp"

#include <nlohmann/json.hpp>
#include <sqlite3.h>

#include <cctype>
#include <cmath>
#include <stdexcept>
#include <string_view>

namespace monolith {
namespace {

void check_sqlite(const int code, sqlite3* db, const char* operation) {
    if (code != SQLITE_OK && code != SQLITE_DONE && code != SQLITE_ROW) {
        const std::string detail = db != nullptr ? sqlite3_errmsg(db) : "unknown SQLite error";
        throw std::runtime_error(std::string(operation) + ": " + detail);
    }
}

class Statement final {
public:
    Statement(sqlite3* db, const char* sql) : db_(db) {
        check_sqlite(sqlite3_prepare_v2(db_, sql, -1, &stmt_, nullptr), db_, "prepare statement");
    }

    ~Statement() {
        if (stmt_ != nullptr) {
            sqlite3_finalize(stmt_);
        }
    }

    Statement(const Statement&) = delete;
    Statement& operator=(const Statement&) = delete;

    [[nodiscard]] sqlite3_stmt* get() const noexcept { return stmt_; }

private:
    sqlite3* db_{};
    sqlite3_stmt* stmt_{};
};

void bind_text(sqlite3* db, sqlite3_stmt* stmt, const int index, const std::string& value) {
    check_sqlite(sqlite3_bind_text(stmt, index, value.c_str(),
                                  static_cast<int>(value.size()), SQLITE_TRANSIENT),
                 db, "bind text");
}

void validate_nonempty(const std::string& value, const char* field) {
    if (value.empty()) {
        throw std::invalid_argument(std::string(field) + " must not be empty");
    }
}

void validate_json_object(const std::string& value, const char* field) {
    try {
        const auto parsed = nlohmann::json::parse(value);
        if (!parsed.is_object()) {
            throw std::invalid_argument(std::string(field) + " must be a JSON object");
        }
    } catch (const nlohmann::json::exception& error) {
        throw std::invalid_argument(std::string(field) + " is invalid JSON: " + error.what());
    }
}

bool is_sha256_hex(const std::string& value) {
    if (value.size() != 64) {
        return false;
    }
    for (const unsigned char ch : value) {
        if (!std::isxdigit(ch)) {
            return false;
        }
    }
    return true;
}

} // namespace

OntologyStore::OntologyStore(const std::filesystem::path& database_path) {
    const auto path = database_path.string();
    const int code = sqlite3_open_v2(
        path.c_str(), &db_,
        SQLITE_OPEN_READWRITE | SQLITE_OPEN_CREATE | SQLITE_OPEN_FULLMUTEX,
        nullptr);
    if (code != SQLITE_OK) {
        const std::string detail = db_ != nullptr ? sqlite3_errmsg(db_) : "unable to allocate SQLite handle";
        if (db_ != nullptr) {
            sqlite3_close(db_);
            db_ = nullptr;
        }
        throw std::runtime_error("open ontology database: " + detail);
    }

    sqlite3_busy_timeout(db_, 5000);
    try {
        initialize_schema();
    } catch (...) {
        sqlite3_close(db_);
        db_ = nullptr;
        throw;
    }
}

OntologyStore::~OntologyStore() {
    if (db_ != nullptr) {
        sqlite3_close(db_);
    }
}

void OntologyStore::initialize_schema() {
    constexpr std::string_view schema = R"SQL(
        PRAGMA foreign_keys = ON;
        PRAGMA journal_mode = WAL;

        CREATE TABLE IF NOT EXISTS entities (
            id INTEGER PRIMARY KEY,
            kind TEXT NOT NULL CHECK(length(trim(kind)) > 0),
            name TEXT NOT NULL CHECK(length(trim(name)) > 0),
            attributes_json TEXT NOT NULL DEFAULT '{}',
            created_at INTEGER NOT NULL DEFAULT (unixepoch())
        );

        CREATE INDEX IF NOT EXISTS idx_entities_kind_name
            ON entities(kind, name);

        CREATE TABLE IF NOT EXISTS evidence (
            id INTEGER PRIMARY KEY,
            source_uri TEXT NOT NULL CHECK(length(trim(source_uri)) > 0),
            sha256 TEXT NOT NULL CHECK(length(sha256) = 64),
            captured_at INTEGER NOT NULL,
            confidence REAL NOT NULL CHECK(confidence >= 0.0 AND confidence <= 1.0),
            created_at INTEGER NOT NULL DEFAULT (unixepoch())
        );

        CREATE TABLE IF NOT EXISTS relationships (
            id INTEGER PRIMARY KEY,
            subject_id INTEGER NOT NULL REFERENCES entities(id) ON DELETE RESTRICT,
            object_id INTEGER NOT NULL REFERENCES entities(id) ON DELETE RESTRICT,
            predicate TEXT NOT NULL CHECK(length(trim(predicate)) > 0),
            properties_json TEXT NOT NULL DEFAULT '{}',
            evidence_id INTEGER REFERENCES evidence(id) ON DELETE RESTRICT,
            created_at INTEGER NOT NULL DEFAULT (unixepoch())
        );

        CREATE INDEX IF NOT EXISTS idx_relationships_subject
            ON relationships(subject_id, predicate);
        CREATE INDEX IF NOT EXISTS idx_relationships_object
            ON relationships(object_id, predicate);
    )SQL";

    char* error = nullptr;
    const int code = sqlite3_exec(db_, schema.data(), nullptr, nullptr, &error);
    if (code != SQLITE_OK) {
        const std::string detail = error != nullptr ? error : sqlite3_errmsg(db_);
        sqlite3_free(error);
        throw std::runtime_error("initialize ontology schema: " + detail);
    }
}

std::int64_t OntologyStore::add_entity(
    const std::string& kind,
    const std::string& name,
    const std::string& attributes_json) {
    validate_nonempty(kind, "entity kind");
    validate_nonempty(name, "entity name");
    validate_json_object(attributes_json, "attributes_json");

    Statement statement(db_,
        "INSERT INTO entities(kind, name, attributes_json) VALUES(?1, ?2, ?3)");
    bind_text(db_, statement.get(), 1, kind);
    bind_text(db_, statement.get(), 2, name);
    bind_text(db_, statement.get(), 3, attributes_json);
    check_sqlite(sqlite3_step(statement.get()), db_, "insert entity");
    return sqlite3_last_insert_rowid(db_);
}

std::int64_t OntologyStore::add_evidence(
    const std::string& source_uri,
    const std::string& sha256,
    const std::uint64_t captured_at,
    const double confidence) {
    validate_nonempty(source_uri, "source_uri");
    if (!is_sha256_hex(sha256)) {
        throw std::invalid_argument("sha256 must contain exactly 64 hexadecimal characters");
    }
    if (!std::isfinite(confidence) || confidence < 0.0 || confidence > 1.0) {
        throw std::invalid_argument("confidence must be finite and between 0 and 1");
    }

    Statement statement(db_,
        "INSERT INTO evidence(source_uri, sha256, captured_at, confidence) VALUES(?1, ?2, ?3, ?4)");
    bind_text(db_, statement.get(), 1, source_uri);
    bind_text(db_, statement.get(), 2, sha256);
    check_sqlite(sqlite3_bind_int64(statement.get(), 3, static_cast<sqlite3_int64>(captured_at)),
                 db_, "bind captured_at");
    check_sqlite(sqlite3_bind_double(statement.get(), 4, confidence), db_, "bind confidence");
    check_sqlite(sqlite3_step(statement.get()), db_, "insert evidence");
    return sqlite3_last_insert_rowid(db_);
}

std::int64_t OntologyStore::add_relationship(
    const std::int64_t subject_id,
    const std::int64_t object_id,
    const std::string& predicate,
    const std::string& properties_json,
    const std::optional<std::int64_t> evidence_id) {
    validate_nonempty(predicate, "predicate");
    validate_json_object(properties_json, "properties_json");

    Statement statement(db_,
        "INSERT INTO relationships(subject_id, object_id, predicate, properties_json, evidence_id) "
        "VALUES(?1, ?2, ?3, ?4, ?5)");
    check_sqlite(sqlite3_bind_int64(statement.get(), 1, subject_id), db_, "bind subject_id");
    check_sqlite(sqlite3_bind_int64(statement.get(), 2, object_id), db_, "bind object_id");
    bind_text(db_, statement.get(), 3, predicate);
    bind_text(db_, statement.get(), 4, properties_json);
    if (evidence_id.has_value()) {
        check_sqlite(sqlite3_bind_int64(statement.get(), 5, *evidence_id), db_, "bind evidence_id");
    } else {
        check_sqlite(sqlite3_bind_null(statement.get(), 5), db_, "bind null evidence_id");
    }
    check_sqlite(sqlite3_step(statement.get()), db_, "insert relationship");
    return sqlite3_last_insert_rowid(db_);
}

std::vector<Entity> OntologyStore::find_entities(std::optional<std::string> kind) {
    Statement statement(db_,
        "SELECT id, kind, name, attributes_json FROM entities "
        "WHERE (?1 IS NULL OR kind = ?1) ORDER BY id");
    if (kind.has_value()) {
        bind_text(db_, statement.get(), 1, *kind);
    } else {
        check_sqlite(sqlite3_bind_null(statement.get(), 1), db_, "bind null kind");
    }

    std::vector<Entity> result;
    for (;;) {
        const int code = sqlite3_step(statement.get());
        if (code == SQLITE_DONE) {
            break;
        }
        check_sqlite(code, db_, "read entities");
        const auto* kind_text = sqlite3_column_text(statement.get(), 1);
        const auto* name_text = sqlite3_column_text(statement.get(), 2);
        const auto* attributes_text = sqlite3_column_text(statement.get(), 3);
        result.push_back(Entity{
            sqlite3_column_int64(statement.get(), 0),
            kind_text != nullptr ? reinterpret_cast<const char*>(kind_text) : "",
            name_text != nullptr ? reinterpret_cast<const char*>(name_text) : "",
            attributes_text != nullptr ? reinterpret_cast<const char*>(attributes_text) : "{}"
        });
    }
    return result;
}

std::uint64_t OntologyStore::entity_count() {
    Statement statement(db_, "SELECT COUNT(*) FROM entities");
    const int code = sqlite3_step(statement.get());
    check_sqlite(code, db_, "count entities");
    return static_cast<std::uint64_t>(sqlite3_column_int64(statement.get(), 0));
}

bool OntologyStore::integrity_check() {
    Statement statement(db_, "PRAGMA integrity_check");
    const int code = sqlite3_step(statement.get());
    check_sqlite(code, db_, "check database integrity");
    const auto* result = sqlite3_column_text(statement.get(), 0);
    return result != nullptr &&
        std::string_view(reinterpret_cast<const char*>(result)) == "ok";
}

} // namespace monolith
