use util::mask;

use crate::io::shared::{self, BufferProgress};

pub struct BitReader {
    buffer: Vec<u32>,
    bits_acc: usize,
}

impl BitReader {
    pub fn new(buffer: Vec<u32>) -> Self {
        let bits_acc: usize = 0;
        BitReader { buffer, bits_acc }
    }

    pub fn read(&mut self, field_len: usize) -> u32 {
        let prog = shared::BufferProgress::calc(self.bits_acc, &field_len);

        if prog.ovf_len > 0 {
            self.read_ovf(&prog)
        } else {
            self.bits_acc += field_len;
            (self.buffer[prog.ind] >> prog.ofs) & mask(&field_len)
        }
    }

    fn read_ovf(&mut self, prog: &BufferProgress) -> u32 {
        let field_len = prog.rem_len + prog.ovf_len;

        let rem = (self.buffer[prog.ind] >> prog.ofs) & mask(&prog.rem_len);
        let ovf = {
            let len = if prog.ovf_len > 8 { 8 } else { prog.ovf_len };
            self.buffer[prog.ind + 1] & mask(&len)
        };
        let merge = (ovf << prog.rem_len) | rem;

        let read_len = if prog.ovf_len > 8 { prog.rem_len + 8 } else { field_len };
        self.bits_acc += read_len;

        if prog.ovf_len > 8 {
            let field_rem_len = field_len - read_len;
            let prog = shared::BufferProgress::calc(self.bits_acc, &field_rem_len);
            (self.read_ovf(&prog) << read_len) | merge
        } else {
            merge
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::{BitField, BitReader, BitWriter};

    fn t_reads_match(fields: &Vec<&BitField>) -> Result<(), String> {
        fn log(msg: &str) { println!("(T) t_reads_match: {msg}") }

        let mut writer = BitWriter::new();

        for field in fields.iter() {
            writer.write(field);
        }

        let mut reader = BitReader::new(writer.into_buffer());

        let field_reads: Vec<u32> = fields
            .iter()
            .map(|field| reader.read(field.len))
            .collect();

        let all_reads_match = fields
            .iter()
            .enumerate()
            .all(|(ind, field)| {
                let field_read = field_reads[ind];
                let matches = field.val == field_read;
                if !matches {
                    log(&format!(
                        "field #{ind}: read ({field_read}) != orig ({})",
                        field.val
                    ));
                } else {
                    log(&format!(
                        "field #{ind}: read ({field_read}) == orig ({})",
                        field.val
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
        let health = BitField { val: 5, len: 3 };
        let player_ct = BitField { val: 9, len: 4 };
        let is_jumping = BitField { val: 1, len: 1 };

        let fields = vec![&health, &player_ct, &is_jumping];

        t_reads_match(&fields)
    }

    #[test]
    fn read_overflow() -> Result<(), String> {
        let health = BitField { val: 2, len: 3 };
        let rockets = BitField { val: 4, len: 3 };
        let player_ct = BitField { val: 12, len: 4 };
        let keys = BitField { val: 1, len: 3 };
        let time = BitField { val: 16, len: 5 };
        let is_foe = BitField { val: 1, len: 1 };

        let fields = vec![&health, &rockets, &player_ct, &keys, &time, &is_foe];

        t_reads_match(&fields)
    }

    #[test]
    fn read_super_overflow_v1() -> Result<(), String> {
        let health = BitField { val: 2, len: 3 };
        let rockets = BitField { val: 4, len: 3 };
        let player_ct = BitField { val: 12, len: 4 };
        let keys = BitField { val: 1, len: 3 };
        let time = BitField { val: 16, len: 5 };
        let is_foe = BitField { val: 1, len: 1 };
        let exp = BitField { val: 9842952, len: 24 };

        let fields = vec![&health, &rockets, &player_ct, &keys, &time, &is_foe, &exp];

        t_reads_match(&fields)
    }

    #[test]
    fn read_misc_super_overflow_v2() -> Result<(), String> {
        let health = BitField { val: 2, len: 3 };
        let rockets = BitField { val: 4, len: 3 };
        let player_ct = BitField { val: 12, len: 4 };
        let keys = BitField { val: 1, len: 3 };
        let time = BitField { val: 16, len: 5 };
        let is_foe = BitField { val: 1, len: 1 };
        let exp = BitField { val: 9842952, len: 24 };
        let age = BitField { val: 24, len: 7 };
        let year = BitField { val: 7076, len: 13 };
        let is_premium = BitField { val: 0, len: 1 };
        let boss = BitField { val: 41, len: 31 };
        let is_lucky = BitField { val: 1, len: 1 };

        let fields = vec![
            &health,
            &rockets,
            &player_ct,
            &keys,
            &time,
            &is_foe,
            &exp,
            &age,
            &year,
            &is_premium,
            &boss,
            &is_lucky,
        ];

        t_reads_match(&fields)
    }

    #[test]
    fn read_misc_0() -> Result<(), String> {
        let fields = vec![&BitField { val: 0, len: 1 }];
        t_reads_match(&fields)
    }

    #[test]
    fn read_misc_u32() -> Result<(), String> {
        let fields = vec![&BitField { val: 20, len: 32 }];
        t_reads_match(&fields)
    }
}
