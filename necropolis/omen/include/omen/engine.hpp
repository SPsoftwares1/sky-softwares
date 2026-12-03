#pragma once
#include <cstddef>
#include <cstdint>

extern "C" {
int dk_omen_rank(
    const std::uint8_t* compile_passed,
    const std::uint8_t* tests_passed,
    const std::uint64_t* latency_ms,
    const std::uint64_t* cost_microusd,
    std::size_t count,
    std::size_t* ranked_indices
) noexcept;
}
