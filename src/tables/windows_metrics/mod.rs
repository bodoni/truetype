//! The [OS/2 and Windows metrics][1].
//!
//! [1]: https://learn.microsoft.com/en-us/typography/opentype/spec/os2

pub mod embedding;
pub mod selection;

mod unicode;

use crate::Result;
use crate::tag::Tag;

/// OS/2 and Windows metrics.
#[derive(Clone, Copy, Debug)]
pub enum Table {
    /// Version 0.
    Version0(Version0),
    /// Version 1.
    Version1(Version1),
    /// Version 2.
    Version2(Version2),
    /// Version 3.
    Version3(Version3),
    /// Version 4.
    Version4(Version4),
    /// Version 5.
    Version5(Version5),
}

table! {
    /// OS/2 and Windows metrics of version 0.
    #[derive(Copy)]
    pub struct Version0 { // Version 0
        version: u16,                      // version
        average_character_width: i16,      // xAvgCharWidth
        weight_class: u16,                 // usWeightClass
        width_class: u16,                  // usWidthClass
        embedding_flags: embedding::Flags, // fsType
        subscript_x_size: i16,             // ySubscriptXSize
        subscript_y_size: i16,             // ySubscriptYSize
        subscript_x_offset: i16,           // ySubscriptXOffset
        subscript_y_offset: i16,           // ySubscriptYOffset
        superscript_x_size: i16,           // ySuperscriptXSize
        superscript_y_size: i16,           // ySuperscriptYSize
        superscript_x_offset: i16,         // ySuperscriptXOffset
        superscript_y_offset: i16,         // ySuperscriptYOffset
        strikeout_size: i16,               // yStrikeoutSize
        strikeout_position: i16,           // yStrikeoutPosition
        family_class: i16,                 // sFamilyClass
        panose: [u8; 10],                  // panose
        unicode_range1: u32,               // ulUnicodeRange1
        unicode_range2: u32,               // ulUnicodeRange2
        unicode_range3: u32,               // ulUnicodeRange3
        unicode_range4: u32,               // ulUnicodeRange4
        vendor_id: Tag,                    // achVendID
        selection_flags: selection::Flags, // fsSelection
        first_character_index: u16,        // usFirstCharIndex
        last_character_index: u16,         // usLastCharIndex
        typographic_ascender: i16,         // sTypoAscender
        typographic_descender: i16,        // sTypoDescender
        typographic_line_gap: i16,         // sTypoLineGap
        windows_ascender: u16,             // usWinAscent
        windows_descender: u16,            // usWinDescent
    }
}

table! {
    /// OS/2 and Windows metrics of version 1.
    #[derive(Copy)]
    pub struct Version1 { // Version 1
        version: u16,                      // version
        average_character_width: i16,      // xAvgCharWidth
        weight_class: u16,                 // usWeightClass
        width_class: u16,                  // usWidthClass
        embedding_flags: embedding::Flags, // fsType
        subscript_x_size: i16,             // ySubscriptXSize
        subscript_y_size: i16,             // ySubscriptYSize
        subscript_x_offset: i16,           // ySubscriptXOffset
        subscript_y_offset: i16,           // ySubscriptYOffset
        superscript_x_size: i16,           // ySuperscriptXSize
        superscript_y_size: i16,           // ySuperscriptYSize
        superscript_x_offset: i16,         // ySuperscriptXOffset
        superscript_y_offset: i16,         // ySuperscriptYOffset
        strikeout_size: i16,               // yStrikeoutSize
        strikeout_position: i16,           // yStrikeoutPosition
        family_class: i16,                 // sFamilyClass
        panose: [u8; 10],                  // panose
        unicode_range1: u32,               // ulUnicodeRange1
        unicode_range2: u32,               // ulUnicodeRange2
        unicode_range3: u32,               // ulUnicodeRange3
        unicode_range4: u32,               // ulUnicodeRange4
        vendor_id: Tag,                    // achVendID
        selection_flags: selection::Flags, // fsSelection
        first_character_index: u16,        // usFirstCharIndex
        last_character_index: u16,         // usLastCharIndex
        typographic_ascender: i16,         // sTypoAscender
        typographic_descender: i16,        // sTypoDescender
        typographic_line_gap: i16,         // sTypoLineGap
        windows_ascender: u16,             // usWinAscent
        windows_descender: u16,            // usWinDescent
        code_page_range1: u32,             // ulCodePageRange1
        code_page_range2: u32,             // ulCodePageRange2
    }
}

table! {
    /// OS/2 and Windows metrics of version 2.
    #[derive(Copy)]
    pub struct Version2 { // Version 2
        version: u16,                      // version
        average_character_width: i16,      // xAvgCharWidth
        weight_class: u16,                 // usWeightClass
        width_class: u16,                  // usWidthClass
        embedding_flags: embedding::Flags, // fsType
        subscript_x_size: i16,             // ySubscriptXSize
        subscript_y_size: i16,             // ySubscriptYSize
        subscript_x_offset: i16,           // ySubscriptXOffset
        subscript_y_offset: i16,           // ySubscriptYOffset
        superscript_x_size: i16,           // ySuperscriptXSize
        superscript_y_size: i16,           // ySuperscriptYSize
        superscript_x_offset: i16,         // ySuperscriptXOffset
        superscript_y_offset: i16,         // ySuperscriptYOffset
        strikeout_size: i16,               // yStrikeoutSize
        strikeout_position: i16,           // yStrikeoutPosition
        family_class: i16,                 // sFamilyClass
        panose: [u8; 10],                  // panose
        unicode_range1: u32,               // ulUnicodeRange1
        unicode_range2: u32,               // ulUnicodeRange2
        unicode_range3: u32,               // ulUnicodeRange3
        unicode_range4: u32,               // ulUnicodeRange4
        vendor_id: Tag,                    // achVendID
        selection_flags: selection::Flags, // fsSelection
        first_character_index: u16,        // usFirstCharIndex
        last_character_index: u16,         // usLastCharIndex
        typographic_ascender: i16,         // sTypoAscender
        typographic_descender: i16,        // sTypoDescender
        typographic_line_gap: i16,         // sTypoLineGap
        windows_ascender: u16,             // usWinAscent
        windows_descender: u16,            // usWinDescent
        code_page_range1: u32,             // ulCodePageRange1
        code_page_range2: u32,             // ulCodePageRange2
        x_height: i16,                     // sxHeight
        cap_height: i16,                   // sCapHeight
        default_character: u16,            // usDefaultChar
        break_character: u16,              // usBreakChar
        max_context: u16,                  // usMaxContext
    }
}

/// OS/2 and Windows metrics of version 3.
pub type Version3 = Version2;

/// OS/2 and Windows metrics of version 4.
pub type Version4 = Version2;

table! {
    /// OS/2 and Windows metrics of version 5.
    #[derive(Copy)]
    pub struct Version5 { // Version 5
        version: u16,                      // version
        average_character_width: i16,      // xAvgCharWidth
        weight_class: u16,                 // usWeightClass
        width_class: u16,                  // usWidthClass
        embedding_flags: embedding::Flags, // fsType
        subscript_x_size: i16,             // ySubscriptXSize
        subscript_y_size: i16,             // ySubscriptYSize
        subscript_x_offset: i16,           // ySubscriptXOffset
        subscript_y_offset: i16,           // ySubscriptYOffset
        superscript_x_size: i16,           // ySuperscriptXSize
        superscript_y_size: i16,           // ySuperscriptYSize
        superscript_x_offset: i16,         // ySuperscriptXOffset
        superscript_y_offset: i16,         // ySuperscriptYOffset
        strikeout_size: i16,               // yStrikeoutSize
        strikeout_position: i16,           // yStrikeoutPosition
        family_class: i16,                 // sFamilyClass
        panose: [u8; 10],                  // panose
        unicode_range1: u32,               // ulUnicodeRange1
        unicode_range2: u32,               // ulUnicodeRange2
        unicode_range3: u32,               // ulUnicodeRange3
        unicode_range4: u32,               // ulUnicodeRange4
        vendor_id: Tag,                    // achVendID
        selection_flags: selection::Flags, // fsSelection
        first_character_index: u16,        // usFirstCharIndex
        last_character_index: u16,         // usLastCharIndex
        typographic_ascender: i16,         // sTypoAscender
        typographic_descender: i16,        // sTypoDescender
        typographic_line_gap: i16,         // sTypoLineGap
        windows_ascender: u16,             // usWinAscent
        windows_descender: u16,            // usWinDescent
        code_page_range1: u32,             // ulCodePageRange1
        code_page_range2: u32,             // ulCodePageRange2
        x_height: i16,                     // sxHeight
        cap_height: i16,                   // sCapHeight
        default_character: u16,            // usDefaultChar
        break_character: u16,              // usBreakChar
        max_context: u16,                  // usMaxContext
        lower_optical_point_size: u16,     // usLowerOpticalPointSize
        upper_optical_point_size: u16,     // usUpperOpticalPointSize
    }
}

impl Table {
    /// Prune the ranges of characters to the given characters.
    ///
    /// The first and the last character indices are set to the smallest and the largest of the
    /// characters, capped at the end of the Basic Multilingual Plane, and the bits of the Unicode
    /// ranges none of the characters belongs to are cleared, without setting others.
    pub fn prune<T: IntoIterator<Item = u32>>(&mut self, characters: T) {
        let mut first = u32::MAX;
        let mut last = 0;
        let mut bits = 0u128;
        for character in characters {
            first = first.min(character);
            last = last.max(character);
            let index = unicode::RANGES.partition_point(|(start, _, _)| *start <= character);
            if let Some((_, end, bit)) = index.checked_sub(1).map(|index| unicode::RANGES[index])
                && character <= end
            {
                bits |= 1 << bit;
            }
            if (0x10000..0x110000).contains(&character) {
                bits |= 1 << unicode::NON_PLANE_0;
            }
        }
        // The bits beyond those of the ranges are reserved and kept.
        let mask = bits | !((1u128 << unicode::RESERVED) - 1);
        macro_rules! prune(
            ($table:ident) => ({
                if first <= last {
                    $table.first_character_index = first.min(0xffff) as u16;
                    $table.last_character_index = last.min(0xffff) as u16;
                }
                let value = (($table.unicode_range4 as u128) << 96)
                    | (($table.unicode_range3 as u128) << 64)
                    | (($table.unicode_range2 as u128) << 32)
                    | ($table.unicode_range1 as u128);
                let value = value & mask;
                $table.unicode_range1 = value as u32;
                $table.unicode_range2 = (value >> 32) as u32;
                $table.unicode_range3 = (value >> 64) as u32;
                $table.unicode_range4 = (value >> 96) as u32;
            });
        );
        match self {
            Table::Version0(table) => prune!(table),
            Table::Version1(table) => prune!(table),
            Table::Version2(table) | Table::Version3(table) | Table::Version4(table) => {
                prune!(table)
            }
            Table::Version5(table) => prune!(table),
        }
    }
}

impl crate::value::Read for Table {
    fn read<T: crate::tape::Read>(tape: &mut T) -> Result<Self> {
        Ok(match tape.peek::<u16>()? {
            0 => Table::Version0(tape.take()?),
            1 => Table::Version1(tape.take()?),
            2 => Table::Version2(tape.take()?),
            3 => Table::Version3(tape.take()?),
            4 => Table::Version4(tape.take()?),
            5 => Table::Version5(tape.take()?),
            _ => raise!("found an unknown version of the OS/2 and Windows metrics"),
        })
    }
}

impl crate::value::Write for Table {
    fn write<T: crate::tape::Write>(&self, tape: &mut T) -> Result<()> {
        match self {
            Table::Version0(value) => tape.give(value),
            Table::Version1(value) => tape.give(value),
            Table::Version2(value) | Table::Version3(value) | Table::Version4(value) => {
                tape.give(value)
            }
            Table::Version5(value) => tape.give(value),
        }
    }
}
