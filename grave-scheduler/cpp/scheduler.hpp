#pragma once

#include <condition_variable>
#include <cstddef>
#include <cstdint>
#include <functional>
#include <mutex>
#include <queue>
#include <thread>
#include <vector>

namespace grave {

class Scheduler {
public:
    explicit Scheduler(std::size_t workers, std::size_t max_queue = 1024);
    ~Scheduler();

    Scheduler(const Scheduler&) = delete;
    Scheduler& operator=(const Scheduler&) = delete;
    Scheduler(Scheduler&&) = delete;
    Scheduler& operator=(Scheduler&&) = delete;

    // Returns false for an empty task, a full queue, or a stopped scheduler.
    bool submit(std::function<void()> task);
    void shutdown();
    void wait_idle();

    [[nodiscard]] std::size_t queued() const;
    [[nodiscard]] std::size_t active() const;
    [[nodiscard]] std::uint64_t failed() const;
    [[nodiscard]] std::size_t capacity() const noexcept;

private:
    mutable std::mutex mutex_;
    std::condition_variable work_cv_;
    std::condition_variable idle_cv_;
    std::queue<std::function<void()>> queue_;
    std::vector<std::thread> workers_;
    const std::size_t max_queue_;
    std::size_t active_{0};
    std::uint64_t failed_{0};
    bool stopping_{false};

    void worker();
};

} // namespace grave
