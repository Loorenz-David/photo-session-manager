//! CR6 CK1 (`master_plan_corrections.md` §5 CK): the phone's `clock` text. The phone sends
//! `{"type":"clock","t":<its ms>}`; the Mac answers at once with its own time, the clock that stamps
//! a frame's `captured_at_ms`, so the phone can measure how old each drawn frame is and probe a
//! socket that may be dead (RV1). A text that breaks the rule is not a clock request.
use serde_json::Value;

/// CK1: a `clock` text longer than this is not one.
pub const CLOCK_MAX_BYTES: usize = 128;
/// The largest integer a phone's JavaScript number holds exactly (2^53 − 1).
const MAX_T: u64 = 9_007_199_254_740_991;

/// The `t` of a valid clock request: ≤ 128 bytes, a JSON object with exactly `type` = `"clock"`
/// and `t`, an integer in 0…2^53 − 1.
pub fn parse(text: &str) -> Option<i64> {
    if text.len() > CLOCK_MAX_BYTES {
        return None;
    }
    let value: Value = serde_json::from_str(text).ok()?;
    let obj = value.as_object()?;
    if obj.len() != 2 || obj.get("type").and_then(Value::as_str) != Some("clock") {
        return None;
    }
    let t = obj.get("t")?.as_u64()?;
    (t <= MAX_T).then_some(t as i64)
}

/// The answer to a clock request: `{"type":"clock","t":<t>,"mac_ms":<mac_ms>}`.
pub fn reply(t: i64, mac_ms: i64) -> String {
    serde_json::json!({"type": "clock", "t": t, "mac_ms": mac_ms}).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// CR6·C11(b): the clock text's rules, enumerated.
    #[test]
    fn cr6_c11b_parse_accepts_only_a_valid_clock_request() {
        assert_eq!(parse(r#"{"type":"clock","t":0}"#), Some(0));
        assert_eq!(
            parse(r#"{"type":"clock","t":9007199254740991}"#),
            Some(9_007_199_254_740_991)
        );
        let long = format!(r#"{{"type":"clock","t":1{}}}"#, " ".repeat(129 - 22));
        assert_eq!(long.len(), 129);
        for text in [
            r#"{"type":"clock","t":-1}"#,
            r#"{"type":"clock","t":1.5}"#,
            r#"{"type":"clock","t":"1"}"#,
            r#"{"type":"clock","t":9007199254740992}"#,
            r#"{"type":"clock"}"#,
            r#"{"type":"clock","t":1,"x":0}"#,
            r#"{"type":"demand","t":1}"#,
            long.as_str(),
            "not json",
        ] {
            assert_eq!(parse(text), None, "accepted: {text}");
        }
    }
}
