#include "zeus/mission.hpp"

#include <iostream>
#include <string>

int main(int argc, char** argv) {
    if (argc < 3 || std::string(argv[1]) != "plan") {
        std::cerr << "Usage: zeus plan \"goal\" [ledger.jsonl]\n";
        return 2;
    }

    const std::string goal = argv[2];
    if (goal.empty()) {
        std::cerr << "Goal must not be empty.\n";
        return 2;
    }
    const std::string ledger_path = argc >= 4 ? argv[3] : "zeus-data/events.jsonl";
    zeus::Mission mission(goal);
    zeus::JsonlLedger ledger(ledger_path);
    std::string error;
    if (!ledger.append(mission, "MISSION_CREATED", "No executor invoked; plan only.", &error)) {
        std::cerr << "Ledger error: " << error << '\n';
        return 1;
    }
    std::cout << "ZEUS RECEIPT\n"
              << "Mission: " << mission.id() << '\n'
              << "Status: " << zeus::to_string(mission.status()) << '\n'
              << "Goal: " << mission.goal() << '\n'
              << "Ledger: " << ledger.path().string() << '\n'
              << "Executed: no\nVerified: no\n";
    return 0;
}
