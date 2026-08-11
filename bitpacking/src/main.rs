use util::mask;

fn fmt_bits(val: &u32) -> String {
    let fmt = format!("{:08b}", val);
    format!("{} {}", &fmt[..4], &fmt[4..])
}

fn main() {
    // Single byte for 3 values
    let mut packet: u32 = 0;

    // 1 bit: 0 | 1 (true or false)
    let is_jumping: u32 = 1; // 0001 -> needs 1 bit,  pos 0

    // 3 bits: from 0 to 7
    let health: u32 = 5; // 0101 -> needs 3 bits, pos 1

    // 4 bits: from 0 to 15 (16 total)
    let player_ct: u32 = 9; // 1001 -> needs 4 bits, pos 4

    // -----------------------------
    // PACK: Seed values into packet
    // -----------------------------

    println!("--- PACK: Seed values into packet ---");

    println!("packing: `is_jumping`, bits: {:01b}", is_jumping);
    println!("packet (cur): {}", fmt_bits(&packet));
    packet |= is_jumping;
    println!("packet (new): {}\n", fmt_bits(&packet));

    println!("packing `health`, bits: {:03b}", health);
    println!("packet (cur): {}", fmt_bits(&packet));
    packet |= health << 1;
    println!("packet (new): {}\n", fmt_bits(&packet));

    println!("packing: `player_ct`, bits: {:04b}", player_ct);
    println!("packet (cur): {}", fmt_bits(&packet));
    packet |= player_ct << 4;
    println!("packet (new): {}\n", fmt_bits(&packet));

    // --------------------------------
    // GAME LOGIC: Modify packet values
    // --------------------------------

    println!("--- GAME LOGIC: Modify packet values ---");

    packet &= !(0x1u32 << 0);
    println!("`is_jumping` reset: {}", fmt_bits(&packet));
    let is_jumping_upd: u32 = 0;
    packet |= is_jumping_upd;
    println!("`is_jumping` updat: {}\n", fmt_bits(&packet));

    packet &= !(0x5u32 << 1);
    println!("`health` reset: {}", fmt_bits(&packet));
    let health_upd: u32 = 7;
    packet |= health_upd << 1;
    println!("`health` updat: {}\n", fmt_bits(&packet));

    packet &= !(0x9u32 << 4);
    println!("`player_ct` reset: {}", fmt_bits(&packet));
    let player_ct_upd: u32 = 10;
    packet |= player_ct_upd << 4;
    println!("`player_ct` updat: {}\n", fmt_bits(&packet));

    // --------------------------
    // UNPACK: Read packed values
    // --------------------------

    println!("--- UNPACK: Read packed values ---");

    let is_jumping_read: u32 = (packet >> 0) & mask(&1);
    println!("`is_jumping_read`: {:01b}", is_jumping_read);

    let health_read = (packet >> 1) & mask(&4);
    println!("`health_read`: {:03b}", health_read);

    let player_ct_read = (packet >> 4) & mask(&4);
    println!("`player_ct_read`: {:04b}", player_ct_read);
}
