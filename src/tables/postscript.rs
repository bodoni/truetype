//! The [PostScript table][1].
//!
//! [1]: https://learn.microsoft.com/en-us/typography/opentype/spec/post

use crate::{Result, q32};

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
    pub Version1 {
        version             (q32), // version
        italic_angle        (q32), // italicAngle
        underline_position  (i16), // underlinePosition
        underline_thickness (i16), // underlineThickness
        is_fixed_pitch      (u32), // isFixedPitch
        min_memory_type42   (u32), // minMemType42
        max_memory_type42   (u32), // maxMemType42
        min_memory_type1    (u32), // minMemType1
        max_memory_type1    (u32), // maxMemType1
    }
}

table! {
    @read
    /// A PostScript table of version 2.
    pub Version2 {
        version             (q32     ),               // version
        italic_angle        (q32     ),               // italicAngle
        underline_position  (i16     ),               // underlinePosition
        underline_thickness (i16     ),               // underlineThickness
        is_fixed_pitch      (u32     ),               // isFixedPitch
        min_memory_type42   (u32     ),               // minMemType42
        max_memory_type42   (u32     ),               // maxMemType42
        min_memory_type1    (u32     ),               // minMemType1
        max_memory_type1    (u32     ),               // maxMemType1
        glyph_count         (u16     ),               // numberOfGlyphs
        glyph_name_indices  (Vec<u16>) [glyph_count], // glyphNameIndex

        glyph_names (Vec<String>) |this, tape| { // names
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
            Self::Version2(table) => Version3 {
                version: table.version,
                italic_angle: table.italic_angle,
                underline_position: table.underline_position,
                underline_thickness: table.underline_thickness,
                is_fixed_pitch: table.is_fixed_pitch,
                min_memory_type42: table.min_memory_type42,
                max_memory_type42: table.max_memory_type42,
                min_memory_type1: table.min_memory_type1,
                max_memory_type1: table.max_memory_type1,
            },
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
            Self::Version2(_) => {
                raise!("found a PostScript table of version 2, which cannot be written")
            }
        }
    }
}

fn read_pascal_strings<T: crate::tape::Read>(tape: &mut T, indices: &[u16]) -> Result<Vec<String>> {
    let count = indices.iter().fold(
        0,
        |n, &i| if (258..=32767).contains(&i) { n + 1 } else { n },
    );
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
