//! The encodings.

use std::cmp::Eq;
use std::collections::HashMap;
use std::hash::Hash;

use crate::tables::character_mapping::{group, selector};
use crate::{GlyphID, Result};

/// An encoding of a character-to-glyph mapping.
#[derive(Clone, Debug)]
pub enum Record {
    /// Format 0.
    Format0(Format0),
    /// Format 4.
    Format4(Format4),
    /// Format 6.
    Format6(Format6),
    /// Format 12.
    Format12(Format12),
    /// Format 14.
    Format14(Format14),
    /// An unknown format.
    Unknown(u16),
}

table! {
    /// A character-to-glyph encoding in format 0.
    pub Format0 {
        format   (u16) = { 0 }, // format
        size     (u16), // length
        language (u16), // language

        glyph_ids (Vec<u8>) |_, tape| { // glyphIdArray
            tape.take_given(256)
        },
    }
}

table! {
    /// A character-to-glyph encoding in format 4.
    pub Format4 {
        format           (u16) = { 4 }, // format
        size             (u16), // length
        language         (u16), // language
        segment_count_x2 (u16), // segCountX2
        search_range     (u16), // searchRange
        entry_selector   (u16), // entrySelector
        range_shift      (u16), // rangeShift

        end_codes (Vec<u16>) |this, tape| { // endCode
            tape.take_given(this.segment_count())
        },

        reserved (u16) = { 0 }, // reservedPad

        start_codes (Vec<u16>) |this, tape| { // startCode
            tape.take_given(this.segment_count())
        },

        id_deltas (Vec<i16>) |this, tape| { // idDelta
            tape.take_given(this.segment_count())
        },

        id_range_offsets (Vec<u16>) |this, tape| { // idRangeOffset
            tape.take_given(this.segment_count())
        },

        glyph_ids (Vec<GlyphID>) |this, tape| { // glyphIdArray
            tape.take_given(this.glyph_id_count()?)
        },
    }
}

table! {
    /// A character-to-glyph encoding in format 6.
    pub Format6 {
        format      (u16) = { 6 }, // format
        size        (u16), // length
        language    (u16), // language
        first_code  (u16), // firstCode
        entry_count (u16), // entryCount

        glyph_ids (Vec<GlyphID>) |this, tape| { // glyphIdArray
            tape.take_given(this.entry_count as usize)
        },
    }
}

table! {
    /// A character-to-glyph encoding in format 12.
    pub Format12 {
        format      (u16) = { 12 }, // format
        reserved    (u16) = { 0 }, // reserved
        size        (u32), // length
        language    (u32), // language
        group_count (u32), // numGroups

        groups (Vec<group::Record>) |this, tape| { // groups
            tape.take_given(this.group_count as usize)
        },
    }
}

table! {
    @position
    /// A character-to-glyph encoding in format 14.
    pub Format14 {
        format         (u16) = { 14 }, // format
        size           (u32), // length
        selector_count (u32), // numVarSelectorRecords

        selectors (Vec<selector::Record>) |this, tape, position| { // varSelector
            let mut values = (0..this.selector_count)
                .map(|_| tape.take())
                .collect::<Result<Vec<selector::Record>>>()?;
            for value in values.iter_mut() {
                value.default_sequences =
                    jump_take_maybe!(@unwrap tape, position, value.default_sequence_offset);
                value.non_default_sequences =
                    jump_take_maybe!(@unwrap tape, position, value.non_default_sequence_offset);
            }
            Ok(values)
        },
    }
}

impl Record {
    /// Return the ranges of character codes.
    pub fn codes<T>(&self) -> Result<Vec<(T, T)>>
    where
        T: From<u8> + From<u16> + From<u32>,
    {
        Ok(match self {
            Self::Format0(encoding) => encoding.codes(),
            Self::Format4(encoding) => encoding.codes(),
            Self::Format6(encoding) => encoding.codes(),
            Self::Format12(encoding) => encoding.codes(),
            _ => raise!("found an unsupported character-to-glyph encoding"),
        })
    }

    /// Return the mapping from characters to glyphs.
    pub fn mapping<T>(&self) -> Result<HashMap<T, GlyphID>>
    where
        T: From<u8> + From<u16> + From<u32> + Eq + Hash,
    {
        Ok(match self {
            Self::Format0(encoding) => encoding.mapping(),
            Self::Format4(encoding) => encoding.mapping(),
            Self::Format6(encoding) => encoding.mapping(),
            Self::Format12(encoding) => encoding.mapping(),
            _ => raise!("found an unsupported character-to-glyph encoding"),
        })
    }
}

impl crate::value::Read for Record {
    fn read<T: crate::tape::Read>(tape: &mut T) -> Result<Self> {
        Ok(match tape.peek::<u16>()? {
            0 => Self::Format0(tape.take()?),
            4 => Self::Format4(tape.take()?),
            6 => Self::Format6(tape.take()?),
            12 => Self::Format12(tape.take()?),
            14 => Self::Format14(tape.take()?),
            format => Self::Unknown(format),
        })
    }
}

impl Format0 {
    /// Return the ranges of character codes.
    #[inline]
    pub fn codes<T: From<u8>>(&self) -> Vec<(T, T)> {
        vec![(T::from(0), T::from(255))]
    }

    /// Return the mapping from characters to glyphs.
    pub fn mapping<T: From<u8> + Eq + Hash>(&self) -> HashMap<T, GlyphID> {
        let mut result = HashMap::new();
        for (i, glyph_id) in self.glyph_ids.iter().enumerate() {
            result.insert(T::from(i as u8), *glyph_id as GlyphID);
        }
        result
    }
}

impl Format4 {
    /// Return the ranges of character codes.
    pub fn codes<T: From<u16>>(&self) -> Vec<(T, T)> {
        let segment_count = self.segment_count();
        if segment_count == 0 {
            return Default::default();
        }
        (0..(segment_count - 1))
            .map(|i| (T::from(self.start_codes[i]), T::from(self.end_codes[i])))
            .collect()
    }

    /// Return the mapping from characters to glyphs.
    pub fn mapping<T: From<u16> + Eq + Hash>(&self) -> HashMap<T, GlyphID> {
        use std::num::Wrapping;

        let segment_count = self.segment_count();
        if segment_count == 0 {
            return Default::default();
        }
        let mut result = HashMap::new();
        for i in 0..(segment_count - 1) {
            let start_code = self.start_codes[i];
            let id_delta = self.id_deltas[i];
            let id_range_offset = self.id_range_offsets[i];
            for j in start_code..(self.end_codes[i] + 1) {
                let id = if id_range_offset > 0 {
                    let offset =
                        (id_range_offset / 2 + (j - start_code)) - (segment_count - i) as u16;
                    self.glyph_ids[offset as usize]
                } else {
                    (Wrapping(id_delta) + Wrapping(j as i16)).0 as u16
                };
                result.insert(T::from(j), id);
            }
        }
        result
    }

    fn glyph_id_count(&self) -> Result<usize> {
        macro_rules! reject(() => (raise!("found a malformed character-to-glyph mapping")));
        let segment_count = self.segment_count();
        if segment_count == 0 {
            return Ok(0);
        }
        if self.start_codes[segment_count - 1] != 0xffff
            || self.end_codes[segment_count - 1] != 0xffff
        {
            reject!();
        }
        let mut count = 0;
        for i in 0..(segment_count - 1) {
            let start_code = self.start_codes[i];
            let id_range_offset = self.id_range_offsets[i];
            for j in start_code..(self.end_codes[i] + 1) {
                if id_range_offset > 0 {
                    let end =
                        (id_range_offset / 2 + (j - start_code)) - (segment_count - i) as u16 + 1;
                    if end > count {
                        count = end;
                    }
                }
            }
        }
        Ok(count as usize)
    }

    #[inline]
    fn segment_count(&self) -> usize {
        self.segment_count_x2 as usize / 2
    }
}

impl Format6 {
    /// Return the ranges of character codes.
    pub fn codes<T: From<u16>>(&self) -> Vec<(T, T)> {
        if self.entry_count == 0 {
            return Default::default();
        }
        vec![(
            T::from(self.first_code),
            T::from(self.first_code + self.entry_count - 1),
        )]
    }

    /// Return the mapping from characters to glyphs.
    pub fn mapping<T: From<u16> + Eq + Hash>(&self) -> HashMap<T, GlyphID> {
        let mut result = HashMap::new();
        for (i, glyph_id) in self.glyph_ids.iter().enumerate() {
            result.insert(T::from(self.first_code + i as u16), *glyph_id);
        }
        result
    }
}

impl Format12 {
    /// Return the ranges of character codes.
    pub fn codes<T: From<u32>>(&self) -> Vec<(T, T)> {
        self.groups
            .iter()
            .map(|group| (T::from(group.start_code), T::from(group.end_code)))
            .collect()
    }

    /// Return the mapping from characters to glyphs.
    pub fn mapping<T: From<u32> + Eq + Hash>(&self) -> HashMap<T, GlyphID> {
        let mut result = HashMap::new();
        for group in &self.groups {
            for i in 0..(group.end_code - group.start_code + 1) {
                result.insert(
                    T::from(group.start_code + i),
                    group.start_glyph_id as u16 + i as u16,
                );
            }
        }
        result
    }
}

impl Format14 {
    /// Return the mapping from variation sequences to glyphs.
    ///
    /// The keys are pairs of a character and a variation selector. Only those variation sequences
    /// that have glyphs of their own are present. The other ones make use of the glyphs given by
    /// the other encodings.
    pub fn mapping<T: From<u32> + Eq + Hash>(&self) -> HashMap<(T, T), GlyphID> {
        let mut result = HashMap::new();
        for selector in self.selectors.iter() {
            let mappings = selector
                .non_default_sequences
                .iter()
                .flat_map(|table| table.mappings.iter());
            for mapping in mappings {
                result.insert(
                    (
                        u32::from(mapping.character).into(),
                        u32::from(selector.character).into(),
                    ),
                    mapping.glyph_id,
                );
            }
        }
        result
    }
}

#[cfg(test)]
mod tests {
    use std::io::Cursor;

    use super::Format14;
    use crate::tape::Read;
    use crate::u24;

    macro_rules! ok(($result:expr) => ($result.unwrap()));

    #[test]
    fn format14() {
        #[rustfmt::skip]
        let mut tape = Cursor::new(vec![
            0xFFu8, 0xFF, // padding
            0x00, 0x0E, 0x00, 0x00, 0x00, 0x36, 0x00, 0x00, 0x00, 0x02, // header
            0x00, 0xFE, 0x00, 0x00, 0x00, 0x00, 0x20, 0x00, 0x00, 0x00, 0x00, // VariationSelector
            0x0E, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x28, // VariationSelector
            0x00, 0x00, 0x00, 0x01, // DefaultUVS
            0x00, 0x00, 0x41, 0x02, // UnicodeRange
            0x00, 0x00, 0x00, 0x02, // NonDefaultUVS
            0x00, 0x4E, 0x00, 0x00, 0x05, // UVSMapping
            0x02, 0x00, 0x00, 0x00, 0x06, // UVSMapping
        ]);
        ok!(tape.jump(2));
        let table = ok!(tape.take::<Format14>());
        assert_eq!(table.size, 54);
        assert_eq!(table.selectors.len(), 2);

        let selector = &table.selectors[0];
        assert_eq!(selector.character, u24(0xFE00));
        let ranges = &ok!(selector.default_sequences.as_ref()).ranges;
        assert_eq!(ranges.len(), 1);
        assert_eq!(ranges[0].start_character, u24(0x41));
        assert_eq!(ranges[0].additional_count, 2);
        assert!(selector.non_default_sequences.is_none());

        let selector = &table.selectors[1];
        assert_eq!(selector.character, u24(0xE0100));
        assert!(selector.default_sequences.is_none());
        let mappings = &ok!(selector.non_default_sequences.as_ref()).mappings;
        assert_eq!(mappings.len(), 2);
        assert_eq!(mappings[1].character, u24(0x20000));
        assert_eq!(mappings[1].glyph_id, 6);

        let mapping = table.mapping::<u32>();
        assert_eq!(mapping.len(), 2);
        assert_eq!(mapping[&(0x4E00, 0xE0100)], 5);
        assert_eq!(mapping[&(0x20000, 0xE0100)], 6);
    }
}
