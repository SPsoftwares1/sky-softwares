#include "zeus/mission.hpp"

#include <cassert>
#include <filesystem>
#include <fstream>
#include <string>

int main() {
    zeus::Mission mission("verify a bounded rewrite");
    std::string error;
    assert(mission.status() == zeus::Status::planned);
    assert(!mission.mark_executed(&error));
    assert(mission.status() == zeus::Status::planned);
    assert(mission.approve(&error));
    assert(mission.mark_executed(&error));
    assert(mission.mark_tested(&error));
    assert(!mission.mark_verified(&error));
    assert(mission.add_evidence({"test", "unit test passed", "ctest://mission"}, &error));
    assert(mission.mark_verified(&error));
    assert(mission.status() == zeus::Status::verified);
    assert(!mission.block(&error));

    const auto path = std::filesystem::temp_directory_path() / "zeus-pce-test" / "events.jsonl";
    std::filesystem::remove_all(path.parent_path());
    zeus::JsonlLedger ledger(path);
    assert(ledger.append(mission, "VERIFIED", "evidence attached", &error));
    std::ifstream in(path);
    std::string line;
    std::getline(in, line);
    assert(line.find("\"mission_id\"") != std::string::npos);
    assert(line.find("VERIFIED") != std::string::npos);
    assert(line.find("unit test passed") != std::string::npos);
    std::filesystem::remove_all(path.parent_path());
    assert(zeus::json_escape("a\nb") == "a\\nb");
    return 0;
}
