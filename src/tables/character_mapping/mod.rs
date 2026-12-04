//! The [character-to-glyph mapping][1].
//!
//! [1]: https://learn.microsoft.com/en-us/typography/opentype/spec/cmap

pub mod encoding;
pub mod group;
pub mod selector;
pub mod sequence;

use crate::Result;

/// A character-to-glyph mapping.
#[derive(Clone, Debug)]
pub struct Table {
    pub header: Header,
    pub records: Vec<Record>,
    pub encodings: Vec<encoding::Record>,
}

table! {
    @write
    /// The header of a character-to-glyph mapping.
    #[derive(Copy)]
    pub Header {
        version     (u16) = { 0 }, // version
        table_count (u16), // numTables
    }
}

table! {
    @write
    /// A record of a character-to-glyph mapping.
    #[derive(Copy)]
    pub Record {
        platform_id (u16), // platformID
        encoding_id (u16), // encodingID
        offset      (u32), // offset
    }
}

impl Table {
    /// Select the encoding preferable for mapping characters to glyphs.
    ///
    /// Unicode encodings with the full repertoire are preferred to those limited to the Basic
    /// Multilingual Plane, which are preferred to Windows Symbol, which is preferred to anything
    /// else. Ties are broken by the order of appearance.
    pub fn select(&self) -> Result<&encoding::Record> {
        let candidate = self
            .records
            .iter()
            .zip(self.encodings.iter())
            .filter_map(|(record, encoding)| {
                rank(record.platform_id, record.encoding_id, encoding).map(|rank| (rank, encoding))
            })
            .min_by_key(|(rank, _)| *rank);
        match candidate {
            Some((_, encoding)) => Ok(encoding),
            _ => raise!("found no known character-to-glyph encoding"),
        }
    }
}

impl crate::value::Read for Table {
    fn read<T: crate::tape::Read>(tape: &mut T) -> Result<Self> {
        let position = tape.position()?;
        let header = tape.take::<Header>()?;
        let mut records = vec![];
        for _ in 0..header.table_count {
            records.push(tape.take::<Record>()?);
        }
        let mut encodings = vec![];
        for record in records.iter() {
            tape.jump(position + record.offset as u64)?;
            encodings.push(tape.take()?);
        }
        Ok(Table {
            header,
            records,
            encodings,
        })
    }
}

impl crate::value::Write for Table {
    fn write<T: crate::tape::Write>(&self, tape: &mut T) -> Result<()> {
        // The count and the offsets are computed, and identical encodings are written once.
        if self.records.len() != self.encodings.len() {
            raise!("found a malformed character-to-glyph mapping");
        }
        let count = match u16::try_from(self.records.len()) {
            Ok(value) => value,
            _ => raise!("found too many encodings in a character-to-glyph mapping"),
        };
        let mut data: Vec<Vec<u8>> = vec![];
        let mut positions: Vec<usize> = vec![];
        let mut offsets = Vec::with_capacity(self.encodings.len());
        let mut offset = 4 + 8 * self.records.len();
        for encoding in self.encodings.iter() {
            let value = crate::value::Write::to_bytes(encoding)?;
            match data.iter().position(|other| *other == value) {
                Some(index) => offsets.push(positions[index]),
                _ => {
                    offsets.push(offset);
                    positions.push(offset);
                    offset += value.len();
                    data.push(value);
                }
            }
        }
        if offset > u32::MAX as usize {
            raise!("found too large a character-to-glyph mapping");
        }
        tape.give(&self.header.version)?;
        tape.give(&count)?;
        for (record, offset) in self.records.iter().zip(offsets) {
            tape.give(&record.platform_id)?;
            tape.give(&record.encoding_id)?;
            tape.give(&(offset as u32))?;
        }
        for value in data {
            tape.give_bytes(&value)?;
        }
        Ok(())
    }
}

fn rank(platform_id: u16, encoding_id: u16, encoding: &encoding::Record) -> Option<usize> {
    let full = match encoding {
        encoding::Record::Format0(_)
        | encoding::Record::Format4(_)
        | encoding::Record::Format6(_) => false,
        encoding::Record::Format12(_) => true,
        // Other formats support neither characters nor mapping.
        _ => return None,
    };
    let value = match (platform_id, encoding_id) {
        // Unicode with the full repertoire goes first.
        (0, _) | (3, 1) | (3, 10) if full => 0,
        // Unicode limited to the Basic Multilingual Plane goes second.
        (0, _) | (3, 1) | (3, 10) => 1,
        // Windows Symbol goes third.
        (3, 0) => 2,
        // Anything else, such as Macintosh, is the last resort.
        _ => 3,
    };
    Some(value)
}
