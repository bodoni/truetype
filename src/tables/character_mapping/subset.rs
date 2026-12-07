use crate::GlyphID;
use crate::glyph::{Mapping, Remap};
use crate::tables::character_mapping::Table;
use crate::tables::character_mapping::encoding::{self, Format4, Format12, Format14};

impl Remap for Table {
    fn remap(&mut self, mapping: &Mapping) -> bool {
        self.records
            .retain_mut(|record| record.encoding.remap(mapping));
        true
    }
}

impl Remap for encoding::Record {
    fn remap(&mut self, mapping: &Mapping) -> bool {
        // The characters of dropped glyphs are dropped. Formats 4, 12, and 14 are rebuilt, and
        // formats 0 and 6 are adjusted in place, with the characters dropped mapped to glyph
        // zero and those of glyphs whose new identifiers do not fit into format 0 too.
        let glyph_id = |value: GlyphID| mapping.get(value).unwrap_or(0);
        let result = match self {
            Self::Format0(table) => {
                for value in table.glyph_ids.iter_mut() {
                    *value = u8::try_from(glyph_id(*value as GlyphID)).unwrap_or(0);
                }
                return true;
            }
            Self::Format4(table) => {
                let language = table.language;
                let pairs = table
                    .mapping::<u16>()
                    .into_iter()
                    .filter_map(|(code, value)| Some((code, mapping.get(value)?)));
                Format4::from_mapping(pairs).map(|mut value| {
                    value.language = language;
                    Self::Format4(value)
                })
            }
            Self::Format6(table) => {
                for value in table.glyph_ids.iter_mut() {
                    *value = glyph_id(*value);
                }
                return true;
            }
            Self::Format12(table) => {
                let language = table.language;
                let pairs = table
                    .mapping::<u32>()
                    .into_iter()
                    .filter_map(|(code, value)| Some((code, mapping.get(value)?)));
                Format12::from_mapping(pairs).map(|mut value| {
                    value.language = language;
                    Self::Format12(value)
                })
            }
            Self::Format14(table) => {
                let pairs = table
                    .mapping::<u32>()
                    .into_iter()
                    .filter_map(|(code, value)| Some((code, mapping.get(value)?)));
                Format14::from_mapping(pairs, table.default_sequences::<u32>()).map(Self::Format14)
            }
            Self::Unknown(_) => return true,
        };
        // An encoding that cannot be rebuilt, which cannot happen when glyphs are only dropped
        // and renumbered, is dropped.
        match result {
            Ok(value) => {
                *self = value;
                true
            }
            _ => false,
        }
    }
}
