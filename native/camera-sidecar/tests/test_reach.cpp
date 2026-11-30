// CR12·C11 (DF1): the reach check before a cached Wi-Fi connect. Loopback only: nothing leaves the
// Mac; the "no answer" branch is proven through the injected probe and `reach_outcome`.
#include <arpa/inet.h>
#include <cerrno>
#include <netinet/in.h>
#include <sys/socket.h>
#include <unistd.h>

#include <string>
#include <utility>
#include <vector>

#include "crlab/camera.hpp"
#include "crlab/reach.hpp"
#include "mini_test.hpp"

using namespace crlab;

namespace {

struct Events : EventSink {
  std::vector<std::pair<std::string, std::string>> seen;
  void emit(const std::string& e, const Fields& f) override { seen.push_back({e, f.encode_object()}); }
  std::vector<std::string> of(const std::string& e) const {
    std::vector<std::string> out;
    for (const auto& x : seen)
      if (x.first == e) out.push_back(x.second);
    return out;
  }
};

// A listening loopback socket on an ephemeral port (`fd`, `port`); `listening` false: bound, then
// closed, so nothing listens on `port`.
struct Loopback {
  int fd = -1;
  uint16_t port = 0;
  explicit Loopback(bool listening) {
    fd = ::socket(AF_INET, SOCK_STREAM, 0);
    sockaddr_in addr{};
    addr.sin_family = AF_INET;
    addr.sin_addr.s_addr = htonl(INADDR_LOOPBACK);
    addr.sin_port = 0;
    ::bind(fd, reinterpret_cast<sockaddr*>(&addr), sizeof addr);
    socklen_t len = sizeof addr;
    ::getsockname(fd, reinterpret_cast<sockaddr*>(&addr), &len);
    port = ntohs(addr.sin_port);
    if (listening) {
      ::listen(fd, 1);
    } else {
      ::close(fd);
      fd = -1;
    }
  }
  ~Loopback() {
    if (fd >= 0) ::close(fd);
  }
};

const char* kStubMessage = "built without the Sony Camera Remote SDK";

// The cached endpoint of `ssh_user`'s options, connected with a probe that answers `answer` and
// records what it was asked.
struct Probed {
  Events log;
  std::vector<std::pair<std::string, uint16_t>> asked;
  ConnectResult result;
  std::string endpoint;
  Probed(const std::string& ssh_user, Reach answer) {
    ConnectOptions options;
    options.ip = "192.0.2.7";
    options.ssh_user = ssh_user;
    SdkCameraAdapter adapter(log, options);
    adapter.set_reach([this, answer](const std::string& ip, uint16_t port, int) {
      asked.push_back({ip, port});
      return answer;
    });
    auto found = adapter.discover(Transport::Wifi);
    endpoint = found.empty() ? "" : found[0].address;
    if (!found.empty()) result = adapter.connect(found[0]);
  }
};

}  // namespace

TEST_CASE("cr12_c11a_reach_and_its_outcomes") {
  Loopback listening(true);
  CHECK(reach("127.0.0.1", listening.port, 1000) == Reach::Reachable);
  Loopback closed(false);
  CHECK(reach("127.0.0.1", closed.port, 1000) == Reach::Reachable);
  CHECK(reach_outcome(ETIMEDOUT) == Reach::Unreachable);
  CHECK(reach_outcome(EHOSTUNREACH) == Reach::Unreachable);
  CHECK(reach_outcome(ENETUNREACH) == Reach::Unreachable);
  CHECK(reach_outcome(EHOSTDOWN) == Reach::Unreachable);
  CHECK(reach_outcome(ECONNREFUSED) == Reach::Reachable);
  CHECK(reach_outcome(EACCES) == Reach::Reachable);
}

TEST_CASE("cr12_c11b_an_unreachable_cached_camera_fails_at_once_without_the_sdk") {
  for (const auto& [user, port] : std::vector<std::pair<std::string, uint16_t>>{{"u", 22}, {"", 15740}}) {
    Probed p(user, Reach::Unreachable);
    CHECK_EQ(p.endpoint, std::string("direct-ip:192.0.2.7"));
    CHECK(!p.result.ok);
    CHECK(!p.result.fatal);
    CHECK_EQ(p.result.sdk_error, 0u);
    CHECK_EQ(p.result.message, std::string("camera not reachable"));
    CHECK(p.result.message.find(kStubMessage) == std::string::npos);
    CHECK_EQ(p.asked.size(), static_cast<size_t>(1));
    CHECK_EQ(p.asked[0].first, std::string("192.0.2.7"));
    CHECK_EQ(p.asked[0].second, port);
    auto events = p.log.of("connect.unreachable");
    CHECK_EQ(events.size(), static_cast<size_t>(1));
    CHECK(events[0].find("\"transport\":\"wifi\"") != std::string::npos);
    CHECK(events[0].find("\"port\":" + std::to_string(port)) != std::string::npos);
    CHECK(events[0].find("\"duration_ms\":") != std::string::npos);
  }
}

TEST_CASE("cr12_c11c_a_camera_that_answers_is_connected_as_today") {
  Probed p("u", Reach::Reachable);
  CHECK_EQ(p.asked.size(), static_cast<size_t>(1));
  CHECK(!p.result.ok);
  CHECK(p.result.message.find(kStubMessage) != std::string::npos);
  CHECK(p.log.of("connect.unreachable").empty());
}
