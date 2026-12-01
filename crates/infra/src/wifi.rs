//! The Mac's own Wi-Fi link (CR5 LM3), read passively from CoreWLAN: nothing is sent, no admin
//! rights, no Location prompt. Only the interface name, RSSI, noise, transmit rate and channel
//! are read; `ssid`, `bssid`, `hardwareAddress` and `countryCode` are never called.

/// CoreWLAN's raw values (`CWInterface`); `channel` = `wlanChannel`'s
/// (`channelNumber`, `channelBand`, `channelWidth`), `None` when the interface has no channel.
#[derive(Clone, Debug, PartialEq)]
pub struct WifiReading {
    pub interface: String,
    pub rssi: i64,
    pub noise: i64,
    pub transmit_rate: f64,
    pub channel: Option<(i64, i64, i64)>,
}

/// `[[CWWiFiClient sharedWiFiClient] interface]`; `None` when the Mac has no Wi-Fi interface.
#[cfg(target_os = "macos")]
pub fn wifi_reading() -> Option<WifiReading> {
    use objc2::msg_send;
    use objc2::rc::{Retained, autoreleasepool};
    use objc2::runtime::{AnyClass, AnyObject};
    use objc2_foundation::NSString;

    #[link(name = "CoreWLAN", kind = "framework")]
    unsafe extern "C" {}

    autoreleasepool(|_| {
        let class = AnyClass::get(c"CWWiFiClient")?;
        // SAFETY: the selectors and their return types are CoreWLAN's public API
        // (`+sharedWiFiClient`, `-interface`, `-interfaceName`, `-rssiValue`, `-noiseMeasurement`,
        // `-transmitRate`, `-wlanChannel`, `-channelNumber`, `-channelBand`, `-channelWidth`);
        // every object is used inside this autorelease pool only.
        unsafe {
            let client: Option<Retained<AnyObject>> = msg_send![class, sharedWiFiClient];
            let client = client?;
            let interface: Option<Retained<AnyObject>> = msg_send![&*client, interface];
            let interface = interface?;
            let name: Option<Retained<NSString>> = msg_send![&*interface, interfaceName];
            let name = name?.to_string();
            let rssi: isize = msg_send![&*interface, rssiValue];
            let noise: isize = msg_send![&*interface, noiseMeasurement];
            let transmit_rate: f64 = msg_send![&*interface, transmitRate];
            let channel: Option<Retained<AnyObject>> = msg_send![&*interface, wlanChannel];
            let channel = channel.map(|c| {
                let number: isize = msg_send![&*c, channelNumber];
                let band: isize = msg_send![&*c, channelBand];
                let width: isize = msg_send![&*c, channelWidth];
                (number as i64, band as i64, width as i64)
            });
            Some(WifiReading {
                interface: name,
                rssi: rssi as i64,
                noise: noise as i64,
                transmit_rate,
                channel,
            })
        }
    })
}

#[cfg(not(target_os = "macos"))]
pub fn wifi_reading() -> Option<WifiReading> {
    None
}
