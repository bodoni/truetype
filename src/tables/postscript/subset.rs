use crate::glyph::{Mapping, Remap};
use crate::q32;
use crate::tables::postscript::{CUSTOM, Table, Version2};

impl Remap for Table {
    fn remap(&mut self, mapping: &Mapping) -> bool {
        // Each glyph kept takes its name to its new identifier, and the identifiers that no glyph
        // is mapped to are named .notdef. The custom names that no glyph kept refers to are
        // dropped. Version 1, whose names follow from the identifiers, becomes version 2 unless
        // the identifiers are kept.
        let (header, indices, names) = match self {
            Self::Version1(_) if mapping.is_identity() => return true,
            Self::Version1(table) => (*table, None, vec![]),
            Self::Version2(table) => (
                table.to_header(),
                Some(std::mem::take(&mut table.glyph_name_indices)),
                std::mem::take(&mut table.glyph_names),
            ),
            Self::Version3(_) => return true,
        };
        let count = mapping
            .iter()
            .map(|(_, glyph_id)| glyph_id as usize + 1)
            .max()
            .unwrap_or(0);
        let mut glyph_name_indices = vec![0; count];
        let mut glyph_names = vec![];
        let mut custom = std::collections::BTreeMap::new();
        for (glyph_id, other_glyph_id) in mapping.iter() {
            let index = match indices {
                Some(ref indices) => indices.get(glyph_id as usize).copied().unwrap_or(0),
                _ => glyph_id.min(*CUSTOM.start() - 1),
            };
            glyph_name_indices[other_glyph_id as usize] = if CUSTOM.contains(&index) {
                *custom.entry(index).or_insert_with(|| {
                    let name = names
                        .get((index - CUSTOM.start()) as usize)
                        .cloned()
                        .unwrap_or_default();
                    glyph_names.push(name);
                    CUSTOM.start() + glyph_names.len() as u16 - 1
                })
            } else {
                index
            };
        }
        *self = Self::Version2(Version2 {
            version: q32(0x00020000),
            italic_angle: header.italic_angle,
            underline_position: header.underline_position,
            underline_thickness: header.underline_thickness,
            is_fixed_pitch: header.is_fixed_pitch,
            min_memory_type42: header.min_memory_type42,
            max_memory_type42: header.max_memory_type42,
            min_memory_type1: header.min_memory_type1,
            max_memory_type1: header.max_memory_type1,
            glyph_count: count as u16,
            glyph_name_indices,
            glyph_names,
        });
        count > 0
    }
}
