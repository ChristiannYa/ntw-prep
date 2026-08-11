mod reader;
mod shared;
mod writer;

use std::collections::HashMap;

pub use reader::BitReader;
pub use writer::BitWriter;

pub struct BitField {
    val: u32,
    len: usize,
}

pub struct PacketSchema {
    fields: HashMap<FieldName, FieldMeta>,
}

pub struct FieldMeta {
    len: usize,
    pos: usize,
}

pub enum FieldName {
    IsJumping,
    IsPremium,
    IsFriendly,
    IsLucky,
    RocketsCount,
    PlayerCount,
    KeysCount,
    Health,
    Time24,
    Exp,
    Age,
    Year,
    Boss,
}
