//! The [character-to-glyph mapping][1].
//!
//! [1]: https://learn.microsoft.com/en-us/typography/opentype/spec/cmap

use std::cmp::Eq;
use std::collections::HashMap;
use std::hash::Hash;

use crate::{GlyphID, Result, u24};

/// A character-to-glyph mapping.
#[derive(Clone, Debug)]
pub struct CharacterMapping {
    pub header: Header,
    pub records: Vec<Record>,
    pub encodings: Vec<Encoding>,
}

/// An encoding of a character-to-glyph mapping.
#[derive(Clone, Debug)]
pub enum Encoding {
    /// Format 0.
    Format0(Encoding0),
    /// Format 4.
    Format4(Encoding4),
    /// Format 6.
    Format6(Encoding6),
    /// Format 12.
    Format12(Encoding12),
    /// Format 14.
    Format14(Encoding14),
    /// An unknown format.
    Unknown(u16),
}

table! {
    /// The header of a character-to-glyph mapping.
    #[derive(Copy)]
    pub Header {
        version     (u16) = { 0 }, // version
        table_count (u16), // numTables
    }
}

table! {
    /// A record of a character-to-glyph mapping.
    #[derive(Copy)]
    pub Record {
        platform_id (u16), // platformID
        encoding_id (u16), // encodingID
        offset      (u32), // offset
    }
}

table! {
    /// A character-to-glyph encoding in format 0.
    pub Encoding0 {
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
    pub Encoding4 {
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
    pub Encoding6 {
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
    pub Encoding12 {
        format      (u16) = { 12 }, // format
        reserved    (u16) = { 0 }, // reserved
        size        (u32), // length
        language    (u32), // language
        group_count (u32), // numGroups

        groups (Vec<SequentialGroup>) |this, tape| { // groups
            tape.take_given(this.group_count as usize)
        },
    }
}

table! {
    @position
    /// A character-to-glyph encoding in format 14.
    pub Encoding14 {
        format         (u16) = { 14 }, // format
        size           (u32), // length
        selector_count (u32), // numVarSelectorRecords

        selectors (Vec<VariationSelector>) |this, tape, position| { // varSelector
            let mut values = (0..this.selector_count)
                .map(|_| tape.take())
                .collect::<Result<Vec<VariationSelector>>>()?;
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

table! {
    /// A sequential mapping group.
    pub SequentialGroup {
        start_code     (u32), // startCharCode
        end_code       (u32), // endCharCode
        start_glyph_id (u32), // startGlyphID
    }
}

table! {
    @define
    /// A variation selector.
    pub VariationSelector { // VariationSelector
        character                   (u24), // varSelector
        default_sequence_offset     (u32), // defaultUVSOffset
        non_default_sequence_offset (u32), // nonDefaultUVSOffset

        default_sequences     (Option<DefaultSequences>   ),
        non_default_sequences (Option<NonDefaultSequences>),
    }
}

table! {
    /// A default variation-sequence table.
    pub DefaultSequences { // DefaultUVS
        range_count (u32), // numUnicodeValueRanges

        ranges (Vec<SequenceRange>) |this, tape| { // ranges
            (0..this.range_count).map(|_| tape.take()).collect()
        },
    }
}

table! {
    /// A non-default variation-sequence table.
    pub NonDefaultSequences { // NonDefaultUVS
        mapping_count (u32), // numUVSMappings

        mappings (Vec<SequenceMapping>) |this, tape| { // uvsMappings
            (0..this.mapping_count).map(|_| tape.take()).collect()
        },
    }
}

table! {
    /// A range of characters.
    #[derive(Copy)]
    pub SequenceRange { // UnicodeRange
        start_character  (u24), // startUnicodeValue
        additional_count (u8 ), // additionalCount
    }
}

table! {
    /// A mapping from a character to a glyph.
    #[derive(Copy)]
    pub SequenceMapping { // UVSMapping
        character (u24    ), // unicodeValue
        glyph_id  (GlyphID), // glyphID
    }
}

impl CharacterMapping {
    /// Select the encoding preferable for mapping characters to glyphs.
    ///
    /// Unicode encodings with the full repertoire are preferred to those limited to the Basic
    /// Multilingual Plane, which are preferred to Windows Symbol, which is preferred to anything
    /// else. Ties are broken by the order of appearance.
    pub fn select(&self) -> Result<&Encoding> {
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

impl Encoding {
    /// Return the characters.
    pub fn characters<T>(&self) -> Result<Vec<(T, T)>>
    where
        T: From<u8> + From<u16> + From<u32>,
    {
        Ok(match self {
            Encoding::Format0(encoding) => encoding.characters(),
            Encoding::Format4(encoding) => encoding.characters(),
            Encoding::Format6(encoding) => encoding.characters(),
            Encoding::Format12(encoding) => encoding.characters(),
            _ => raise!("found an unsupported character-to-glyph encoding"),
        })
    }

    /// Return the mapping.
    pub fn mapping<T>(&self) -> Result<HashMap<T, GlyphID>>
    where
        T: From<u8> + From<u16> + From<u32> + Eq + Hash,
    {
        Ok(match self {
            Encoding::Format0(encoding) => encoding.mapping(),
            Encoding::Format4(encoding) => encoding.mapping(),
            Encoding::Format6(encoding) => encoding.mapping(),
            Encoding::Format12(encoding) => encoding.mapping(),
            _ => raise!("found an unsupported character-to-glyph encoding"),
        })
    }
}

impl crate::value::Read for CharacterMapping {
    fn read<T: crate::tape::Read>(tape: &mut T) -> Result<Self> {
        let position = tape.position()?;
        let header = tape.take::<Header>()?;
        let mut records = vec![];
        for _ in 0..header.table_count {
            records.push(tape.take::<Record>()?);
        }
        let mut encodings = vec![];
        for encoding in records.iter() {
            tape.jump(position + encoding.offset as u64)?;
            encodings.push(match tape.peek::<u16>()? {
                0 => Encoding::Format0(tape.take()?),
                4 => Encoding::Format4(tape.take()?),
                6 => Encoding::Format6(tape.take()?),
                12 => Encoding::Format12(tape.take()?),
                14 => Encoding::Format14(tape.take()?),
                format => Encoding::Unknown(format),
            });
        }
        Ok(CharacterMapping {
            header,
            records,
            encodings,
        })
    }
}

impl Encoding0 {
    /// Return the characters.
    #[inline]
    pub fn characters<T: From<u8>>(&self) -> Vec<(T, T)> {
        vec![(T::from(0), T::from(255))]
    }

    /// Return the mapping.
    pub fn mapping<T: From<u8> + Eq + Hash>(&self) -> HashMap<T, GlyphID> {
        let mut result = HashMap::new();
        for (i, glyph_id) in self.glyph_ids.iter().enumerate() {
            result.insert(T::from(i as u8), *glyph_id as GlyphID);
        }
        result
    }
}

impl Encoding4 {
    /// Return the characters.
    pub fn characters<T: From<u16>>(&self) -> Vec<(T, T)> {
        let segment_count = self.segment_count();
        if segment_count == 0 {
            return Default::default();
        }
        (0..(segment_count - 1))
            .map(|i| (T::from(self.start_codes[i]), T::from(self.end_codes[i])))
            .collect()
    }

    /// Return the mapping.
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

impl Encoding6 {
    /// Return the characters.
    pub fn characters<T: From<u16>>(&self) -> Vec<(T, T)> {
        if self.entry_count == 0 {
            return Default::default();
        }
        vec![(
            T::from(self.first_code),
            T::from(self.first_code + self.entry_count - 1),
        )]
    }

    /// Return the mapping.
    pub fn mapping<T: From<u16> + Eq + Hash>(&self) -> HashMap<T, GlyphID> {
        let mut result = HashMap::new();
        for (i, glyph_id) in self.glyph_ids.iter().enumerate() {
            result.insert(T::from(self.first_code + i as u16), *glyph_id);
        }
        result
    }
}

impl Encoding12 {
    /// Return the characters.
    pub fn characters<T: From<u32>>(&self) -> Vec<(T, T)> {
        self.groups
            .iter()
            .map(|group| (T::from(group.start_code), T::from(group.end_code)))
            .collect()
    }

    /// Return the mapping.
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

impl Encoding14 {
    /// Return the mapping.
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

impl crate::value::Read for VariationSelector {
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

fn rank(platform_id: u16, encoding_id: u16, encoding: &Encoding) -> Option<usize> {
    let full = match encoding {
        Encoding::Format0(_) | Encoding::Format4(_) | Encoding::Format6(_) => false,
        Encoding::Format12(_) => true,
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

#[cfg(test)]
mod tests {
    use std::io::Cursor;

    use super::{Encoding14, VariationSelector};
    use crate::tape::Read;
    use crate::u24;

    macro_rules! ok(($result:expr) => ($result.unwrap()));

    #[test]
    fn encoding14() {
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
        let table = ok!(tape.take::<Encoding14>());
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

    #[test]
    fn variation_selector_record() {
        let mut tape = Cursor::new(vec![
            0x02u8, 0x01, 0xFF, 0x00, 0x02, 0x01, 0xFF, 0xAA, 0x02, 0x01, 0xFF,
        ]);
        let record = ok!(tape.take::<VariationSelector>());
        assert_eq!(record.character, u24(0x0201FF));
        assert_eq!(record.default_sequence_offset, 0x000201FF);
        assert_eq!(record.non_default_sequence_offset, 0xAA0201FF);
    }
}
