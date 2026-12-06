//! The [kerning table][1].
//!
//! [1]: https://learn.microsoft.com/en-us/typography/opentype/spec/kern

pub mod pair;

use crate::Result;
use crate::mapping::{Mapping, Remap};

table! {
    /// A kerning table.
    pub struct Table {
        version: u16 = 0,     // version
        record_count: u16,    // nTables
        #[count(record_count)]
        records: Vec<Record>, // subtables
    }
}

/// A kerning subtable.
#[derive(Clone, Debug)]
pub enum Record {
    /// Format 0.
    Format0(Format0),
    /// Another format, which is kept as is.
    Other(Other),
}

table! {
    @define
    /// A kerning subtable in format 0.
    pub struct Format0 { // KernSubtable
        version: u16,             // version
        size: u16,                // length
        flags: Flags,             // coverage
        pair_count: u16,          // nPairs
        search_range: u16,        // searchRange
        entry_selector: u16,      // entrySelector
        range_shift: u16,         // rangeShift
        pairs: Vec<pair::Record>, // kernPairs
    }
}

table! {
    @define
    /// A kerning subtable in another format.
    pub struct Other { // KernSubtable
        version: u16, // version
        size: u16,    // length
        flags: Flags, // coverage

        data: Vec<u8>,
    }
}

flags! {
    /// Kerning-subtable flags.
    pub struct Flags(u16) {
        0b0000_0000_0000_0001 => is_horizontal,
        0b0000_0000_0000_0010 => has_minimum,
        0b0000_0000_0000_0100 => is_cross_stream,
        0b0000_0000_0000_1000 => is_override,
        0b0000_0000_1111_0000 => is_invalid,
    }
}

impl Format0 {
    /// Create an instance given flags and pairs.
    ///
    /// The pairs are sorted by their glyphs, as the specification prescribes, and the counts and
    /// the search fields are computed. When the subtable is larger than its fields can express,
    /// the length and the search range are truncated and the range shift is capped, as other tools
    /// do, since readers rely on the number of pairs instead.
    pub fn from_pairs<T: IntoIterator<Item = pair::Record>>(
        flags: Flags,
        pairs: T,
    ) -> Result<Self> {
        let mut pairs = pairs.into_iter().collect::<Vec<_>>();
        pairs.sort_by_key(|pair| (pair.left, pair.right));
        let pair_count = match u16::try_from(pairs.len()) {
            Ok(value) => value,
            _ => raise!("found too many pairs for a kerning subtable"),
        };
        let power = match pair_count {
            0 => 0,
            _ => 1usize << pair_count.ilog2(),
        };
        let search_range = 6 * power;
        Ok(Self {
            version: 0,
            size: (14 + 6 * pairs.len()) as u16,
            // The format, which is in the high byte, is zero.
            flags: Flags(flags.0 & 0x00FF),
            pair_count,
            search_range: search_range as u16,
            entry_selector: power.checked_ilog2().unwrap_or(0) as u16,
            range_shift: (6 * pairs.len() - search_range).min(u16::MAX as usize) as u16,
            pairs,
        })
    }
}

impl Flags {
    /// Return the format of the subtable.
    #[inline]
    pub fn format(&self) -> u8 {
        (self.0 >> 8) as u8
    }
}

impl crate::value::Read for Record {
    fn read<T: crate::tape::Read>(tape: &mut T) -> Result<Self> {
        let version = tape.take()?;
        let size = tape.take::<u16>()?;
        let flags = tape.take::<Flags>()?;
        if flags.format() == 0 {
            // The length is ignored, since it overflows in fonts with many pairs, and the number
            // of pairs is relied on instead, as other tools do.
            let pair_count = tape.take::<u16>()?;
            return Ok(Self::Format0(Format0 {
                version,
                size,
                flags,
                pair_count,
                search_range: tape.take()?,
                entry_selector: tape.take()?,
                range_shift: tape.take()?,
                pairs: tape.take_given(pair_count as usize)?,
            }));
        }
        if size < 6 {
            raise!("found a malformed kerning subtable");
        }
        Ok(Self::Other(Other {
            version,
            size,
            flags,
            data: tape.take_bytes(size as usize - 6)?,
        }))
    }
}

impl crate::value::Write for Record {
    fn write<T: crate::tape::Write>(&self, tape: &mut T) -> Result<()> {
        match self {
            Self::Format0(table) => {
                tape.give(&table.version)?;
                tape.give(&table.size)?;
                tape.give(&table.flags)?;
                tape.give(&table.pair_count)?;
                tape.give(&table.search_range)?;
                tape.give(&table.entry_selector)?;
                tape.give(&table.range_shift)?;
                tape.give(&*table.pairs)
            }
            Self::Other(table) => {
                tape.give(&table.version)?;
                tape.give(&table.size)?;
                tape.give(&table.flags)?;
                tape.give_bytes(&table.data)
            }
        }
    }
}

impl Remap for Table {
    fn remap(&mut self, mapping: &Mapping) -> bool {
        self.records.retain_mut(|record| record.remap(mapping));
        true
    }
}

impl Remap for Record {
    fn remap(&mut self, mapping: &Mapping) -> bool {
        // The pairs of dropped glyphs are dropped, and the subtable is dropped if none remains.
        // Subtables in other formats are kept as they are only if glyphs keep their identifiers,
        // since they are not parsed.
        match self {
            Self::Format0(table) => {
                let pairs = table
                    .pairs
                    .iter()
                    .filter_map(|pair| {
                        Some(pair::Record {
                            left: mapping.get(pair.left)?,
                            right: mapping.get(pair.right)?,
                            ..*pair
                        })
                    })
                    .collect::<Vec<_>>();
                if pairs.is_empty() {
                    return false;
                }
                match Format0::from_pairs(table.flags, pairs) {
                    Ok(value) => {
                        *table = Format0 {
                            version: table.version,
                            ..value
                        };
                        true
                    }
                    _ => false,
                }
            }
            Self::Other(_) => mapping.is_identity(),
        }
    }
}

graph! { Record }
