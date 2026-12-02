//! The variation selectors.

use crate::tables::character_mapping::sequence;
use crate::{Result, u24};

table! {
    @define
    /// A variation selector.
    pub Record { // VariationSelector
        character                   (u24), // varSelector
        default_sequence_offset     (u32), // defaultUVSOffset
        non_default_sequence_offset (u32), // nonDefaultUVSOffset

        default_sequences     (Option<sequence::Default>   ),
        non_default_sequences (Option<sequence::NonDefault>),
    }
}

impl crate::value::Read for Record {
    fn read<T: crate::tape::Read>(tape: &mut T) -> Result<Self> {
        Ok(Self {
            character: tape.take()?,
            default_sequence_offset: tape.take()?,
            non_default_sequence_offset: tape.take()?,
            default_sequences: None,
            non_default_sequences: None,
        })
    }
}

#[cfg(test)]
mod tests {
    use std::io::Cursor;

    use super::Record;
    use crate::tape::Read;
    use crate::u24;

    macro_rules! ok(($result:expr) => ($result.unwrap()));

    #[test]
    fn record_read() {
        let mut tape = Cursor::new(vec![
            0x02u8, 0x01, 0xFF, 0x00, 0x02, 0x01, 0xFF, 0xAA, 0x02, 0x01, 0xFF,
        ]);
        let record = ok!(tape.take::<Record>());
        assert_eq!(record.character, u24(0x0201FF));
        assert_eq!(record.default_sequence_offset, 0x000201FF);
        assert_eq!(record.non_default_sequence_offset, 0xAA0201FF);
    }
}
