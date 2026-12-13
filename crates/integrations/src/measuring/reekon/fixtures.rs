//! Byte fixtures for the REEKON T1M adapter, each built byte by byte from the SDK facts recorded in
//! `docs/intention/evidence/reekon_t1m.md` (S-numbers in the comments). Never captured from a
//! device. Compiled for this crate's tests and, behind the `test-fixtures` feature, for testkit.
use super::advert::Advert;
use super::uuids::BATTERY_SERVICE;

/// A Comm message (S12, S25): opcode uint32 little-endian, data_len uint32 little-endian, then
/// the data; one message per notification.
pub fn message(opcode: u32, data: &[u8]) -> Vec<u8> {
    let mut bytes = Vec::new();
    bytes.extend(opcode.to_le_bytes());
    bytes.extend((data.len() as u32).to_le_bytes());
    bytes.extend(data);
    bytes
}

/// A tape item (opcode 13 = 12 + type 1; S13, S15, S26, S32): 34 data bytes, type 1 @0, uuid
/// uint32 LE @1, position_um int32 LE @8, flags uint16 LE @16 with the item masks REL 0x0001,
/// CENTER 0x0002, MEASURE BACK 0x0004 (S16, S27); every byte a figure does not list is 0 (S26).
pub fn tape_item(uuid: u32, position_um: i32, flags: u16) -> Vec<u8> {
    let mut data = [0; 34];
    data[0] = 1;
    data[1..5].copy_from_slice(&uuid.to_le_bytes());
    data[8..12].copy_from_slice(&position_um.to_le_bytes());
    data[16..18].copy_from_slice(&flags.to_le_bytes());
    message(13, &data)
}

/// The legacy twin (opcode 4, S14, S32: 24 data bytes). The decoder never reads its body, so the
/// body is 24 zero bytes (the uuid's place in it is not among the recorded facts).
pub fn legacy() -> Vec<u8> {
    message(4, &[0; 24])
}

/// REEKON manufacturer data as btleplug hands it over (S2, S31, master plan §7.4: the company id
/// 0x0DF4 is the map key and removed from the bytes): device_type (S3), then the 8 device_id
/// bytes least significant first (S2: little-endian; S4: written most significant first).
pub fn manufacturer(device_type: u8, device_id_le: [u8; 8]) -> Vec<u8> {
    let mut bytes = vec![device_type];
    bytes.extend(device_id_le);
    bytes
}

/// The scan result of a T1M in APP mode (S2, S28): local name, REEKON manufacturer data and,
/// when given, the battery service data (`0F 18` then the percent, S2).
pub fn tape_advert(
    peer: &str,
    device_type: u8,
    device_id_le: [u8; 8],
    battery: Option<u8>,
) -> Advert {
    let mut a = Advert {
        peer: peer.into(),
        local_name: Some("REEKON T1M".into()),
        ..Default::default()
    };
    a.manufacturer
        .insert(0x0df4, manufacturer(device_type, device_id_le));
    if let Some(percent) = battery {
        a.service_data.insert(BATTERY_SERVICE, vec![percent]);
    }
    a
}

/// MT5·C3(a)'s advert: device_type `device_type`, device_id 0102030405060708 (sent 08 07 … 01,
/// S2, S31), battery 0x52 = 82 % (S2).
pub fn advert(device_type: u8) -> Advert {
    tape_advert("", device_type, [8, 7, 6, 5, 4, 3, 2, 1], Some(0x52))
}
