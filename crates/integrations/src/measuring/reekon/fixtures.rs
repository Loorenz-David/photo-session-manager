use super::advert::Advert;
use super::uuids::BATTERY_SERVICE;

pub fn message(opcode: u32, data: &[u8]) -> Vec<u8> {
    // S12: opcode and data length are uint32 little-endian, followed by data.
    let mut bytes = Vec::new();
    bytes.extend(opcode.to_le_bytes());
    bytes.extend((data.len() as u32).to_le_bytes());
    bytes.extend(data);
    bytes
}
pub fn tape_item(uuid: u32, position_um: i32, flags: u16) -> Vec<u8> {
    // S15, S26, S32: 34-byte tape item, type 1, uuid at 1, position at 8, flags at 16.
    let mut data = [0; 34];
    data[0] = 1;
    data[1..5].copy_from_slice(&uuid.to_le_bytes());
    data[8..12].copy_from_slice(&position_um.to_le_bytes());
    data[16..18].copy_from_slice(&flags.to_le_bytes());
    message(13, &data)
}
pub fn advert(device_type: u8) -> Advert {
    // S2, S31: btleplug strips company ID; device id is least significant byte first.
    let mut a = Advert { local_name: Some("REEKON T1M".into()), ..Default::default() };
    a.manufacturer.insert(0x0df4, vec![device_type, 8, 7, 6, 5, 4, 3, 2, 1]);
    a.service_data.insert(BATTERY_SERVICE, vec![0x52]);
    a
}
