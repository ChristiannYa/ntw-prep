// 1 byte used
struct BitMaskLight {
    flag: u8,
}

// 8 bytes used
struct BitMaskHeavy {
    flag1: bool,
    flag2: bool,
    flag3: bool,
    flag4: bool,
    flag5: bool,
    flag6: bool,
    flag7: bool,
    flag8: bool,
}

mod flag {
    pub const F1: u8 = 0x01; // 0000 0001
    pub const F2: u8 = 0x02; // 0000 0010
    pub const F3: u8 = 0x04; // 0000 0100
    pub const F4: u8 = 0x08; // 0000 1000
    pub const F5: u8 = 0x10; // 0001 0000
    pub const F6: u8 = 0x20; // 0010 0000
    pub const F7: u8 = 0x40; // 0100 0000
    pub const F8: u8 = 0x80; // 1000 0000
}

fn get_bits(val: &u8) -> String { format!("{:08b}", val) }

fn main() {
    println!("Size of BitMask: {}\n", std::mem::size_of::<BitMaskLight>());

    // ----------------------
    // Case A: Grouping flags
    // ----------------------
    println!("--- CASE A ---");

    let bitmask_a: u8 = flag::F1 | flag::F3 | flag::F7;
    println!("bitmask_a: {}", get_bits(&bitmask_a));

    println!("Is `bitmask_a` flag #2 set: {}", bitmask_a & flag::F2 != 0);
    println!("Is `bitmask_a` flag #3 set: {}", bitmask_a & flag::F3 != 0);
    println!("Is `bitmask_a` flag #7 set: {}\n", bitmask_a & flag::F7 != 0);

    // -----------------------------
    // Case B: Individual flag check
    // -----------------------------
    println!("--- CASE B ---");

    let mut bitmask_b: u8 = 0; // all flags OFF
    println!("`bitmask_b` (ori): {}", get_bits(&bitmask_b));

    bitmask_b |= flag::F1; // Turn Flag1 ON
    bitmask_b |= flag::F3; // Turn Flag3 ON

    bitmask_b &= !flag::F1; // Turn Flag1 OFF
    bitmask_b ^= flag::F1; // TOGGLE (sets it back to ON)

    println!("`bitmask_b` (fin): {}", get_bits(&bitmask_b));
}
