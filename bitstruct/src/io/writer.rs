use crate::io::{FieldName, PacketSchema, shared::BufferProgress};
use util::mask;

pub struct BitWriter<'a> {
    packet_schema: &'a PacketSchema<'a>,
    buffer: Vec<u8>,
    bits_acc: usize,
}

impl<'a> BitWriter<'a> {
    pub fn new(packet_schema: &'a PacketSchema) -> Self {
        let buffer: Vec<u8> = vec![];
        let bits_acc = 0;
        BitWriter { packet_schema, buffer, bits_acc }
    }

    pub fn write(&mut self, field_name: &FieldName, field_val: &u32) {
        let (_, field_len) = self
            .packet_schema
            .find_field_or_panic(field_name);

        let prog = BufferProgress::calc(self.bits_acc, field_len);

        // New byte allocation needed
        if prog.ind >= self.buffer.len() {
            self.buffer.push(0)
        }

        // Overflow
        if *field_len > prog.rem_len {
            self.write_ovf(field_val, field_len, &prog);
        } else {
            self.buffer[prog.ind] |= (*field_val as u8) << prog.ofs;
            self.bits_acc += field_len;
        }
    }

    fn write_ovf(
        &mut self,
        field_val: &u32,
        field_len: &usize,
        prog: &BufferProgress,
    ) {
        let field_rem = (field_val & mask(&prog.rem_len)) as u8;
        let field_ovf = (field_val >> prog.rem_len) & mask(&prog.ovf_len);

        self.buffer[prog.ind] |= field_rem << prog.ofs;

        // Super overflow
        if prog.ovf_len > 8 {
            self.bits_acc += prog.rem_len;
            self.buffer.push(0);

            let prog_ovf_len = prog.ovf_len;
            let prog = BufferProgress::calc(self.bits_acc, &prog_ovf_len);
            self.write_ovf(&field_ovf, &prog_ovf_len, &prog);
        } else {
            self.bits_acc += field_len;
            self.buffer.push(field_ovf as u8);
        }
    }

    pub fn into_buffer(self) -> Vec<u8> { self.buffer }
}

#[cfg(test)]
mod tests {

    use crate::io::FieldName;

    use super::*;
    use util::split_into_bytes;

    fn t_write_fields(writer: &mut BitWriter, fields: &[(FieldName, u32)]) -> String {
        fn log(msg: &str) { println!("(T) write_fields: {msg}") }

        let mut bits_acc_str: String = String::from("");

        for (field_name, field_val) in fields.iter() {
            let (_, field_len) = writer
                .packet_schema
                .find_field_or_panic(field_name);

            let field_as_bits_str = format!("{field_val:0field_len$b}");

            log(&format!(
                "field as bits: {field_as_bits_str}, bits acc (cur): {}",
                split_into_bytes(&bits_acc_str)
            ));

            bits_acc_str.insert_str(0, &field_as_bits_str);
            writer.write(field_name, field_val);

            log(&format!("bits acc (new): {}\n", split_into_bytes(&bits_acc_str)));
        }

        split_into_bytes(&bits_acc_str)
    }

    #[test]
    fn write_v1() -> Result<(), String> {
        let schema = PacketSchema::build(&[
            (FieldName::Health, 3),
            (FieldName::PlayerCount, 4),
            (FieldName::IsJumping, 1),
        ])?;

        let mut writer = BitWriter::new(&schema);

        let field_writes_resl = {
            let values = &[
                (FieldName::Health, 5),
                (FieldName::PlayerCount, 9),
                (FieldName::IsJumping, 1),
            ];
            t_write_fields(&mut writer, values)
        };

        let expect = split_into_bytes(&format!("{:08b}", writer.buffer[0]));

        if *field_writes_resl == expect {
            Ok(())
        } else {
            Err(format!("'{field_writes_resl}' does not match '{expect}'"))
        }
    }

    #[test]
    fn write_v2() -> Result<(), String> {
        let schema = PacketSchema::build(&[
            (FieldName::Health, 3),
            (FieldName::PlayerCount, 4),
            (FieldName::IsJumping, 1),
        ])?;

        let mut writer = BitWriter::new(&schema);

        let byte_write_resl = {
            let values = &[
                (FieldName::Health, 5),
                (FieldName::PlayerCount, 9),
                (FieldName::IsJumping, 1),
            ];
            t_write_fields(&mut writer, values)
        };

        let expect = split_into_bytes(&format!("{:08b}", writer.buffer[0]));

        if *byte_write_resl == expect {
            Ok(())
        } else {
            Err(format!("'{byte_write_resl}' does not match '{expect}'"))
        }
    }

    #[test]
    fn write_buffer() -> Result<(), String> {
        let schema = PacketSchema::build(&[
            (FieldName::IsJumping, 1),
            (FieldName::Health, 3),
            (FieldName::PlayerCount, 4),
            (FieldName::Level, 4),
            (FieldName::Mana, 4),
            (FieldName::RocketsCount, 3),
            (FieldName::IsHit, 1),
            (FieldName::IsFriendly, 1),
            (FieldName::KeysCount, 3),
        ])?;

        let mut writer = BitWriter::new(&schema);

        let field_writes_resl = {
            let values = &[
                (FieldName::IsJumping, 1),
                (FieldName::Health, 5),
                (FieldName::PlayerCount, 9),
                (FieldName::Level, 2),
                (FieldName::Mana, 11),
                (FieldName::RocketsCount, 2),
                (FieldName::IsHit, 0),
                (FieldName::IsFriendly, 0),
                (FieldName::KeysCount, 4),
            ];
            t_write_fields(&mut writer, values)
        };

        let byte_1 = format!("{:08b}", writer.buffer[0]);
        let byte_2 = format!("{:08b}", writer.buffer[1]);
        let byte_3 = format!("{:08b}", writer.buffer[2]);

        let expect = split_into_bytes(&format!("{byte_3}{byte_2}{byte_1}"));

        if field_writes_resl == expect {
            Ok(())
        } else {
            println!("Test:   {:?}", field_writes_resl);
            println!("Buffer: {:?}", expect);
            Err(String::from("Buffers do not match"))
        }
    }

    #[test]
    fn write_overflow() -> Result<(), String> {
        let schema = PacketSchema::build(&[
            (FieldName::Health, 3),
            (FieldName::RocketsCount, 3),
            (FieldName::PlayerCount, 4),
            (FieldName::KeysCount, 3),
            (FieldName::Time24, 5),
            (FieldName::IsFriendly, 1),
        ])?;

        let mut writer = BitWriter::new(&schema);

        let field_writes_resl = {
            let values = &[
                (FieldName::Health, 2),
                (FieldName::RocketsCount, 4),
                (FieldName::PlayerCount, 12),
                (FieldName::KeysCount, 1),
                (FieldName::Time24, 16),
                (FieldName::IsFriendly, 0),
            ];
            t_write_fields(&mut writer, values)
        };

        let expect = {
            let byte_1 = format!("{:08b}", writer.buffer[0]);
            let byte_2 = format!("{:08b}", writer.buffer[1]);
            let byte_3 = format!("{:03b}", writer.buffer[2]);
            split_into_bytes(&format!("{byte_3}{byte_2}{byte_1}"))
        };

        if field_writes_resl == expect {
            Ok(())
        } else {
            println!("Test  : {:?}", field_writes_resl);
            println!("Buffer: {:?}", expect);
            Err(String::from("Buffers do not match"))
        }
    }

    #[test]
    fn write_super_overflow() -> Result<(), String> {
        let schema = PacketSchema::build(&[
            (FieldName::Health, 3),
            (FieldName::RocketsCount, 3),
            (FieldName::PlayerCount, 4),
            (FieldName::KeysCount, 3),
            (FieldName::Time24, 5),
            (FieldName::IsFriendly, 1),
            (FieldName::Exp, 24),
        ])?;

        let mut writer = BitWriter::new(&schema);

        let field_writes_resl = {
            let values = &[
                (FieldName::Health, 2),
                (FieldName::RocketsCount, 4),
                (FieldName::PlayerCount, 12),
                (FieldName::KeysCount, 1),
                (FieldName::Time24, 16),
                (FieldName::IsFriendly, 1),
                (FieldName::Exp, 9842952),
            ];
            t_write_fields(&mut writer, values)
        };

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
            println!("Test  : {:?}", field_writes_resl);
            println!("Buffer: {:?}", expect);
            Err(String::from("Buffers do not match"))
        }
    }
}
