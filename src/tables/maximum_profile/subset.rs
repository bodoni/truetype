use crate::glyph::{Mapping, Remap};
use crate::tables::maximum_profile::Table;

impl Remap for Table {
    fn remap(&mut self, mapping: &Mapping) -> bool {
        // The number of glyphs is that up to the largest new identifier. The other values of
        // version 1 are maxima, which stay valid as glyphs are dropped.
        let count = mapping
            .iter()
            .map(|(_, glyph_id)| glyph_id as usize + 1)
            .max()
            .unwrap_or(0);
        let glyph_count = match self {
            Table::Version0(value) => &mut value.glyph_count,
            Table::Version1(value) => &mut value.glyph_count,
        };
        *glyph_count = count as u16;
        count > 0
    }
}
