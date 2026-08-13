use crate::io::{FieldName, PacketSchema};

#[derive(Debug)]
pub struct BufferProgress {
    /// Current byte index
    pub ind: usize,

    /// Current byte offset
    pub ofs: usize,

    /// Current byte remaining length
    pub rem_len: usize,

    /// Current byte overflow length
    pub ovf_len: usize,
}

impl BufferProgress {
    pub fn calc(bits_acc: usize, field_len: &usize) -> Self {
        let ind = bits_acc / 8;
        let ofs = bits_acc % 8;
        let rem_len = 8 - ofs;
        let ovf_len = field_len.saturating_sub(rem_len);
        BufferProgress { ind, ofs, rem_len, ovf_len }
    }
}

impl<'a> PacketSchema<'a> {
    fn pos_of(&self, field_name: &FieldName) -> Option<usize> {
        let mut field_pos = 0;
        for (field_iter_name, field_iter_len) in self.fields {
            if *field_iter_name == *field_name {
                return Some(field_pos);
            }
            field_pos += field_iter_len;
        }
        None
    }

    pub fn find_field_or_panic(&self, field_name: &FieldName) -> &(FieldName, usize) {
        let Some(val) = self
            .fields
            .iter()
            .find(|(field_iter_name, _)| *field_iter_name == *field_name)
        else {
            panic!("Field '{:?}' not found", field_name);
        };

        &val
    }
}
