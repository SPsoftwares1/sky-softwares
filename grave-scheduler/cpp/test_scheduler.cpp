#include "scheduler.hpp"

#include <chrono>
#include <condition_variable>
#include <mutex>
#include <stdexcept>

namespace {

void require(bool condition, const char* message) {
    if (!condition) {
        throw std::runtime_error(message);
    }
}

} // namespace

int main() {
    bool rejected_zero_workers = false;
    try {
        grave::Scheduler invalid(0, 1);
        (void)invalid;
    } catch (const std::invalid_argument&) {
        rejected_zero_workers = true;
    }
    require(rejected_zero_workers, "zero workers must be rejected");

    bool rejected_zero_capacity = false;
    try {
        grave::Scheduler invalid(1, 0);
        (void)invalid;
    } catch (const std::invalid_argument&) {
        rejected_zero_capacity = true;
    }
    require(rejected_zero_capacity, "zero queue capacity must be rejected");

    grave::Scheduler scheduler(1, 1);
    require(scheduler.capacity() == 1, "queue capacity mismatch");
    require(!scheduler.submit({}), "empty task must be rejected");

    std::mutex mutex;
    std::condition_variable condition;
    bool started = false;
    bool release = false;

    require(scheduler.submit([&] {
        std::unique_lock<std::mutex> lock(mutex);
        started = true;
        condition.notify_all();
        condition.wait(lock, [&] { return release; });
    }), "first task must be accepted");

    {
        std::unique_lock<std::mutex> lock(mutex);
        const bool task_started = condition.wait_for(
            lock, std::chrono::seconds(2), [&] { return started; });
        require(task_started, "worker did not start first task");
    }

    require(scheduler.active() == 1, "active task count mismatch");
    require(scheduler.submit([] {}), "one queued task must be accepted");
    require(scheduler.queued() == 1, "queued task count mismatch");
    require(!scheduler.submit([] {}), "full queue must reject additional work");

    {
        std::lock_guard<std::mutex> lock(mutex);
        release = true;
    }
    condition.notify_all();
    scheduler.wait_idle();
    require(scheduler.queued() == 0, "queue should be empty");
    require(scheduler.active() == 0, "no tasks should remain active");
    require(scheduler.failed() == 0, "successful tasks must not be counted as failures");

    require(scheduler.submit([] { throw std::runtime_error("isolated task failure"); }),
            "task after idle must be accepted");
    scheduler.wait_idle();
    require(scheduler.failed() == 1, "task exception must be isolated and counted");

    scheduler.shutdown();
    require(!scheduler.submit([] {}), "stopped scheduler must reject work");
    return 0;
}
