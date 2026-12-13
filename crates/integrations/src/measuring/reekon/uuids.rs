use uuid::Uuid;

pub const SYNC: Uuid = Uuid::from_u128(0x43744f76_de4d_4b05_a14a_0c133a785d8e);
pub const COMM: Uuid = Uuid::from_u128(0x6f0b2d1e_99e2_4ef4_bfab_70a5f3890f32);
pub const PROTOCOL_VERSION: Uuid = Uuid::from_u128(0x2731f0a6_c56c_4da8_85bd_a586145ad952);
pub const BATTERY_SERVICE: Uuid = Uuid::from_u128(0x0000180f_0000_1000_8000_00805f9b34fb);
pub const BATTERY_LEVEL: Uuid = Uuid::from_u128(0x00002a19_0000_1000_8000_00805f9b34fb);
pub const SERIAL_NUMBER: Uuid = Uuid::from_u128(0x00002a25_0000_1000_8000_00805f9b34fb);
pub const FIRMWARE_REVISION: Uuid = Uuid::from_u128(0x00002a26_0000_1000_8000_00805f9b34fb);
pub const HID_SERVICE: Uuid = Uuid::from_u128(0x00001812_0000_1000_8000_00805f9b34fb);
