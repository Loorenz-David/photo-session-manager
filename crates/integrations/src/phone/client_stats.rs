//! CR5 LM6 (`master_plan_corrections.md` §5 LM): the phone's own report of what it received and
//! drew, sent every 10 s as a `client_stats` text over its existing WebSocket. The Mac validates it
//! strictly (R1–R11) and logs one `phone.client_stats` line; anything else is counted by the
//! socket (`client_rejected_10s`) and dropped, never logged and never closing the socket.
use psm_core::domain::live::ViewerId;
use serde_json::{Map, Value};

/// R1: a `client_stats` text longer than this is rejected.
pub const CLIENT_STATS_MAX_BYTES: usize = 2048;

const TOP_KEYS: [&str; 12] = [
    "type",
    "v",
    "window_ms",
    "frames_rx",
    "frames_drawn",
    "gap_ms_avg",
    "gap_ms_max",
    "draw_ms_avg",
    "draw_ms_max",
    "hidden_ms",
    "reconnects",
    "net",
];
/// LM6a (CR6): optional keys inside the shape (R4) that an older page may leave out (not R5).
/// DF4 (CR12): the phone's receive gaps and its draw gaps ≥ 400 ms.
const OPTIONAL_KEYS: [&str; 5] = [
    "age_ms_avg",
    "age_ms_max",
    "rx_gap_ms_max",
    "rx_gaps_400",
    "gaps_400",
];
const RECONNECT_KEYS: [&str; 3] = ["code", "reason", "down_ms"];
const NET_KEYS: [&str; 2] = ["type", "downlink_mbps"];
const NET_TYPES: [&str; 9] = [
    "bluetooth",
    "cellular",
    "ethernet",
    "mixed",
    "none",
    "other",
    "unknown",
    "wifi",
    "wimax",
];

#[derive(Clone, Debug, PartialEq)]
pub struct ClientStats {
    pub window_ms: u64,
    pub frames_rx: u64,
    pub frames_drawn: u64,
    pub gap_ms_avg: Option<f64>,
    pub gap_ms_max: Option<f64>,
    pub draw_ms_avg: Option<f64>,
    pub draw_ms_max: Option<f64>,
    pub hidden_ms: u64,
    pub reconnects: Vec<Reconnect>,
    pub net: Option<Net>,
    /// LM6a: how old the drawn frames were (Mac clock), `None` when absent or `null`.
    pub age_ms_avg: Option<f64>,
    pub age_ms_max: Option<f64>,
    /// DF4 (CR12): the longest gap between frames received (before the gen/seq filter).
    pub rx_gap_ms_max: Option<f64>,
    /// DF4: how many receive gaps were ≥ 400 ms.
    pub rx_gaps_400: Option<u32>,
    /// DF4: how many draw gaps were ≥ 400 ms (`gap_ms_max` is the longest).
    pub gaps_400: Option<u32>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reconnect {
    pub code: u16,
    pub reason: String,
    pub down_ms: u64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Net {
    pub kind: Option<String>,
    pub downlink_mbps: Option<f64>,
}

/// Why a text was rejected (the LM6 rule); never logged with the text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rejected(pub &'static str);

fn only_keys(obj: &Map<String, Value>, keys: &[&str]) -> Result<(), Rejected> {
    if obj.keys().any(|k| !keys.contains(&k.as_str())) {
        return Err(Rejected("R4"));
    }
    if keys.iter().any(|k| !obj.contains_key(*k)) {
        return Err(Rejected("R5"));
    }
    Ok(())
}

/// R6 + R7: a non-negative integer no larger than `max`.
fn count(obj: &Map<String, Value>, key: &str, max: u64) -> Result<u64, Rejected> {
    let n = obj[key].as_u64().ok_or(Rejected("R6"))?;
    if n > max {
        return Err(Rejected("R7"));
    }
    Ok(n)
}

/// R8: `null` or a finite number in 0…600 000.
fn ms(obj: &Map<String, Value>, key: &str) -> Result<Option<f64>, Rejected> {
    match &obj[key] {
        Value::Null => Ok(None),
        Value::Number(n) => match n.as_f64() {
            Some(v) if v.is_finite() && (0.0..=600_000.0).contains(&v) => Ok(Some(v)),
            _ => Err(Rejected("R8")),
        },
        _ => Err(Rejected("R8")),
    }
}

/// Validates one phone text against LM6 (R1–R11).
pub fn parse(text: &str) -> Result<ClientStats, Rejected> {
    if text.len() > CLIENT_STATS_MAX_BYTES {
        return Err(Rejected("R1"));
    }
    let value: Value = serde_json::from_str(text).map_err(|_| Rejected("R2"))?;
    let obj = value.as_object().ok_or(Rejected("R2"))?;
    if obj.get("type").and_then(Value::as_str) != Some("client_stats")
        || obj.get("v").and_then(Value::as_u64) != Some(1)
    {
        return Err(Rejected("R3"));
    }
    if obj
        .keys()
        .any(|k| !TOP_KEYS.contains(&k.as_str()) && !OPTIONAL_KEYS.contains(&k.as_str()))
    {
        return Err(Rejected("R4"));
    }
    if TOP_KEYS.iter().any(|k| !obj.contains_key(*k)) {
        return Err(Rejected("R5"));
    }
    let window_ms = count(obj, "window_ms", 600_000)?;
    let frames_rx = count(obj, "frames_rx", 100_000)?;
    let frames_drawn = count(obj, "frames_drawn", 100_000)?;
    let hidden_ms = count(obj, "hidden_ms", 600_000)?;
    let gap_ms_avg = ms(obj, "gap_ms_avg")?;
    let gap_ms_max = ms(obj, "gap_ms_max")?;
    let draw_ms_avg = ms(obj, "draw_ms_avg")?;
    let draw_ms_max = ms(obj, "draw_ms_max")?;
    let optional_ms = |key: &str| match obj.contains_key(key) {
        true => ms(obj, key),
        false => Ok(None),
    };
    let age_ms_avg = optional_ms("age_ms_avg")?;
    let age_ms_max = optional_ms("age_ms_max")?;
    let rx_gap_ms_max = optional_ms("rx_gap_ms_max")?;
    // DF4: integers 0…100 000 when present (R6, R7).
    let optional_count = |key: &str| match obj.contains_key(key) {
        true => count(obj, key, 100_000).map(|n| Some(n as u32)),
        false => Ok(None),
    };
    let rx_gaps_400 = optional_count("rx_gaps_400")?;
    let gaps_400 = optional_count("gaps_400")?;
    let entries = obj["reconnects"].as_array().ok_or(Rejected("R9"))?;
    if entries.len() > 8 {
        return Err(Rejected("R9"));
    }
    let mut reconnects = Vec::with_capacity(entries.len());
    for entry in entries {
        let entry = entry.as_object().ok_or(Rejected("R9"))?;
        only_keys(entry, &RECONNECT_KEYS)?;
        let code = count(entry, "code", 4_999)?;
        let down_ms = count(entry, "down_ms", 86_400_000)?;
        let reason = entry["reason"].as_str().ok_or(Rejected("R10"))?;
        if reason.chars().count() > 32
            || !reason
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | '-'))
        {
            return Err(Rejected("R10"));
        }
        reconnects.push(Reconnect {
            code: code as u16,
            reason: reason.to_owned(),
            down_ms,
        });
    }
    let net = match &obj["net"] {
        Value::Null => None,
        Value::Object(net) => {
            if net.keys().any(|k| !NET_KEYS.contains(&k.as_str())) {
                return Err(Rejected("R4"));
            }
            if NET_KEYS.iter().any(|k| !net.contains_key(*k)) {
                return Err(Rejected("R5"));
            }
            let kind = match &net["type"] {
                Value::Null => None,
                Value::String(s) if NET_TYPES.contains(&s.as_str()) => Some(s.clone()),
                _ => return Err(Rejected("R11")),
            };
            let downlink_mbps = match &net["downlink_mbps"] {
                Value::Null => None,
                Value::Number(n) => match n.as_f64() {
                    Some(v) if v.is_finite() && (0.0..=10_000.0).contains(&v) => Some(v),
                    _ => return Err(Rejected("R11")),
                },
                _ => return Err(Rejected("R11")),
            };
            Some(Net {
                kind,
                downlink_mbps,
            })
        }
        _ => return Err(Rejected("R11")),
    };
    Ok(ClientStats {
        window_ms,
        frames_rx,
        frames_drawn,
        gap_ms_avg,
        gap_ms_max,
        draw_ms_avg,
        draw_ms_max,
        hidden_ms,
        reconnects,
        net,
        age_ms_avg,
        age_ms_max,
        rx_gap_ms_max,
        rx_gaps_400,
        gaps_400,
    })
}

/// One decimal, rounded half away from zero (LM0).
pub(crate) fn dec1(v: f64) -> String {
    let r = (v * 10.0).round() / 10.0;
    format!("{:.1}", if r == 0.0 { 0.0 } else { r })
}

fn dec1_or_dash(v: Option<f64>) -> String {
    v.map_or_else(|| "-".to_owned(), dec1)
}

/// `phone.client_stats viewer= pairing= window_ms= rx= drawn= gap_ms_avg= gap_ms_max= draw_ms_avg=
/// draw_ms_max= hidden_ms= reconnects= closes= net= downlink_mbps= age_ms_avg= age_ms_max= rx_gap_ms_max=
/// rx_gaps_400= gaps_400=` (LM6, LM6a, DF4).
pub fn line(viewer: ViewerId, pairing: i64, stats: &ClientStats) -> String {
    let closes = if stats.reconnects.is_empty() {
        "-".to_owned()
    } else {
        stats
            .reconnects
            .iter()
            .map(|r| {
                let reason = if r.reason.is_empty() {
                    "-"
                } else {
                    r.reason.as_str()
                };
                format!("{}:{}:{reason}", r.code, r.down_ms)
            })
            .collect::<Vec<_>>()
            .join(",")
    };
    let net = stats.net.as_ref();
    format!(
        "phone.client_stats viewer={} pairing={pairing} window_ms={} rx={} drawn={} gap_ms_avg={} gap_ms_max={} \
         draw_ms_avg={} draw_ms_max={} hidden_ms={} reconnects={} closes={closes} net={} downlink_mbps={} \
         age_ms_avg={} age_ms_max={} rx_gap_ms_max={} rx_gaps_400={} gaps_400={}",
        viewer.0,
        stats.window_ms,
        stats.frames_rx,
        stats.frames_drawn,
        dec1_or_dash(stats.gap_ms_avg),
        dec1_or_dash(stats.gap_ms_max),
        dec1_or_dash(stats.draw_ms_avg),
        dec1_or_dash(stats.draw_ms_max),
        stats.hidden_ms,
        stats.reconnects.len(),
        net.and_then(|n| n.kind.as_deref()).unwrap_or("-"),
        dec1_or_dash(net.and_then(|n| n.downlink_mbps)),
        dec1_or_dash(stats.age_ms_avg),
        dec1_or_dash(stats.age_ms_max),
        dec1_or_dash(stats.rx_gap_ms_max),
        stats
            .rx_gaps_400
            .map_or_else(|| "-".to_owned(), |n| n.to_string()),
        stats
            .gaps_400
            .map_or_else(|| "-".to_owned(), |n| n.to_string()),
    )
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    /// Fixture V of CR5·C6.
    fn v() -> Value {
        json!({"type":"client_stats","v":1,"window_ms":10000,"frames_rx":240,"frames_drawn":231,
            "gap_ms_avg":43.3,"gap_ms_max":180.0,"draw_ms_avg":11.2,"draw_ms_max":38.0,"hidden_ms":0,
            "reconnects":[{"code":1006,"reason":"","down_ms":3200}],
            "net":{"type":"wifi","downlink_mbps":9.5}})
    }
    fn with(edit: impl FnOnce(&mut Value)) -> String {
        let mut value = v();
        edit(&mut value);
        value.to_string()
    }

    /// CR5·C6(c): the three accepted shapes keep their values.
    #[test]
    fn cr5_c6c_parse_accepts_the_shape_with_its_values() {
        assert_eq!(
            parse(&v().to_string()),
            Ok(ClientStats {
                window_ms: 10000,
                frames_rx: 240,
                frames_drawn: 231,
                gap_ms_avg: Some(43.3),
                gap_ms_max: Some(180.0),
                draw_ms_avg: Some(11.2),
                draw_ms_max: Some(38.0),
                hidden_ms: 0,
                reconnects: vec![Reconnect {
                    code: 1006,
                    reason: String::new(),
                    down_ms: 3200
                }],
                net: Some(Net {
                    kind: Some("wifi".into()),
                    downlink_mbps: Some(9.5)
                }),
                age_ms_avg: None,
                age_ms_max: None,
                rx_gap_ms_max: None,
                rx_gaps_400: None,
                gaps_400: None,
            })
        );
        let nulls = parse(&with(|v| {
            for k in ["gap_ms_avg", "gap_ms_max", "draw_ms_avg", "draw_ms_max"] {
                v[k] = Value::Null;
            }
            v["reconnects"] = json!([]);
            v["net"] = Value::Null;
        }))
        .unwrap();
        assert_eq!(
            (
                nulls.gap_ms_avg,
                nulls.gap_ms_max,
                nulls.draw_ms_avg,
                nulls.draw_ms_max
            ),
            (None, None, None, None)
        );
        assert_eq!((nulls.reconnects, nulls.net), (vec![], None));
        let null_net = parse(&with(|v| {
            v["net"] = json!({"type":null,"downlink_mbps":null})
        }))
        .unwrap();
        assert_eq!(
            null_net.net,
            Some(Net {
                kind: None,
                downlink_mbps: None
            })
        );
    }

    /// CR5·C6(c): one input per rule R1–R11, each rejected.
    #[test]
    fn cr5_c6c_parse_rejects_each_rule() {
        let r1 = {
            let base = v().to_string();
            let pad = " ".repeat(CLIENT_STATS_MAX_BYTES + 1 - base.len());
            format!("{base}{pad}")
        };
        let cases: Vec<(&str, String)> = vec![
            ("R1", r1),
            ("R2", "[1,2]".into()),
            ("R3", with(|v| v["v"] = json!(2))),
            ("R4", with(|v| v["x"] = json!(1))),
            ("R4 reconnect", with(|v| v["reconnects"][0]["x"] = json!(1))),
            ("R4 net", with(|v| v["net"]["x"] = json!(1))),
            (
                "R5",
                with(|v| {
                    v.as_object_mut().unwrap().remove("hidden_ms");
                }),
            ),
            ("R6", with(|v| v["frames_rx"] = json!(-1))),
            ("R6 fraction", with(|v| v["window_ms"] = json!(10.5))),
            ("R7", with(|v| v["frames_drawn"] = json!(100_001))),
            (
                "R7 code",
                with(|v| v["reconnects"][0]["code"] = json!(5000)),
            ),
            ("R8", with(|v| v["draw_ms_max"] = json!(600_001))),
            ("R8 text", with(|v| v["gap_ms_avg"] = json!("43"))),
            (
                "R9",
                with(|v| v["reconnects"] = json!(vec![v["reconnects"][0].clone(); 9])),
            ),
            ("R9 not array", with(|v| v["reconnects"] = json!({}))),
            (
                "R10",
                with(|v| v["reconnects"][0]["reason"] = json!("going away")),
            ),
            (
                "R10 long",
                with(|v| v["reconnects"][0]["reason"] = json!("a".repeat(33))),
            ),
            ("R11", with(|v| v["net"]["type"] = json!("5g"))),
            (
                "R11 downlink",
                with(|v| v["net"]["downlink_mbps"] = json!(10_001)),
            ),
        ];
        for (rule, text) in cases {
            assert!(parse(&text).is_err(), "{rule} accepted: {text}");
        }
    }

    /// CR6·C11(d): the optional age keys (LM6a): absent, numbers, `null`; R8 applies to them.
    #[test]
    fn cr6_c11d_the_age_keys_are_optional_and_ranged() {
        let tail = |text: &str| {
            let line = line(ViewerId(1), 2, &parse(text).unwrap());
            line[line.find(" age_ms_avg=").unwrap()..line.find(" rx_gap_ms_max=").unwrap()]
                .to_owned()
        };
        assert_eq!(tail(&v().to_string()), " age_ms_avg=- age_ms_max=-");
        assert_eq!(
            tail(&with(|v| {
                v["age_ms_avg"] = json!(80.0);
                v["age_ms_max"] = json!(120.5);
            })),
            " age_ms_avg=80.0 age_ms_max=120.5"
        );
        assert_eq!(
            tail(&with(|v| {
                v["age_ms_avg"] = Value::Null;
                v["age_ms_max"] = Value::Null;
            })),
            " age_ms_avg=- age_ms_max=-"
        );
        for text in [
            with(|v| v["age_ms_avg"] = json!(600_001)),
            with(|v| v["age_ms_max"] = json!(-1)),
            with(|v| v["age_ms_avg"] = json!("x")),
        ] {
            assert!(parse(&text).is_err(), "accepted: {text}");
        }
    }

    /// CR12·C17(b): DF4's three optional keys: given, absent, a count out of range.
    #[test]
    fn cr12_c17b_the_freeze_keys_are_optional_and_ranged() {
        let given = with(|v| {
            v["rx_gap_ms_max"] = json!(500);
            v["rx_gaps_400"] = json!(1);
            v["gaps_400"] = json!(1);
        });
        let first = line(ViewerId(1), 2, &parse(&given).unwrap());
        assert!(
            first.ends_with(" rx_gap_ms_max=500.0 rx_gaps_400=1 gaps_400=1"),
            "{first}"
        );
        let second = line(ViewerId(1), 2, &parse(&v().to_string()).unwrap());
        assert!(
            second.ends_with(" rx_gap_ms_max=- rx_gaps_400=- gaps_400=-"),
            "{second}"
        );
        assert!(parse(&with(|v| v["rx_gaps_400"] = json!(-1))).is_err());
    }
}
