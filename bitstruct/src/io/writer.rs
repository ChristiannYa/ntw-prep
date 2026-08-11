use super::shared;
use crate::io::BitField;
use util::mask;

pub struct BitWriter {
    buffer: Vec<u32>,
    bits_acc: usize,
}

impl BitWriter {
    pub fn new() -> Self {
        let buffer: Vec<u32> = vec![];
        let bits_acc = 0;
        BitWriter { buffer, bits_acc }
    }

    pub fn write(&mut self, field: &BitField) {
        assert!(field.len > 0, "field length cannot be 0");

        let prog = shared::BufferProgress::calc(self.bits_acc, &field.len);

        // New byte allocation needed
        if prog.ind >= self.buffer.len() {
            self.buffer.push(0)
        }

        // Overflow
        if field.len > prog.rem_len {
            self.write_ovf(field, &prog);
        } else {
            self.buffer[prog.ind] |= field.val << prog.ofs;
            self.bits_acc += field.len;
        }
    }

    fn write_ovf(&mut self, field: &BitField, prog: &shared::BufferProgress) {
        let field_rem = field.val & mask(&prog.rem_len);
        let field_ovf = (field.val >> prog.rem_len) & mask(&prog.ovf_len);

        let write_len = if prog.ovf_len > 8 { prog.rem_len } else { field.len };

        self.buffer[prog.ind] |= field_rem << prog.ofs;
        self.bits_acc += write_len;

        // Super overflow
        if prog.ovf_len > 8 {
            let field = BitField { val: field_ovf, len: prog.ovf_len };
            let prog = shared::BufferProgress::calc(self.bits_acc, &field.len);
            self.buffer.push(0);
            self.write_ovf(&field, &prog);
        } else {
            self.buffer.push(field_ovf);
        }
    }

    pub fn into_buffer(self) -> Vec<u32> { self.buffer }
}

impl Default for BitWriter {
    fn default() -> Self { Self::new() }
}

#[cfg(test)]
mod tests {
    use super::*;
    use util::split_into_bytes;

    fn t_write_fields(writer: &mut BitWriter, fields: &[BitField]) -> String {
        fn log(msg: &str) { println!("(T) write_fields: {msg}") }

        let mut bits_acc_str: String = String::from("");

        for field in fields {
            let field_as_bits_str =
                format!("{val:0len$b}", val = field.val, len = field.len);

            log(&format!(
                "field as bits: {field_as_bits_str}, bits acc (cur): {}",
                split_into_bytes(&bits_acc_str)
            ));

            bits_acc_str.insert_str(0, &field_as_bits_str);
            writer.write(field);

            log(&format!("bits acc (new): {}\n", split_into_bytes(&bits_acc_str)));
        }

        split_into_bytes(&bits_acc_str)
    }

    #[test]
    fn write_v1() -> Result<(), String> {
        let mut writer = BitWriter::new();

        let health = BitField { val: 5, len: 3 };
        let player_ct = BitField { val: 9, len: 4 };
        let is_jumping = BitField { val: 1, len: 1 };

        let fields = [is_jumping, health, player_ct];

        let field_writes_resl = &t_write_fields(&mut writer, &fields);

        let expect = split_into_bytes(&format!("{:08b}", writer.buffer[0]));

        if *field_writes_resl == expect {
            Ok(())
        } else {
            Err(format!("'{field_writes_resl}' does not match '{expect}'"))
        }
    }

    #[test]
    fn write_v2() -> Result<(), String> {
        let mut writer = BitWriter::new();

        let health = BitField { val: 5, len: 3 };
        let player_ct = BitField { val: 9, len: 4 };
        let is_jumping = BitField { val: 1, len: 1 };

        let fields = [health, player_ct, is_jumping];

        let byte_write_resl = &t_write_fields(&mut writer, &fields);

        let expect = split_into_bytes(&format!("{:08b}", writer.buffer[0]));

        if *byte_write_resl == expect {
            Ok(())
        } else {
            Err(format!("'{byte_write_resl}' does not match '{expect}'"))
        }
    }

    #[test]
    fn write_buffer() -> Result<(), String> {
        let mut writer = BitWriter::new();

        let is_jumping = BitField { val: 1, len: 1 };
        let health = BitField { val: 5, len: 3 };
        let player_ct = BitField { val: 9, len: 4 };
        let level = BitField { val: 2, len: 4 };
        let mana = BitField { val: 11, len: 4 };
        let rockets = BitField { val: 2, len: 3 };
        let is_hit = BitField { val: 0, len: 1 };
        let is_foe = BitField { val: 1, len: 1 };
        let keys = BitField { val: 4, len: 3 };

        let fields = [
            is_jumping, health, player_ct, level, mana, rockets, is_hit, is_foe, keys,
        ];

        let bytes_write_resl = t_write_fields(&mut writer, &fields);

        let byte_1 = format!("{:08b}", writer.buffer[0]);
        let byte_2 = format!("{:08b}", writer.buffer[1]);
        let byte_3 = format!("{:08b}", writer.buffer[2]);

        let expect = split_into_bytes(&format!("{byte_3}{byte_2}{byte_1}"));

        if bytes_write_resl == expect {
            Ok(())
        } else {
            println!("{:?}", bytes_write_resl);
            println!("{:?}", expect);
            Err(String::from("Buffers do not match"))
        }
    }

    #[test]
    fn write_overflow() -> Result<(), String> {
        let mut writer = BitWriter::new();

        let health = BitField { val: 2, len: 3 };
        let rockets = BitField { val: 4, len: 3 };
        let player_ct = BitField { val: 12, len: 4 };
        let keys = BitField { val: 1, len: 3 };
        let time = BitField { val: 16, len: 5 };
        let is_foe = BitField { val: 1, len: 1 };

        let fields = [health, rockets, player_ct, keys, time, is_foe];

        let field_writes_resl = t_write_fields(&mut writer, &fields);

        let expect = {
            let byte_1 = format!("{:08b}", writer.buffer[0]);
            let byte_2 = format!("{:08b}", writer.buffer[1]);
            let byte_3 = format!("{:03b}", writer.buffer[2]);
            split_into_bytes(&format!("{byte_3}{byte_2}{byte_1}"))
        };

        if field_writes_resl == expect {
            Ok(())
        } else {
            println!("test result  : {:?}", field_writes_resl);
            println!("writer result: {:?}", expect);
            Err(String::from("Buffers do not match"))
        }
    }

    #[test]
    fn write_super_overflow() -> Result<(), String> {
        let mut writer = BitWriter::new();

        let health = BitField { val: 2, len: 3 };
        let rockets = BitField { val: 4, len: 3 };
        let player_ct = BitField { val: 12, len: 4 };
        let keys = BitField { val: 1, len: 3 };
        let time = BitField { val: 16, len: 5 };
        let is_foe = BitField { val: 1, len: 1 };
        let exp = BitField { val: 9842952, len: 24 };

        let fields = [health, rockets, player_ct, keys, time, is_foe, exp];

        let field_writes_resl = t_write_fields(&mut writer, &fields);

        let expect = {
            let byte_1 = format!("{:08b}", writer.buffer[0]);
            let byte_2 = format!("{:08b}", writer.buffer[1]);
            let byte_3 = format!("{:08b}", writer.buffer[2]);
            let byte_4 = format!("{:08b}", writer.buffer[3]);
            let byte_5 = format!("{:08b}", writer.buffer[4]);
            let byte_6 = format!("{:03b}", writer.buffer[5]);
            split_into_bytes(&format!(
                "{byte_6}{byte_5}{byte_4}{byte_3}{byte_2}{byte_1}"
            ))
        };

        if field_writes_resl == expect {
            Ok(())
        } else {
            println!("test result  : {:?}", field_writes_resl);
            println!("writer result: {:?}", expect);
            Err(String::from("Buffers do not match"))
        }
    }
}
