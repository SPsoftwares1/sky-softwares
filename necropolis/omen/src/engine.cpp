#include "omen/engine.hpp"
#include <algorithm>
#include <atomic>
#include <numeric>
#include <thread>
#include <vector>

extern "C" int dk_omen_rank(
    const std::uint8_t* compile_passed,
    const std::uint8_t* tests_passed,
    const std::uint64_t* latency_ms,
    const std::uint64_t* cost_microusd,
    const std::size_t count,
    std::size_t* ranked_indices
) noexcept {
    if (count == 0) return 0;
    if (compile_passed == nullptr || tests_passed == nullptr ||
        latency_ms == nullptr || cost_microusd == nullptr || ranked_indices == nullptr) return 1;

    try {
        std::vector<std::uint8_t> eligible(count, 0);
        std::atomic_size_t next{0};
        const auto reported = std::thread::hardware_concurrency();
        const std::size_t worker_count =
            std::min(count, static_cast<std::size_t>(reported == 0 ? 1 : reported));
        std::vector<std::jthread> workers;
        workers.reserve(worker_count);
        for (std::size_t worker = 0; worker < worker_count; ++worker) {
            workers.emplace_back([&]() {
                for (;;) {
                    const std::size_t index = next.fetch_add(1, std::memory_order_relaxed);
                    if (index >= count) return;
                    eligible[index] = static_cast<std::uint8_t>(
                        compile_passed[index] != 0 && tests_passed[index] != 0);
                }
            });
        }
        workers.clear();

        std::iota(ranked_indices, ranked_indices + count, std::size_t{0});
        std::sort(ranked_indices, ranked_indices + count,
            [&](const std::size_t left, const std::size_t right) {
                if (eligible[left] != eligible[right]) return eligible[left] > eligible[right];
                if (latency_ms[left] != latency_ms[right]) return latency_ms[left] < latency_ms[right];
                if (cost_microusd[left] != cost_microusd[right]) return cost_microusd[left] < cost_microusd[right];
                return left < right;
            });
        return 0;
    } catch (...) {
        return 2;
    }
}
