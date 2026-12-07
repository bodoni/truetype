use crate::glyph::{Mapping, Remap};
use crate::tables::kerning::{Format0, Record, Table, pair};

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
