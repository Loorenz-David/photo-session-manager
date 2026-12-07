// HE1 (CR18, book 11 "Updating to a new version" decision 1): the helper ends with the app.
// One reader reads the helper's stdin (the credentials line included; never std::cin mixed with the
// raw descriptor). Each line is queued in order; at the end of input it queues `quit` and, kHelperEofExitMs
// later, ends the process if it is still there. The orderly quit runs first and normally ends the process
// well before.
#pragma once
#include <functional>
#include <memory>
#include <string>

namespace crlab {

constexpr int kHelperEofExitMs = 2000;  // HELPER_EOF_EXIT_MS

class StdinGuard {
 public:
  using EndProcess = std::function<void()>;
  // `fd` is read by one detached thread started by start(); `end_process` (default `_exit(0)`) is called
  // once, `exit_after_ms` after the end of input.
  explicit StdinGuard(int fd, int exit_after_ms = kHelperEofExitMs, EndProcess end_process = {});
  void start();
  // The next queued line, without waiting; false when none is queued.
  bool pop(std::string& out);
  // Waits for the next queued line; false when it is the `quit` queued at the end of input.
  bool wait_next(std::string& out);
  // Puts a line back at the front of the queue (a first line that is not the credentials).
  void unshift(const std::string& line);

 private:
  struct State;
  std::shared_ptr<State> state_;
};

}  // namespace crlab
