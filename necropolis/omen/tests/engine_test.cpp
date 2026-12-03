#include "omen/engine.hpp"
#include <array>
#include <cassert>
#include <cstddef>
#include <cstdint>

int main() {
    constexpr std::array<std::uint8_t, 4> compiled{1, 1, 0, 1};
    constexpr std::array<std::uint8_t, 4> tested{1, 0, 1, 1};
    constexpr std::array<std::uint64_t, 4> latency{40, 1, 1, 20};
    constexpr std::array<std::uint64_t, 4> cost{50, 1, 1, 75};
    std::array<std::size_t, 4> ranked{};
    assert(dk_omen_rank(compiled.data(), tested.data(), latency.data(), cost.data(),
                        ranked.size(), ranked.data()) == 0);
    assert((ranked == std::array<std::size_t, 4>{3, 0, 1, 2}));
    assert(dk_omen_rank(nullptr, tested.data(), latency.data(), cost.data(),
                        ranked.size(), ranked.data()) == 1);
    assert(dk_omen_rank(nullptr, nullptr, nullptr, nullptr, 0, nullptr) == 0);
}
