// CR18·C5(a): the helper's stdin guard (HE1) on a real pipe.
#include <atomic>
#include <chrono>
#include <string>
#include <thread>
#include <vector>

#include <unistd.h>

#include "crlab/eof_guard.hpp"
#include "mini_test.hpp"

using namespace crlab;
using clock_type = std::chrono::steady_clock;

TEST_CASE("cr18_c5a_lines_in_order_then_quit_then_the_end_after_the_bound") {
  int fds[2];
  CHECK(pipe(fds) == 0);
  std::atomic<int> calls{0};
  std::atomic<int64_t> called_at_ns{0};
  StdinGuard guard(fds[0], 100, [&] {
    called_at_ns = clock_type::now().time_since_epoch().count();
    ++calls;
  });
  guard.start();
  const std::string text = "capture id=1\nstatus\n";
  CHECK(write(fds[1], text.data(), text.size()) == static_cast<ssize_t>(text.size()));
  std::this_thread::sleep_for(std::chrono::milliseconds(300));
  CHECK_EQ(calls.load(), 0);  // never while the input is open
  auto closed = clock_type::now();
  close(fds[1]);
  std::vector<std::string> lines;
  std::string line;
  auto give_up = clock_type::now() + std::chrono::seconds(2);
  while (lines.size() < 3 && clock_type::now() < give_up) {
    if (guard.pop(line)) lines.push_back(line);
    else std::this_thread::sleep_for(std::chrono::milliseconds(5));
  }
  CHECK_EQ(lines.size(), size_t{3});
  CHECK_EQ(lines[0], std::string("capture id=1"));
  CHECK_EQ(lines[1], std::string("status"));
  CHECK_EQ(lines[2], std::string("quit"));
  std::this_thread::sleep_for(std::chrono::milliseconds(600));
  CHECK_EQ(calls.load(), 1);
  auto after_ms = std::chrono::duration_cast<std::chrono::milliseconds>(
                      clock_type::time_point(clock_type::duration(called_at_ns.load())) - closed)
                      .count();
  CHECK(after_ms >= 100 && after_ms <= 350);
  close(fds[0]);
}

int main() { return mt_run_all(); }
