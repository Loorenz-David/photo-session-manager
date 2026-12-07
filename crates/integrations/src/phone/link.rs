//! CR5 LM3 (`master_plan_corrections.md` §5 LM): the Mac's own network link for the live
//! measurements. The phone server writes `live.link …` every `report` while live view runs or a
//! phone is open, and names the interface each peer is reached through (`via`). Only interface
//! names are logged: never an address, SSID, BSSID or MAC address.
use std::net::IpAddr;

pub use psm_infra::net::Interface;

/// Where the link values come from (`SystemLink` in the app, a fake in tests).
pub trait LinkProbe: Send + Sync {
    fn sample(&self) -> LinkSample;
    fn interfaces(&self) -> Vec<Interface>;
}

/// One reading of the Mac's link.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LinkSample {
    pub wifi: Option<WifiSample>,
    /// Wired interfaces carrying a private IPv4, in `getifaddrs` order.
    pub wired: Vec<String>,
}

/// The Wi-Fi interface's values; a value macOS does not give is `None` (logged `-`).
#[derive(Clone, Debug, PartialEq)]
pub struct WifiSample {
    pub interface: String,
    pub rssi_dbm: Option<i32>,
    pub noise_dbm: Option<i32>,
    pub tx_mbps: Option<f64>,
    pub channel: Option<u32>,
    pub band: Option<Band>,
    pub width_mhz: Option<u32>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Band {
    Ghz2_4,
    Ghz5,
    Ghz6,
}

/// The real Mac: CoreWLAN (`psm_infra::wifi`) and `getifaddrs` (`psm_infra::net::interfaces`).
pub struct SystemLink;

impl LinkProbe for SystemLink {
    fn sample(&self) -> LinkSample {
        let wifi = psm_infra::wifi::wifi_reading().map(wifi_sample);
        let wifi_name = wifi.as_ref().map(|w| w.interface.clone());
        LinkSample {
            wired: wired(&psm_infra::net::interfaces(), wifi_name.as_deref()),
            wifi,
        }
    }
    fn interfaces(&self) -> Vec<Interface> {
        psm_infra::net::interfaces()
    }
}

/// CoreWLAN's raw values → the sample (LM3: 0 or an unknown code → absent).
fn wifi_sample(r: psm_infra::wifi::WifiReading) -> WifiSample {
    let nonzero = |v: i64| (v != 0).then(|| i32::try_from(v).ok()).flatten();
    let (channel, band, width_mhz) = match r.channel {
        None => (None, None, None),
        Some((number, band, width)) => (
            (number > 0).then(|| u32::try_from(number).ok()).flatten(),
            match band {
                1 => Some(Band::Ghz2_4),
                2 => Some(Band::Ghz5),
                3 => Some(Band::Ghz6),
                _ => None,
            },
            match width {
                1 => Some(20),
                2 => Some(40),
                3 => Some(80),
                4 => Some(160),
                _ => None,
            },
        ),
    };
    WifiSample {
        interface: r.interface,
        rssi_dbm: nonzero(r.rssi),
        noise_dbm: nonzero(r.noise),
        tx_mbps: (r.transmit_rate.is_finite() && r.transmit_rate > 0.0).then_some(r.transmit_rate),
        channel,
        band,
        width_mhz,
    }
}

/// LM3 `wired`: up and running, Ethernet, not loopback, a private IPv4, not the Wi-Fi interface;
/// each name once, in list order.
fn wired(interfaces: &[Interface], wifi: Option<&str>) -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    for i in interfaces {
        if i.running
            && i.ethernet
            && !i.loopback
            && i.ipv4.is_private()
            && Some(i.name.as_str()) != wifi
            && !names.contains(&i.name)
        {
            names.push(i.name.clone());
        }
    }
    names
}

/// The interface a peer is reached through: the first (list order) whose network holds the peer's
/// IPv4 address (an IPv4-mapped IPv6 counts as IPv4); no match or another IPv6 → `unknown`.
pub fn via(peer: IpAddr, interfaces: &[Interface]) -> String {
    let v4 = match peer {
        IpAddr::V4(v4) => Some(v4),
        IpAddr::V6(v6) => v6.to_ipv4_mapped(),
    };
    v4.and_then(|ip| {
        let ip = u32::from(ip);
        interfaces.iter().find(|i| {
            let mask = u32::from(i.netmask);
            ip & mask == u32::from(i.ipv4) & mask
        })
    })
    .map_or_else(|| "unknown".to_owned(), |i| i.name.clone())
}

/// `live.link wifi= rssi= noise= tx_mbps= channel= band= width_mhz= wired= camera=` (LM3).
pub fn link_line(sample: &LinkSample, camera: &str) -> String {
    fn or_dash<T: std::fmt::Display>(v: Option<T>) -> String {
        v.map_or_else(|| "-".to_owned(), |v| v.to_string())
    }
    let wifi = sample.wifi.as_ref();
    let wired = if sample.wired.is_empty() {
        "none".to_owned()
    } else {
        sample.wired.join("+")
    };
    format!(
        "live.link wifi={} rssi={} noise={} tx_mbps={} channel={} band={} width_mhz={} wired={wired} camera={camera}",
        wifi.map_or("none", |w| w.interface.as_str()),
        or_dash(wifi.and_then(|w| w.rssi_dbm)),
        or_dash(wifi.and_then(|w| w.noise_dbm)),
        or_dash(wifi.and_then(|w| w.tx_mbps).map(|t| t.round() as i64)),
        or_dash(wifi.and_then(|w| w.channel)),
        or_dash(wifi.and_then(|w| w.band).map(|b| match b {
            Band::Ghz2_4 => "2.4",
            Band::Ghz5 => "5",
            Band::Ghz6 => "6",
        })),
        or_dash(wifi.and_then(|w| w.width_mhz)),
    )
}

#[cfg(test)]
mod tests {
    use std::net::Ipv4Addr;

    use super::*;

    fn interface(name: &str, ipv4: [u8; 4], netmask: [u8; 4]) -> Interface {
        Interface {
            name: name.into(),
            ipv4: Ipv4Addr::from(ipv4),
            netmask: Ipv4Addr::from(netmask),
            loopback: name == "lo0",
            ethernet: name != "lo0",
            running: true,
        }
    }

    /// CR5·C3(e): the interface holding the peer's network, in list order; else `unknown`.
    #[test]
    fn cr5_c3e_via_names_the_interface_holding_the_peer() {
        let interfaces = [
            interface("lo0", [127, 0, 0, 1], [255, 0, 0, 0]),
            interface("en0", [192, 168, 1, 10], [255, 255, 255, 0]),
            interface("en7", [10, 0, 0, 5], [255, 0, 0, 0]),
        ];
        let peers = [
            "192.168.1.40",
            "10.2.3.4",
            "127.0.0.1",
            "172.16.0.9",
            "::ffff:192.168.1.40",
            "fe80::1",
        ];
        let got: Vec<String> = peers
            .iter()
            .map(|p| via(p.parse().unwrap(), &interfaces))
            .collect();
        assert_eq!(got, ["en0", "en7", "lo0", "unknown", "en0", "unknown"]);
    }
}
