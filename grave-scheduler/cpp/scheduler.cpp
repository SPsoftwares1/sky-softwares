#include "scheduler.hpp"

#include <stdexcept>
#include <utility>

namespace grave {

Scheduler::Scheduler(const std::size_t workers, const std::size_t max_queue)
    : max_queue_(max_queue) {
    if (workers == 0) {
        throw std::invalid_argument("worker count must be positive");
    }
    if (max_queue == 0) {
        throw std::invalid_argument("queue capacity must be positive");
    }

    workers_.reserve(workers);
    try {
        for (std::size_t index = 0; index < workers; ++index) {
            workers_.emplace_back([this] { worker(); });
        }
    } catch (...) {
        shutdown();
        throw;
    }
}

Scheduler::~Scheduler() {
    shutdown();
}

bool Scheduler::submit(std::function<void()> task) {
    if (!task) {
        return false;
    }
    {
        std::lock_guard<std::mutex> lock(mutex_);
        if (stopping_ || queue_.size() >= max_queue_) {
            return false;
        }
        queue_.push(std::move(task));
    }
    work_cv_.notify_one();
    return true;
}

void Scheduler::shutdown() {
    {
        std::lock_guard<std::mutex> lock(mutex_);
        stopping_ = true;
    }
    work_cv_.notify_all();
    for (auto& thread : workers_) {
        if (thread.joinable()) {
            thread.join();
        }
    }
    workers_.clear();
}

void Scheduler::wait_idle() {
    std::unique_lock<std::mutex> lock(mutex_);
    idle_cv_.wait(lock, [this] { return queue_.empty() && active_ == 0; });
}

std::size_t Scheduler::queued() const {
    std::lock_guard<std::mutex> lock(mutex_);
    return queue_.size();
}

std::size_t Scheduler::active() const {
    std::lock_guard<std::mutex> lock(mutex_);
    return active_;
}

std::uint64_t Scheduler::failed() const {
    std::lock_guard<std::mutex> lock(mutex_);
    return failed_;
}

std::size_t Scheduler::capacity() const noexcept {
    return max_queue_;
}

void Scheduler::worker() {
    for (;;) {
        std::function<void()> task;
        {
            std::unique_lock<std::mutex> lock(mutex_);
            work_cv_.wait(lock, [this] { return stopping_ || !queue_.empty(); });
            if (stopping_ && queue_.empty()) {
                return;
            }
            task = std::move(queue_.front());
            queue_.pop();
            ++active_;
        }

        bool failed = false;
        try {
            task();
        } catch (...) {
            failed = true;
        }

        {
            std::lock_guard<std::mutex> lock(mutex_);
            --active_;
            if (failed) {
                ++failed_;
            }
            if (queue_.empty() && active_ == 0) {
                idle_cv_.notify_all();
            }
        }
    }
}

} // namespace grave
