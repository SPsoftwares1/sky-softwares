#pragma once
#include <cstddef>
#include <functional>
#include <queue>
#include <mutex>
#include <condition_variable>
#include <thread>
#include <vector>

namespace grave {
class Scheduler {
public:
 explicit Scheduler(std::size_t workers);
 ~Scheduler();
 Scheduler(const Scheduler&) = delete;
 Scheduler& operator=(const Scheduler&) = delete;
 bool submit(std::function<void()> task);
 void shutdown();
 std::size_t queued() const;
private:
 mutable std::mutex mutex_;
 std::condition_variable cv_;
 std::queue<std::function<void()>> queue_;
 std::vector<std::thread> workers_;
 bool stopping_{false};
 void worker();
};
}
