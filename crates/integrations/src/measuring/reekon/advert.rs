use super::uuids::{BATTERY_SERVICE, HID_SERVICE};
use psm_core::domain::tape::TapeCandidate;
use std::collections::HashMap;
use uuid::Uuid;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Advert {
    pub peer: String,
    pub local_name: Option<String>,
    pub manufacturer: HashMap<u16, Vec<u8>>,
    pub service_data: HashMap<Uuid, Vec<u8>>,
    pub services: Vec<Uuid>,
}

pub fn is_keyboard_mode(name: &str, services: &[Uuid]) -> bool {
    let name = name.trim_end_matches('\0');
    name.ends_with(" [HID]") || (name.starts_with("REEKON") && services.contains(&HID_SERVICE))
}

pub fn candidate_of(advert: &Advert) -> Option<TapeCandidate> {
    let name = advert
        .local_name
        .as_deref()
        .unwrap_or("")
        .trim_end_matches('\0');
    if is_keyboard_mode(name, &advert.services) {
        return Some(TapeCandidate {
            device_id: None,
            name: name.into(),
            model: None,
            battery: None,
            keyboard_mode: true,
        });
    }
    let bytes = advert.manufacturer.get(&0x0df4)?;
    if bytes.len() < 9 {
        return None;
    }
    let model = match bytes[0] {
        2 => "T1M 16 ft",
        3 => "T1M 25 ft",
        _ => return None,
    };
    let device_id = bytes[1..9]
        .iter()
        .rev()
        .map(|b| format!("{b:02x}"))
        .collect();
    Some(TapeCandidate {
        device_id: Some(device_id),
        name: if name.is_empty() {
            model.into()
        } else {
            name.into()
        },
        model: Some(model.into()),
        battery: advert
            .service_data
            .get(&BATTERY_SERVICE)
            .and_then(|b| b.first())
            .copied(),
        keyboard_mode: false,
    })
}

pub fn firmware_at_least(text: &str, required: (u32, u32, u32)) -> Option<bool> {
    let rest = text.strip_prefix('V')?;
    let parts: Vec<_> = rest.split('.').collect();
    if parts.len() != 3 {
        return None;
    }
    let version = (
        parts[0].parse().ok()?,
        parts[1].parse().ok()?,
        parts[2].parse().ok()?,
    );
    Some(version >= required)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::measuring::reekon::{fixtures::advert, uuids::*};
    #[test]
    fn mt5_c3a_manufacturer_and_battery() {
        let expected = TapeCandidate {
            device_id: Some("0102030405060708".into()),
            name: "REEKON T1M".into(),
            model: Some("T1M 16 ft".into()),
            battery: Some(82),
            keyboard_mode: false,
        };
        assert_eq!(candidate_of(&advert(2)), Some(expected.clone()));
        // S28: the name padded with 0x00 to 16 bytes gives the same candidate.
        let mut padded = advert(2);
        padded.local_name = Some("REEKON T1M\0\0\0\0\0\0".into());
        assert_eq!(candidate_of(&padded), Some(expected));
    }
    #[test]
    fn mt5_c3b_reject_wrong_manufacturer() {
        assert_eq!(
            candidate_of(&advert(3)).unwrap().model.as_deref(),
            Some("T1M 25 ft")
        );
        let mut a = advert(2);
        a.manufacturer.get_mut(&0x0df4).unwrap().pop();
        assert_eq!(candidate_of(&a), None);
        assert_eq!(candidate_of(&advert(1)), None);
        assert_eq!(candidate_of(&advert(5)), None);
        let mut a = advert(2);
        let bytes = a.manufacturer.remove(&0x0df4).unwrap();
        a.manufacturer.insert(0x004c, bytes);
        assert_eq!(candidate_of(&a), None);
    }
    #[test]
    fn mt5_c3c_keyboard_mode() {
        let a = Advert {
            local_name: Some("REEKON T1M [HID]\0\0".into()),
            ..Default::default()
        };
        assert_eq!(
            candidate_of(&a),
            Some(TapeCandidate {
                device_id: None,
                name: "REEKON T1M [HID]".into(),
                model: None,
                battery: None,
                keyboard_mode: true
            })
        );
        let a = Advert {
            local_name: Some("REEKON T1M".into()),
            services: vec![HID_SERVICE],
            ..Default::default()
        };
        assert_eq!(
            candidate_of(&a),
            Some(TapeCandidate {
                device_id: None,
                name: "REEKON T1M".into(),
                model: None,
                battery: None,
                keyboard_mode: true
            })
        );
        let a = Advert {
            local_name: Some("Magic Keyboard".into()),
            services: vec![HID_SERVICE],
            ..Default::default()
        };
        assert_eq!(candidate_of(&a), None);
    }
    #[test]
    fn mt5_c3d_firmware_version() {
        let req = (1, 5, 0);
        assert_eq!(firmware_at_least("V1.5.0", req), Some(true));
        assert_eq!(firmware_at_least("V1.10.0", req), Some(true));
        assert_eq!(firmware_at_least("V1.4.9", req), Some(false));
        assert_eq!(firmware_at_least("1.5", req), None);
        assert_eq!(firmware_at_least("", req), None);
    }
    #[test]
    fn mt5_c3e_uuid_constants() {
        assert_eq!(SYNC.to_string(), "43744f76-de4d-4b05-a14a-0c133a785d8e");
        assert_eq!(COMM.to_string(), "6f0b2d1e-99e2-4ef4-bfab-70a5f3890f32");
        assert_eq!(
            PROTOCOL_VERSION.to_string(),
            "2731f0a6-c56c-4da8-85bd-a586145ad952"
        );
        assert_eq!(
            BATTERY_SERVICE.to_string(),
            "0000180f-0000-1000-8000-00805f9b34fb"
        );
        assert_eq!(
            BATTERY_LEVEL.to_string(),
            "00002a19-0000-1000-8000-00805f9b34fb"
        );
        assert_eq!(
            SERIAL_NUMBER.to_string(),
            "00002a25-0000-1000-8000-00805f9b34fb"
        );
        assert_eq!(
            FIRMWARE_REVISION.to_string(),
            "00002a26-0000-1000-8000-00805f9b34fb"
        );
    }
}
