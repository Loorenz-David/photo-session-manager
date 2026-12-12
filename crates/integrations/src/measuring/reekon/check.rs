use psm_core::mechanisms::measuring::cm_from_um;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckArgs {
    pub device: Option<String>,
    pub seconds: u64,
    /// `--request-memory`: also ask the tape for its saved readings (off by default since D45).
    pub request_memory: bool,
}

pub fn parse_args(args: &[&str]) -> Result<CheckArgs, String> {
    let mut out = CheckArgs {
        device: None,
        seconds: 120,
        request_memory: false,
    };
    let mut i = 0;
    while i < args.len() {
        match args[i] {
            "--device" => {
                i += 1;
                let id = args.get(i).ok_or("--device needs an id")?;
                if id.len() != 16
                    || !id
                        .bytes()
                        .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
                {
                    return Err("--device needs 16 lowercase hex digits".into());
                }
                out.device = Some((*id).into());
            }
            "--seconds" => {
                i += 1;
                let n = args.get(i).ok_or("--seconds needs a count")?;
                out.seconds = n.parse().map_err(|_| "--seconds needs a whole number")?;
                if out.seconds == 0 {
                    return Err("--seconds must be at least 1".into());
                }
            }
            "--request-memory" => out.request_memory = true,
            // Before D45 the default asked for the memory; `--no-request` is the default now.
            "--no-request" => out.request_memory = false,
            other => return Err(format!("unknown argument {other}")),
        }
        i += 1;
    }
    Ok(out)
}

pub enum ReportEvent<'a> {
    Reading { uuid: u32, um: i64, stored: bool },
    Repeat { uuid: u32 },
    Status(&'a str),
    Malformed(&'a str),
}
pub fn line(event: ReportEvent<'_>) -> String {
    match event {
        ReportEvent::Reading { uuid, um, stored } => format!(
            "reading uuid={uuid:08x} um={um} cm={} origin={}",
            cm_from_um(um),
            if stored { "stored" } else { "live" }
        ),
        ReportEvent::Repeat { uuid } => format!("repeat uuid={uuid:08x}"),
        ReportEvent::Status(text) => format!("status {text}"),
        ReportEvent::Malformed(detail) => format!("malformed {detail}"),
    }
}
#[derive(Default, Debug, Clone)]
pub struct Counts {
    pub readings: u64,
    pub live: u64,
    pub stored: u64,
    pub repeats: u64,
    pub malformed: u64,
    pub disconnects: u64,
    pub reconnects: u64,
    pub longest_s: f64,
}
pub fn summary(c: &Counts) -> String {
    format!(
        "summary: readings {} (live {}, stored {}), repeats {}, malformed {}, disconnects {}, reconnects {} (longest {:.1} s)",
        c.readings,
        c.live,
        c.stored,
        c.repeats,
        c.malformed,
        c.disconnects,
        c.reconnects,
        c.longest_s
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mt5_c8c_report_lines() {
        assert_eq!(
            line(ReportEvent::Reading {
                uuid: 0x2a,
                um: 1_203_500,
                stored: true
            }),
            "reading uuid=0000002a um=1203500 cm=120 origin=stored"
        );
        assert_eq!(
            line(ReportEvent::Repeat { uuid: 0x2a }),
            "repeat uuid=0000002a"
        );
        assert_eq!(
            line(ReportEvent::Status("Reconnecting…")),
            "status Reconnecting…"
        );
        assert_eq!(
            summary(&Counts {
                readings: 12,
                live: 10,
                stored: 2,
                repeats: 1,
                malformed: 0,
                disconnects: 1,
                reconnects: 1,
                longest_s: 14.2
            }),
            "summary: readings 12 (live 10, stored 2), repeats 1, malformed 0, disconnects 1, reconnects 1 (longest 14.2 s)"
        );
    }
    #[test]
    fn mt5_c8d_arguments() {
        assert!(parse_args(&["--device", "ABC"]).is_err());
        assert!(parse_args(&["--seconds", "0"]).is_err());
        assert_eq!(
            parse_args(&["--device", "0102030405060708", "--seconds", "30"]),
            Ok(CheckArgs {
                device: Some("0102030405060708".into()),
                seconds: 30,
                request_memory: false
            })
        );
    }
}
