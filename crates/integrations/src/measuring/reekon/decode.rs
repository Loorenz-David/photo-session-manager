use psm_core::domain::tape::TapeModes;

pub const REQUEST_UNSYNCED: [u8; 8] = [5, 0, 0, 0, 0, 0, 0, 0];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Item {
    pub tape_uuid: u32,
    pub length_um: i64,
    pub flags: TapeModes,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Decoded {
    Item(Item),
    Ignored,
    Malformed(String),
}

fn detail(bytes: &[u8]) -> String {
    let opcode = bytes
        .get(..4)
        .map(|v| u32::from_le_bytes(v.try_into().unwrap()));
    let len = bytes
        .get(4..8)
        .map(|v| u32::from_le_bytes(v.try_into().unwrap()));
    let hex = bytes
        .iter()
        .take(64)
        .map(|b| format!("{b:02x}"))
        .collect::<String>();
    format!(
        "opcode={} len={} hex={hex}",
        opcode.map_or("-".into(), |n| n.to_string()),
        len.map_or("-".into(), |n| n.to_string())
    )
}

pub fn decode(bytes: &[u8]) -> Decoded {
    if bytes.len() < 8 {
        return Decoded::Malformed(detail(bytes));
    }
    let opcode = u32::from_le_bytes(bytes[..4].try_into().unwrap());
    let len = u32::from_le_bytes(bytes[4..8].try_into().unwrap()) as usize;
    if len != bytes.len() - 8 {
        return Decoded::Malformed(detail(bytes));
    }
    if opcode != 13 {
        return Decoded::Ignored;
    }
    let data = &bytes[8..];
    if len < 34 || data[0] != 1 {
        return Decoded::Malformed(detail(bytes));
    }
    let tape_uuid = u32::from_le_bytes(data[1..5].try_into().unwrap());
    let length_um = i32::from_le_bytes(data[8..12].try_into().unwrap()) as i64;
    let mask = u16::from_le_bytes(data[16..18].try_into().unwrap());
    Decoded::Item(Item {
        tape_uuid,
        length_um,
        flags: TapeModes {
            relative: mask & 1 != 0,
            center: mask & 2 != 0,
            from_back: mask & 4 != 0,
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::measuring::reekon::fixtures::{legacy, message, tape_item};

    #[test]
    fn mt5_c1a_item_fields() {
        // S12, S15, S16, S26, S27: opcode, 34-byte item, position and item masks.
        assert_eq!(
            decode(&tape_item(0x12345678, 1_203_500, 5)),
            Decoded::Item(Item {
                tape_uuid: 0x12345678,
                length_um: 1_203_500,
                flags: TapeModes {
                    relative: true,
                    center: false,
                    from_back: true
                }
            })
        );
    }
    #[test]
    fn mt5_c1b_signed_position() {
        assert_eq!(
            decode(&tape_item(0x12345678, -2_500, 2)),
            Decoded::Item(Item {
                tape_uuid: 0x12345678,
                length_um: -2_500,
                flags: TapeModes {
                    relative: false,
                    center: true,
                    from_back: false
                }
            })
        );
    }
    #[test]
    fn mt5_c1c_extension() {
        let mut bytes = tape_item(0x12345678, 1_203_500, 5);
        bytes[4..8].copy_from_slice(&40u32.to_le_bytes());
        bytes.extend([0xff; 6]);
        assert_eq!(decode(&bytes), decode(&tape_item(0x12345678, 1_203_500, 5)));
    }
    #[test]
    fn mt5_c1d_t1r_mask_ignored() {
        assert_eq!(
            decode(&tape_item(1, 1, 8)),
            Decoded::Item(Item {
                tape_uuid: 1,
                length_um: 1,
                flags: TapeModes::default()
            })
        );
    }
    #[test]
    fn mt5_c2a_legacy_ignored() {
        // S14: the legacy twin (opcode 4, 24 data bytes) is dropped, never Malformed.
        assert_eq!(decode(&legacy()), Decoded::Ignored);
    }
    #[test]
    fn mt5_c2b_other_opcodes_ignored() {
        // S12, S13: opcodes 14–24 are other item types (34 bytes here), 0 is NOP, 99 unknown.
        assert_eq!(decode(&message(14, &[0; 34])), Decoded::Ignored);
        assert_eq!(decode(&message(24, &[0; 34])), Decoded::Ignored);
        assert_eq!(decode(&message(0, &[])), Decoded::Ignored);
        assert_eq!(decode(&message(99, &[7; 3])), Decoded::Ignored);
    }
    #[test]
    fn mt5_c2c_malformed() {
        // 7 bytes: no data_len field.
        assert_eq!(
            decode(&[0x0d, 0, 0, 0, 0x22, 0, 0]),
            Decoded::Malformed("opcode=13 len=- hex=0d000000220000".into())
        );
        let item = tape_item(0x12345678, 1_203_500, 5);
        // data_len 34 but 33 data bytes follow.
        assert_eq!(
            decode(&item[..41]),
            Decoded::Malformed(
                "opcode=13 len=34 hex=0d0000002200000001785634120000002c5d1200000000000500000000000000000000000000000000".into()
            )
        );
        // A consistent data_len of 33: shorter than a tape item (S32).
        let mut len33 = item[..41].to_vec();
        len33[4] = 33;
        assert_eq!(
            decode(&len33),
            Decoded::Malformed(
                "opcode=13 len=33 hex=0d0000002100000001785634120000002c5d1200000000000500000000000000000000000000000000".into()
            )
        );
        // Opcode 13 whose item type byte is 2 (S26: tape = 1).
        let mut type2 = item;
        type2[8] = 2;
        assert_eq!(
            decode(&type2),
            Decoded::Malformed(
                "opcode=13 len=34 hex=0d0000002200000002785634120000002c5d120000000000050000000000000000000000000000000000".into()
            )
        );
    }
    #[test]
    fn mt5_c2d_unsynced_bytes() {
        // S24: opcode 5, data_len 0, both uint32 little-endian.
        assert_eq!(REQUEST_UNSYNCED, [0x05, 0, 0, 0, 0, 0, 0, 0]);
    }
}
