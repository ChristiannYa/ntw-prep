use util::mask;

use crate::io::{FieldName, PacketSchema, shared::BufferProgress};

pub struct BitReader<'a> {
    packet_schema: &'a PacketSchema<'a>,
    buffer: Vec<u8>,
    bits_acc: usize,
}

impl<'a> BitReader<'a> {
    pub fn new(buffer: Vec<u8>, packet_schema: &'a PacketSchema) -> Self {
        let bits_acc: usize = 0;
        BitReader { packet_schema, buffer, bits_acc }
    }

    pub fn read(&mut self, field_name: &FieldName) -> u32 {
        let (_, field_len) = self
            .packet_schema
            .find_field_or_panic(field_name);

        let prog = BufferProgress::calc(self.bits_acc, field_len);

        if prog.ovf_len > 0 {
            self.read_ovf(&prog)
        } else {
            self.bits_acc += field_len;
            ((self.buffer[prog.ind] >> prog.ofs) as u32) & mask(field_len)
        }
    }

    fn read_ovf(&mut self, prog: &BufferProgress) -> u32 {
        let rem = ((self.buffer[prog.ind] >> prog.ofs) as u32) & mask(&prog.rem_len);
        let ovf = {
            let len = if prog.ovf_len > 8 { 8 } else { prog.ovf_len };
            (self.buffer[prog.ind + 1] as u32) & mask(&len)
        };
        let merge = (ovf << prog.rem_len) | rem;
        let field_len = prog.rem_len + prog.ovf_len;

        if prog.ovf_len > 8 {
            let read_len = prog.rem_len + 8;

            self.bits_acc += read_len;

            let prog = {
                let field_len = field_len - read_len;
                BufferProgress::calc(self.bits_acc, &field_len)
            };

            (self.read_ovf(&prog) << read_len) | merge
        } else {
            self.bits_acc += field_len;
            merge
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::{
        BitReader, BitWriter,
        io::{FieldName, PacketSchema},
    };

    fn t_reads_match(
        field_schemas: &[(FieldName, usize)],
        field_values: &[(FieldName, u32)],
    ) -> Result<(), String> {
        fn log(msg: &str) { println!("(T) t_reads_match: {msg}") }

        let schema = PacketSchema::build(field_schemas)?;
        let mut writer = BitWriter::new(&schema);

        for (field_name, field_val) in field_values.iter() {
            writer.write(field_name, field_val);
        }

        let buffer = writer.into_buffer();
        let mut reader = BitReader::new(buffer, &schema);

        let field_reads: Vec<u32> = field_values
            .iter()
            .map(|(field_name, _)| reader.read(field_name))
            .collect();

        let all_reads_match =
            field_values
                .iter()
                .enumerate()
                .all(|(ind, (_, field_val))| {
                    let field_read = field_reads[ind];
                    let matches = *field_val == field_read;
                    if !matches {
                        log(&format!(
                            "field #{ind}: read ({field_read}) != orig ({})",
                            field_val
                        ));
                    } else {
                        log(&format!(
                            "field #{ind}: read ({field_read}) == orig ({})",
                            field_val
                        ));
                    }
                    matches
                });

        if all_reads_match {
            Ok(())
        } else {
            Err(String::from("One or more reads do not match"))
        }
    }

    #[test]
    fn read_base() -> Result<(), String> {
        let field_schemas = &[
            (FieldName::Health, 3),
            (FieldName::PlayerCount, 4),
            (FieldName::IsJumping, 1),
        ];

        let field_values = &[
            (FieldName::Health, 5),
            (FieldName::PlayerCount, 9),
            (FieldName::IsJumping, 1),
        ];

        t_reads_match(field_schemas, field_values)
    }

    #[test]
    fn read_overflow() -> Result<(), String> {
        let field_schemas = &[
            (FieldName::Health, 3),
            (FieldName::RocketsCount, 3),
            (FieldName::PlayerCount, 4),
            (FieldName::KeysCount, 3),
            (FieldName::Time24, 5),
            (FieldName::IsFriendly, 1),
        ];

        let field_values = &[
            (FieldName::Health, 2),
            (FieldName::RocketsCount, 4),
            (FieldName::PlayerCount, 12),
            (FieldName::KeysCount, 1),
            (FieldName::Time24, 16),
            (FieldName::IsFriendly, 0),
        ];

        t_reads_match(field_schemas, field_values)
    }

    #[test]
    fn read_super_overflow_v1() -> Result<(), String> {
        let field_schemas = &[
            (FieldName::Health, 3),
            (FieldName::RocketsCount, 3),
            (FieldName::PlayerCount, 4),
            (FieldName::KeysCount, 3),
            (FieldName::Time24, 5),
            (FieldName::IsFriendly, 1),
            (FieldName::Exp, 24),
        ];

        let field_values = &[
            (FieldName::Health, 2),
            (FieldName::RocketsCount, 4),
            (FieldName::PlayerCount, 12),
            (FieldName::KeysCount, 1),
            (FieldName::Time24, 16),
            (FieldName::IsFriendly, 1),
            (FieldName::Exp, 9842952),
        ];

        t_reads_match(field_schemas, field_values)
    }

    #[test]
    fn read_misc_super_overflow_v2() -> Result<(), String> {
        let field_schemas = &[
            (FieldName::Health, 3),
            (FieldName::RocketsCount, 3),
            (FieldName::PlayerCount, 4),
            (FieldName::KeysCount, 3),
            (FieldName::Time24, 5),
            (FieldName::IsFriendly, 1),
            (FieldName::Exp, 24),
            (FieldName::Age, 7),
            (FieldName::Year, 13),
            (FieldName::IsPremium, 1),
            (FieldName::Boss, 31),
            (FieldName::IsLucky, 1),
        ];

        let field_values = &[
            (FieldName::Health, 2),
            (FieldName::RocketsCount, 4),
            (FieldName::PlayerCount, 12),
            (FieldName::KeysCount, 1),
            (FieldName::Time24, 16),
            (FieldName::IsFriendly, 1),
            (FieldName::Exp, 9842952),
            (FieldName::Age, 24),
            (FieldName::Year, 7076),
            (FieldName::IsPremium, 0),
            (FieldName::Boss, 41),
            (FieldName::IsLucky, 1),
        ];

        t_reads_match(field_schemas, field_values)
    }

    #[test]
    fn read_misc_0() -> Result<(), String> {
        let field_schemas = &[(FieldName::IsFriendly, 1)];
        let field_values = &[(FieldName::IsFriendly, 0)];

        t_reads_match(field_schemas, field_values)
    }

    #[test]
    fn read_misc_u8() -> Result<(), String> {
        let field_schemas = &[(FieldName::Boss, 32)];
        let field_values = &[(FieldName::Boss, 20)];

        t_reads_match(field_schemas, field_values)
    }
}
