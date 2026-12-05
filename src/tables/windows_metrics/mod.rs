//! The [OS/2 and Windows metrics][1].
//!
//! [1]: https://learn.microsoft.com/en-us/typography/opentype/spec/os2

pub mod embedding;
pub mod selection;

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
    @read
    /// OS/2 and Windows metrics of version 0.
    #[derive(Copy)]
    pub Version0 {
        version                 (u16             ), // version
        average_character_width (i16             ), // xAvgCharWidth
        weight_class            (u16             ), // usWeightClass
        width_class             (u16             ), // usWidthClass
        embedding_flags         (embedding::Flags), // fsType
        subscript_x_size        (i16             ), // ySubscriptXSize
        subscript_y_size        (i16             ), // ySubscriptYSize
        subscript_x_offset      (i16             ), // ySubscriptXOffset
        subscript_y_offset      (i16             ), // ySubscriptYOffset
        superscript_x_size      (i16             ), // ySuperscriptXSize
        superscript_y_size      (i16             ), // ySuperscriptYSize
        superscript_x_offset    (i16             ), // ySuperscriptXOffset
        superscript_y_offset    (i16             ), // ySuperscriptYOffset
        strikeout_size          (i16             ), // yStrikeoutSize
        strikeout_position      (i16             ), // yStrikeoutPosition
        family_class            (i16             ), // sFamilyClass
        panose                  ([u8; 10]        ), // panose
        unicode_range1          (u32             ), // ulUnicodeRange1
        unicode_range2          (u32             ), // ulUnicodeRange2
        unicode_range3          (u32             ), // ulUnicodeRange3
        unicode_range4          (u32             ), // ulUnicodeRange4
        vendor_id               (Tag             ), // achVendID
        selection_flags         (selection::Flags), // fsSelection
        first_character_index   (u16             ), // usFirstCharIndex
        last_character_index    (u16             ), // usLastCharIndex
        typographic_ascender    (i16             ), // sTypoAscender
        typographic_descender   (i16             ), // sTypoDescender
        typographic_line_gap    (i16             ), // sTypoLineGap
        windows_ascender        (u16             ), // usWinAscent
        windows_descender       (u16             ), // usWinDescent
    }
}

table! {
    @read
    /// OS/2 and Windows metrics of version 1.
    #[derive(Copy)]
    pub Version1 {
        version                 (u16             ), // version
        average_character_width (i16             ), // xAvgCharWidth
        weight_class            (u16             ), // usWeightClass
        width_class             (u16             ), // usWidthClass
        embedding_flags         (embedding::Flags), // fsType
        subscript_x_size        (i16             ), // ySubscriptXSize
        subscript_y_size        (i16             ), // ySubscriptYSize
        subscript_x_offset      (i16             ), // ySubscriptXOffset
        subscript_y_offset      (i16             ), // ySubscriptYOffset
        superscript_x_size      (i16             ), // ySuperscriptXSize
        superscript_y_size      (i16             ), // ySuperscriptYSize
        superscript_x_offset    (i16             ), // ySuperscriptXOffset
        superscript_y_offset    (i16             ), // ySuperscriptYOffset
        strikeout_size          (i16             ), // yStrikeoutSize
        strikeout_position      (i16             ), // yStrikeoutPosition
        family_class            (i16             ), // sFamilyClass
        panose                  ([u8; 10]        ), // panose
        unicode_range1          (u32             ), // ulUnicodeRange1
        unicode_range2          (u32             ), // ulUnicodeRange2
        unicode_range3          (u32             ), // ulUnicodeRange3
        unicode_range4          (u32             ), // ulUnicodeRange4
        vendor_id               (Tag             ), // achVendID
        selection_flags         (selection::Flags), // fsSelection
        first_character_index   (u16             ), // usFirstCharIndex
        last_character_index    (u16             ), // usLastCharIndex
        typographic_ascender    (i16             ), // sTypoAscender
        typographic_descender   (i16             ), // sTypoDescender
        typographic_line_gap    (i16             ), // sTypoLineGap
        windows_ascender        (u16             ), // usWinAscent
        windows_descender       (u16             ), // usWinDescent
        code_page_range1        (u32             ), // ulCodePageRange1
        code_page_range2        (u32             ), // ulCodePageRange2
    }
}

table! {
    @read
    /// OS/2 and Windows metrics of version 2.
    #[derive(Copy)]
    pub Version2 {
        version                 (u16             ), // version
        average_character_width (i16             ), // xAvgCharWidth
        weight_class            (u16             ), // usWeightClass
        width_class             (u16             ), // usWidthClass
        embedding_flags         (embedding::Flags), // fsType
        subscript_x_size        (i16             ), // ySubscriptXSize
        subscript_y_size        (i16             ), // ySubscriptYSize
        subscript_x_offset      (i16             ), // ySubscriptXOffset
        subscript_y_offset      (i16             ), // ySubscriptYOffset
        superscript_x_size      (i16             ), // ySuperscriptXSize
        superscript_y_size      (i16             ), // ySuperscriptYSize
        superscript_x_offset    (i16             ), // ySuperscriptXOffset
        superscript_y_offset    (i16             ), // ySuperscriptYOffset
        strikeout_size          (i16             ), // yStrikeoutSize
        strikeout_position      (i16             ), // yStrikeoutPosition
        family_class            (i16             ), // sFamilyClass
        panose                  ([u8; 10]        ), // panose
        unicode_range1          (u32             ), // ulUnicodeRange1
        unicode_range2          (u32             ), // ulUnicodeRange2
        unicode_range3          (u32             ), // ulUnicodeRange3
        unicode_range4          (u32             ), // ulUnicodeRange4
        vendor_id               (Tag             ), // achVendID
        selection_flags         (selection::Flags), // fsSelection
        first_character_index   (u16             ), // usFirstCharIndex
        last_character_index    (u16             ), // usLastCharIndex
        typographic_ascender    (i16             ), // sTypoAscender
        typographic_descender   (i16             ), // sTypoDescender
        typographic_line_gap    (i16             ), // sTypoLineGap
        windows_ascender        (u16             ), // usWinAscent
        windows_descender       (u16             ), // usWinDescent
        code_page_range1        (u32             ), // ulCodePageRange1
        code_page_range2        (u32             ), // ulCodePageRange2
        x_height                (i16             ), // sxHeight
        cap_height              (i16             ), // sCapHeight
        default_character       (u16             ), // usDefaultChar
        break_character         (u16             ), // usBreakChar
        max_context             (u16             ), // usMaxContext
    }
}

/// OS/2 and Windows metrics of version 3.
pub type Version3 = Version2;

/// OS/2 and Windows metrics of version 4.
pub type Version4 = Version2;

table! {
    @read
    /// OS/2 and Windows metrics of version 5.
    #[derive(Copy)]
    pub Version5 {
        version                  (u16             ), // version
        average_character_width  (i16             ), // xAvgCharWidth
        weight_class             (u16             ), // usWeightClass
        width_class              (u16             ), // usWidthClass
        embedding_flags          (embedding::Flags), // fsType
        subscript_x_size         (i16             ), // ySubscriptXSize
        subscript_y_size         (i16             ), // ySubscriptYSize
        subscript_x_offset       (i16             ), // ySubscriptXOffset
        subscript_y_offset       (i16             ), // ySubscriptYOffset
        superscript_x_size       (i16             ), // ySuperscriptXSize
        superscript_y_size       (i16             ), // ySuperscriptYSize
        superscript_x_offset     (i16             ), // ySuperscriptXOffset
        superscript_y_offset     (i16             ), // ySuperscriptYOffset
        strikeout_size           (i16             ), // yStrikeoutSize
        strikeout_position       (i16             ), // yStrikeoutPosition
        family_class             (i16             ), // sFamilyClass
        panose                   ([u8; 10]        ), // panose
        unicode_range1           (u32             ), // ulUnicodeRange1
        unicode_range2           (u32             ), // ulUnicodeRange2
        unicode_range3           (u32             ), // ulUnicodeRange3
        unicode_range4           (u32             ), // ulUnicodeRange4
        vendor_id                (Tag             ), // achVendID
        selection_flags          (selection::Flags), // fsSelection
        first_character_index    (u16             ), // usFirstCharIndex
        last_character_index     (u16             ), // usLastCharIndex
        typographic_ascender     (i16             ), // sTypoAscender
        typographic_descender    (i16             ), // sTypoDescender
        typographic_line_gap     (i16             ), // sTypoLineGap
        windows_ascender         (u16             ), // usWinAscent
        windows_descender        (u16             ), // usWinDescent
        code_page_range1         (u32             ), // ulCodePageRange1
        code_page_range2         (u32             ), // ulCodePageRange2
        x_height                 (i16             ), // sxHeight
        cap_height               (i16             ), // sCapHeight
        default_character        (u16             ), // usDefaultChar
        break_character          (u16             ), // usBreakChar
        max_context              (u16             ), // usMaxContext
        lower_optical_point_size (u16             ), // usLowerOpticalPointSize
        upper_optical_point_size (u16             ), // usUpperOpticalPointSize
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
