#include "scheduler.hpp"
#include <stdexcept>

namespace grave {
Scheduler::Scheduler(std::size_t n) {
 if(n==0) throw std::invalid_argument("worker count must be positive");
 workers_.reserve(n);
 for(std::size_t i=0;i<n;++i) workers_.emplace_back([this]{worker();});
}
Scheduler::~Scheduler(){shutdown();}
bool Scheduler::submit(std::function<void()> task){
 if(!task) return false;
 {std::lock_guard<std::mutex> lock(mutex_); if(stopping_) return false; queue_.push(std::move(task));}
 cv_.notify_one(); return true;
}
void Scheduler::shutdown(){
 {std::lock_guard<std::mutex> lock(mutex_); if(stopping_) return; stopping_=true;}
 cv_.notify_all();
 for(auto& t:workers_) if(t.joinable()) t.join();
 workers_.clear();
}
std::size_t Scheduler::queued() const {std::lock_guard<std::mutex> lock(mutex_); return queue_.size();}
void Scheduler::worker(){
 for(;;){
  std::function<void()> task;
  {std::unique_lock<std::mutex> lock(mutex_);
   cv_.wait(lock,[this]{return stopping_||!queue_.empty();});
   if(stopping_&&queue_.empty()) return;
   task=std::move(queue_.front()); queue_.pop();}
  try{task();}catch(...){/* isolate task exceptions; reporting is a later milestone */}
 }
}
}
