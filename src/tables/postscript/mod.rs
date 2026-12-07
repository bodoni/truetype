//! The [PostScript table][1].
//!
//! [1]: https://learn.microsoft.com/en-us/typography/opentype/spec/post

mod subset;

use crate::{Result, q32};

// The glyph-name indices referring to custom names rather than to the standard Macintosh ones.
const CUSTOM: std::ops::RangeInclusive<u16> = 258..=32767;

/// A PostScript table.
#[derive(Clone, Debug)]
pub enum Table {
    /// Version 1.
    Version1(Version1),
    /// Version 2.
    Version2(Version2),
    /// Version 3.
    Version3(Version3),
}

table! {
    /// A PostScript table of version 1.
    #[derive(Copy)]
    pub struct Version1 { // Header
        version: q32,             // version
        italic_angle: q32,        // italicAngle
        underline_position: i16,  // underlinePosition
        underline_thickness: i16, // underlineThickness
        is_fixed_pitch: u32,      // isFixedPitch
        min_memory_type42: u32,   // minMemType42
        max_memory_type42: u32,   // maxMemType42
        min_memory_type1: u32,    // minMemType1
        max_memory_type1: u32,    // maxMemType1
    }
}

table! {
    @read
    /// A PostScript table of version 2.
    pub struct Version2 { // Version 2.0
        version: q32,                 // version
        italic_angle: q32,            // italicAngle
        underline_position: i16,      // underlinePosition
        underline_thickness: i16,     // underlineThickness
        is_fixed_pitch: u32,          // isFixedPitch
        min_memory_type42: u32,       // minMemType42
        max_memory_type42: u32,       // maxMemType42
        min_memory_type1: u32,        // minMemType1
        max_memory_type1: u32,        // maxMemType1
        glyph_count: u16,             // numberOfGlyphs
        #[count(glyph_count)]
        glyph_name_indices: Vec<u16>, // glyphNameIndex

        glyph_names: Vec<String> |this, tape| { // names
            read_pascal_strings(tape, &this.glyph_name_indices)
        },
    }
}

/// A PostScript table of version 3.
pub type Version3 = Version1;

impl Table {
    /// Convert to version 3, which keeps the header and drops the glyph names.
    pub fn to_version3(&self) -> Version3 {
        let mut table = match self {
            Self::Version1(table) | Self::Version3(table) => *table,
            Self::Version2(table) => table.to_header(),
        };
        table.version = q32(0x00030000);
        table
    }
}

impl crate::value::Read for Table {
    fn read<T: crate::tape::Read>(tape: &mut T) -> Result<Self> {
        Ok(match tape.peek::<q32>()? {
            q32(0x00010000) => Table::Version1(tape.take()?),
            q32(0x00020000) => Table::Version2(tape.take()?),
            q32(0x00030000) => Table::Version3(tape.take()?),
            _ => raise!("found an unknown version of the PostScript table"),
        })
    }
}

impl crate::value::Write for Table {
    fn write<T: crate::tape::Write>(&self, tape: &mut T) -> Result<()> {
        match self {
            Self::Version1(table) | Self::Version3(table) => tape.give(table),
            Self::Version2(table) => tape.give(table),
        }
    }
}

impl crate::value::Write for Version2 {
    fn write<T: crate::tape::Write>(&self, tape: &mut T) -> Result<()> {
        // The number of glyphs is computed, and the names are written as Pascal strings.
        tape.give(&self.version)?;
        tape.give(&self.italic_angle)?;
        tape.give(&self.underline_position)?;
        tape.give(&self.underline_thickness)?;
        tape.give(&self.is_fixed_pitch)?;
        tape.give(&self.min_memory_type42)?;
        tape.give(&self.max_memory_type42)?;
        tape.give(&self.min_memory_type1)?;
        tape.give(&self.max_memory_type1)?;
        match u16::try_from(self.glyph_name_indices.len()) {
            Ok(value) => tape.give(&value)?,
            _ => raise!("found too many glyphs in a PostScript table"),
        }
        for index in self.glyph_name_indices.iter() {
            tape.give(index)?;
        }
        for name in self.glyph_names.iter() {
            match u8::try_from(name.len()) {
                Ok(value) => tape.give(&value)?,
                _ => raise!("found too long a glyph name in a PostScript table"),
            }
            tape.give_bytes(name.as_bytes())?;
        }
        Ok(())
    }
}

impl Version2 {
    // Return the header.
    fn to_header(&self) -> Version1 {
        Version1 {
            version: self.version,
            italic_angle: self.italic_angle,
            underline_position: self.underline_position,
            underline_thickness: self.underline_thickness,
            is_fixed_pitch: self.is_fixed_pitch,
            min_memory_type42: self.min_memory_type42,
            max_memory_type42: self.max_memory_type42,
            min_memory_type1: self.min_memory_type1,
            max_memory_type1: self.max_memory_type1,
        }
    }
}

fn read_pascal_strings<T: crate::tape::Read>(tape: &mut T, indices: &[u16]) -> Result<Vec<String>> {
    // The names are as many as the largest index referring to them implies, since several glyphs
    // can refer to the same name.
    let count = indices
        .iter()
        .filter(|index| CUSTOM.contains(index))
        .map(|index| (index - CUSTOM.start() + 1) as usize)
        .max()
        .unwrap_or(0);
    let mut names = Vec::with_capacity(count);
    for _ in 0..count {
        let size = tape.take::<u8>()? as usize;
        match String::from_utf8(tape.take_bytes(size)?) {
            Ok(name) => names.push(name),
            _ => names.push("<malformed>".into()),
        }
    }
    Ok(names)
}
