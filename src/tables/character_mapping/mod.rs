//! The [character-to-glyph mapping][1].
//!
//! [1]: https://learn.microsoft.com/en-us/typography/opentype/spec/cmap

pub mod encoding;
pub mod group;
pub mod selector;
pub mod sequence;

use bytewise::offset::Offset32;

use crate::Result;
use crate::mapping::{Mapping, Remap};

table! {
    /// A character-to-glyph mapping.
    pub struct Table { // Header
        version: u16 = 0,     // version
        record_count: u16,    // numTables
        #[count(record_count)]
        records: Vec<Record>, // encodingRecords
    }
}

table! {
    /// A record of a character-to-glyph mapping.
    pub struct Record { // EncodingRecord
        platform_id: u16,                     // platformID
        encoding_id: u16,                     // encodingID
        encoding: Offset32<encoding::Record>, // subtableOffset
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
            .filter_map(|record| {
                let encoding = &*record.encoding;
                rank(record.platform_id, record.encoding_id, encoding).map(|rank| (rank, encoding))
            })
            .min_by_key(|(rank, _)| *rank);
        match candidate {
            Some((_, encoding)) => Ok(encoding),
            _ => raise!("found no known character-to-glyph encoding"),
        }
    }
}

impl Remap for Table {
    fn remap(&mut self, mapping: &Mapping) -> bool {
        self.records
            .retain_mut(|record| record.encoding.remap(mapping));
        true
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
