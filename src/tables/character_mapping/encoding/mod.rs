//! Encodings.

#[cfg(test)]
mod tests;

use std::cmp::Eq;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::hash::Hash;

use crate::mapping::{Mapping, Remap};
use crate::tables::character_mapping::{group, selector, sequence};
use crate::{GlyphID, Result, u24};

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
    pub struct Format0 { // Subtable Format 0
        format: u16 = 0, // format
        size: u16,       // length
        language: u16,   // language

        glyph_ids: Vec<u8> |_, tape| { // glyphIdArray
            tape.take_given(256)
        },
    }
}

table! {
    /// A character-to-glyph encoding in format 4.
    pub struct Format4 { // Subtable Format 4
        format: u16 = 4,       // format
        size: u16,             // length
        language: u16,         // language
        segment_count_x2: u16, // segCountX2
        search_range: u16,     // searchRange
        entry_selector: u16,   // entrySelector
        range_shift: u16,      // rangeShift

        end_codes: Vec<u16> |this, tape| { // endCode
            tape.take_given(this.segment_count())
        },

        reserved: u16 = 0, // reservedPad

        start_codes: Vec<u16> |this, tape| { // startCode
            tape.take_given(this.segment_count())
        },

        id_deltas: Vec<i16> |this, tape| { // idDelta
            tape.take_given(this.segment_count())
        },

        id_range_offsets: Vec<u16> |this, tape| { // idRangeOffset
            tape.take_given(this.segment_count())
        },

        glyph_ids: Vec<GlyphID> |this, tape| { // glyphIdArray
            tape.take_given(this.glyph_id_count()?)
        },
    }
}

table! {
    /// A character-to-glyph encoding in format 6.
    pub struct Format6 { // Subtable Format 6
        format: u16 = 6,         // format
        size: u16,               // length
        language: u16,           // language
        first_code: u16,         // firstCode
        entry_count: u16,        // entryCount
        #[count(entry_count)]
        glyph_ids: Vec<GlyphID>, // glyphIdArray
    }
}

table! {
    /// A character-to-glyph encoding in format 12.
    pub struct Format12 { // Subtable Format 12
        format: u16 = 12,           // format
        reserved: u16 = 0,          // reserved
        size: u32,                  // length
        language: u32,              // language
        group_count: u32,           // numGroups
        #[count(group_count)]
        groups: Vec<group::Record>, // groups
    }
}

table! {
    @read
    /// A character-to-glyph encoding in format 14.
    pub struct Format14 { // Subtable Format 14
        format: u16 = 14,    // format
        size: u32,           // length
        selector_count: u32, // numVarSelectorRecords

        selectors: Vec<selector::Record> |this, tape, base| { // varSelector
            let mut values = (0..this.selector_count)
                .map(|_| tape.take())
                .collect::<Result<Vec<selector::Record>>>()?;
            for value in values.iter_mut() {
                value.default_sequences =
                    tape.jump_take_maybe(base, value.default_sequence_offset)?;
                value.non_default_sequences =
                    tape.jump_take_maybe(base, value.non_default_sequence_offset)?;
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

impl Default for Record {
    #[inline]
    fn default() -> Self {
        Self::Format0(Default::default())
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

impl crate::value::Write for Record {
    fn write<T: crate::tape::Write>(&self, tape: &mut T) -> Result<()> {
        match self {
            Self::Format0(value) => tape.give(value),
            Self::Format4(value) => tape.give(value),
            Self::Format6(value) => tape.give(value),
            Self::Format12(value) => tape.give(value),
            Self::Format14(value) => tape.give(value),
            Self::Unknown(format) => {
                raise!("found an unknown format of the character-to-glyph encoding ({format})")
            }
        }
    }
}

impl Remap for Record {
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

graph! { Record }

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
    /// Create an instance given a mapping from characters to glyphs.
    ///
    /// The characters mapped to glyph zero and character 0xFFFF, which is reserved, are skipped.
    /// Each run of consecutive characters becomes a segment, which maps by a delta when the glyphs
    /// are consecutive as well and via the array of glyphs otherwise.
    pub fn from_mapping<T: IntoIterator<Item = (u16, GlyphID)>>(mapping: T) -> Result<Self> {
        let mut runs: Vec<Vec<(u16, GlyphID)>> = vec![];
        for (code, glyph_id) in mapping
            .into_iter()
            .filter(|(code, glyph_id)| *code != 0xFFFF && *glyph_id != 0)
            .collect::<BTreeMap<_, _>>()
        {
            match runs.last_mut() {
                Some(run) if run[run.len() - 1].0 + 1 == code => run.push((code, glyph_id)),
                _ => runs.push(vec![(code, glyph_id)]),
            }
        }
        let segment_count = runs.len() + 1;
        let mut table = Self {
            format: 4,
            ..Default::default()
        };
        for (i, run) in runs.iter().enumerate() {
            table.start_codes.push(run[0].0);
            table.end_codes.push(run[run.len() - 1].0);
            let delta = run[0].1.wrapping_sub(run[0].0);
            if run
                .iter()
                .all(|(code, glyph_id)| glyph_id.wrapping_sub(*code) == delta)
            {
                table.id_deltas.push(delta as i16);
                table.id_range_offsets.push(0);
            } else {
                // The offset is from the entry of the segment to the first glyph of the run.
                match u16::try_from(2 * (segment_count - i + table.glyph_ids.len())) {
                    Ok(value) => table.id_range_offsets.push(value),
                    _ => raise!("found too many characters for a character-to-glyph encoding"),
                }
                table.id_deltas.push(0);
                table
                    .glyph_ids
                    .extend(run.iter().map(|(_, glyph_id)| *glyph_id));
            }
        }
        // The specification prescribes the last segment to map character 0xFFFF to glyph zero.
        table.start_codes.push(0xFFFF);
        table.end_codes.push(0xFFFF);
        table.id_deltas.push(1);
        table.id_range_offsets.push(0);
        table.size = match u16::try_from(16 + 8 * segment_count + 2 * table.glyph_ids.len()) {
            Ok(value) => value,
            _ => raise!("found too many characters for a character-to-glyph encoding"),
        };
        let power: usize = 1 << segment_count.ilog2();
        table.segment_count_x2 = 2 * segment_count as u16;
        table.search_range = 2 * power as u16;
        table.entry_selector = power.ilog2() as u16;
        table.range_shift = table.segment_count_x2 - table.search_range;
        Ok(table)
    }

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
    /// Create an instance given a mapping from characters to glyphs.
    ///
    /// The characters mapped to glyph zero are skipped. Each run of consecutive characters mapped
    /// to consecutive glyphs becomes a group.
    pub fn from_mapping<T: IntoIterator<Item = (u32, GlyphID)>>(mapping: T) -> Result<Self> {
        let mut groups: Vec<group::Record> = vec![];
        for (code, glyph_id) in mapping
            .into_iter()
            .filter(|(_, glyph_id)| *glyph_id != 0)
            .collect::<BTreeMap<_, _>>()
        {
            match groups.last_mut() {
                Some(group)
                    if group.end_code + 1 == code
                        && group.start_glyph_id + (code - group.start_code) == glyph_id as u32 =>
                {
                    group.end_code = code;
                }
                _ => groups.push(group::Record {
                    start_code: code,
                    end_code: code,
                    start_glyph_id: glyph_id as u32,
                }),
            }
        }
        Ok(Self {
            format: 12,
            reserved: 0,
            size: match u32::try_from(16 + 12 * groups.len()) {
                Ok(value) => value,
                _ => raise!("found too many characters for a character-to-glyph encoding"),
            },
            language: 0,
            group_count: groups.len() as u32,
            groups,
        })
    }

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
    /// Create an instance given a mapping from variation sequences to glyphs and the variation
    /// sequences making use of the glyphs given by the other encodings.
    ///
    /// The variation sequences are pairs of a character and a variation selector, as in
    /// [`Self::mapping`] and [`Self::default_sequences`].
    pub fn from_mapping<T, U>(mapping: T, default_sequences: U) -> Result<Self>
    where
        T: IntoIterator<Item = ((u32, u32), GlyphID)>,
        U: IntoIterator<Item = (u32, u32)>,
    {
        type Sequences = (BTreeSet<u32>, BTreeMap<u32, GlyphID>);
        let mut sequences = BTreeMap::<u32, Sequences>::new();
        for (character, selector) in default_sequences {
            sequences.entry(selector).or_default().0.insert(character);
        }
        for ((character, selector), glyph_id) in mapping {
            sequences
                .entry(selector)
                .or_default()
                .1
                .insert(character, glyph_id);
        }
        let character = |value: u32| -> Result<u24> {
            if value > 0xFFFFFF {
                raise!("found too large a character for a character-to-glyph encoding");
            }
            Ok(u24(value))
        };
        let mut selectors = Vec::with_capacity(sequences.len());
        for (selector, (default, non_default)) in sequences {
            let mut ranges: Vec<sequence::range::Record> = vec![];
            for value in default {
                match ranges.last_mut() {
                    Some(range)
                        if u32::from(range.start_character) + range.additional_count as u32 + 1
                            == value
                            && range.additional_count < u8::MAX =>
                    {
                        range.additional_count += 1;
                    }
                    _ => ranges.push(sequence::range::Record {
                        start_character: character(value)?,
                        additional_count: 0,
                    }),
                }
            }
            let mappings = non_default
                .into_iter()
                .map(|(value, glyph_id)| {
                    Ok(sequence::mapping::Record {
                        character: character(value)?,
                        glyph_id,
                    })
                })
                .collect::<Result<Vec<_>>>()?;
            selectors.push(selector::Record {
                character: character(selector)?,
                default_sequence_offset: 0,
                non_default_sequence_offset: 0,
                default_sequences: (!ranges.is_empty()).then_some(sequence::Default {
                    range_count: ranges.len() as u32,
                    ranges,
                }),
                non_default_sequences: (!mappings.is_empty()).then_some(sequence::NonDefault {
                    mapping_count: mappings.len() as u32,
                    mappings,
                }),
            });
        }
        let (size, offsets) = measure(&selectors)?;
        for (selector, (default, non_default)) in selectors.iter_mut().zip(offsets) {
            selector.default_sequence_offset = default;
            selector.non_default_sequence_offset = non_default;
        }
        Ok(Self {
            format: 14,
            size,
            selector_count: selectors.len() as u32,
            selectors,
        })
    }

    /// Return the variation sequences making use of the glyphs given by the other encodings.
    ///
    /// The variation sequences are pairs of a character and a variation selector.
    pub fn default_sequences<T: From<u32> + Eq + Hash>(&self) -> HashSet<(T, T)> {
        let mut result = HashSet::new();
        for selector in self.selectors.iter() {
            let ranges = selector
                .default_sequences
                .iter()
                .flat_map(|table| table.ranges.iter());
            for range in ranges {
                let start = u32::from(range.start_character);
                for value in start..=(start + range.additional_count as u32) {
                    result.insert((value.into(), u32::from(selector.character).into()));
                }
            }
        }
        result
    }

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

impl crate::value::Write for Format14 {
    fn write<T: crate::tape::Write>(&self, tape: &mut T) -> Result<()> {
        // The size and the offsets are computed, and the sequences follow the selectors.
        let (size, offsets) = measure(&self.selectors)?;
        tape.give(&self.format)?;
        tape.give(&size)?;
        tape.give(&(self.selectors.len() as u32))?;
        for (selector, (default, non_default)) in self.selectors.iter().zip(offsets) {
            tape.give(&selector.character)?;
            tape.give(&default)?;
            tape.give(&non_default)?;
        }
        for selector in self.selectors.iter() {
            if let Some(ref table) = selector.default_sequences {
                tape.give(table)?;
            }
            if let Some(ref table) = selector.non_default_sequences {
                tape.give(table)?;
            }
        }
        Ok(())
    }
}

// Return the size of an encoding in format 14 and the offsets of the sequences of each selector.
fn measure(selectors: &[selector::Record]) -> Result<(u32, Vec<(u32, u32)>)> {
    let mut size = 10 + 11 * selectors.len();
    let mut offsets = Vec::with_capacity(selectors.len());
    for selector in selectors {
        let mut offset = |count: Option<usize>, unit: usize| match count {
            Some(count) => {
                let value = size;
                size += 4 + unit * count;
                value
            }
            _ => 0,
        };
        let default = offset(
            selector
                .default_sequences
                .as_ref()
                .map(|table| table.ranges.len()),
            4,
        );
        let non_default = offset(
            selector
                .non_default_sequences
                .as_ref()
                .map(|table| table.mappings.len()),
            5,
        );
        offsets.push((default as u32, non_default as u32));
    }
    match u32::try_from(size) {
        Ok(value) => Ok((value, offsets)),
        _ => raise!("found too large a character-to-glyph encoding"),
    }
}
