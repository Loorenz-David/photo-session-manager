// HE1 (CR18): see crlab/eof_guard.hpp.
#include "crlab/eof_guard.hpp"

#include <cerrno>
#include <chrono>
#include <condition_variable>
#include <deque>
#include <mutex>
#include <thread>

#include <unistd.h>

namespace crlab {

struct StdinGuard::State {
  int fd;
  int exit_after_ms;
  EndProcess end_process;
  std::mutex mu;
  std::condition_variable cv;
  // (line, queued at the end of input)
  std::deque<std::pair<std::string, bool>> q;

  void push(std::string line, bool eof) {
    {
      std::lock_guard<std::mutex> lk(mu);
      q.emplace_back(std::move(line), eof);
    }
    cv.notify_all();
  }
};

StdinGuard::StdinGuard(int fd, int exit_after_ms, EndProcess end_process) : state_(std::make_shared<State>()) {
  state_->fd = fd;
  state_->exit_after_ms = exit_after_ms;
  state_->end_process = end_process ? std::move(end_process) : EndProcess([] { _exit(0); });
}

void StdinGuard::start() {
  std::thread([s = state_] {
    std::string pending;
    char buf[4096];
    while (true) {
      ssize_t n = read(s->fd, buf, sizeof buf);
      if (n < 0 && errno == EINTR) continue;
      if (n <= 0) break;
      pending.append(buf, static_cast<size_t>(n));
      size_t at;
      while ((at = pending.find('\n')) != std::string::npos) {
        s->push(pending.substr(0, at), false);
        pending.erase(0, at + 1);
      }
    }
    if (!pending.empty()) s->push(pending, false);  // a last line without its newline, as getline
    s->push("quit", true);
    std::this_thread::sleep_for(std::chrono::milliseconds(s->exit_after_ms));
    s->end_process();
  }).detach();
}

bool StdinGuard::pop(std::string& out) {
  std::lock_guard<std::mutex> lk(state_->mu);
  if (state_->q.empty()) return false;
  out = state_->q.front().first;
  state_->q.pop_front();
  return true;
}

bool StdinGuard::wait_next(std::string& out) {
  std::unique_lock<std::mutex> lk(state_->mu);
  state_->cv.wait(lk, [&] { return !state_->q.empty(); });
  auto item = state_->q.front();
  state_->q.pop_front();
  out = item.first;
  return !item.second;
}

void StdinGuard::unshift(const std::string& line) {
  std::lock_guard<std::mutex> lk(state_->mu);
  state_->q.emplace_front(line, false);
}

}  // namespace crlab
