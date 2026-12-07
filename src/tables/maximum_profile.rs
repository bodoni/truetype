//! The [maximum profile][1].
//!
//! [1]: https://learn.microsoft.com/en-us/typography/opentype/spec/maxp

use crate::glyph::{Mapping, Remap};
use crate::{Result, q32};

/// A maximum profile.
#[derive(Clone, Debug)]
pub enum Table {
    /// Version 0.5.
    Version0(Version0),
    /// Version 1.
    Version1(Version1),
}

table! {
    /// A maximum profile of version 0.5.
    #[derive(Copy)]
    pub struct Version0 { // Version 0.5
        version: q32,     // version
        glyph_count: u16, // numGlyphs
    }
}

table! {
    /// A maximum profile of version 1.
    #[derive(Copy)]
    pub struct Version1 { // Version 1.0
        version: q32,                     // version
        glyph_count: u16,                 // numGlyphs
        max_points: u16,                  // maxPoints
        max_contours: u16,                // maxContours
        max_composite_points: u16,        // maxCompositePoints
        max_composite_contours: u16,      // maxCompositeContours
        max_zones: u16,                   // maxZones
        max_twilight_points: u16,         // maxTwilightPoints
        max_storage: u16,                 // maxStorage
        max_function_definitions: u16,    // maxFunctionDefs
        max_instruction_definitions: u16, // maxInstructionDefs
        max_stack_elements: u16,          // maxStackElements
        max_size_of_instructions: u16,    // maxSizeOfInstructions
        max_component_elements: u16,      // maxComponentElements
        max_component_depth: u16,         // maxComponentDepth
    }
}

impl Table {
    /// Return the number of glyphs.
    pub fn glyph_count(&self) -> usize {
        match self {
            Table::Version0(profile) => profile.glyph_count as usize,
            Table::Version1(profile) => profile.glyph_count as usize,
        }
    }
}

impl crate::value::Read for Table {
    fn read<T: crate::tape::Read>(tape: &mut T) -> Result<Self> {
        Ok(match tape.peek::<q32>()? {
            q32(0x00005000) => Table::Version0(tape.take()?),
            q32(0x00010000) => Table::Version1(tape.take()?),
            _ => raise!("found an unknown version of the maximum profile"),
        })
    }
}

impl crate::value::Write for Table {
    fn write<T: crate::tape::Write>(&self, tape: &mut T) -> Result<()> {
        match self {
            Table::Version0(value) => tape.give(value),
            Table::Version1(value) => tape.give(value),
        }
    }
}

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
