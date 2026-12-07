// DF1 (CR12): is a camera on the Wi-Fi there at all? A bounded TCP connect to the port the SDK's
// connect opens first (SSH 22 when the fingerprint is fetched, else PTP/IP 15740), so a cached
// reconnect to a camera that is off gives up within kReachTimeoutMs instead of waiting for the
// Mac's own unanswered-connect time (75 s).
#pragma once
#include <cstdint>
#include <functional>
#include <string>

namespace crlab {

enum class Reach { Reachable, Unreachable };

constexpr int kReachTimeoutMs = 3000;
constexpr uint16_t kSshPort = 22;
constexpr uint16_t kPtpIpPort = 15740;

// What a connect's outcome says (`err` = 0 for connected, else the connect's errno; ETIMEDOUT for
// no answer within the bound). Refused means the camera answered; any error we cannot read as
// "nothing there" is Reachable (the SDK decides).
Reach reach_outcome(int err);

// A non-blocking TCP connect to `ip:port` (IPv4 literal) bounded by `poll(timeout_ms)`. An address
// that is not an IPv4 literal, or a socket that cannot be made, is Reachable (the SDK decides).
Reach reach(const std::string& ip, uint16_t port, int timeout_ms);

using ReachProbe = std::function<Reach(const std::string& ip, uint16_t port, int timeout_ms)>;

}  // namespace crlab
