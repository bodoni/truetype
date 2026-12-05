//! The [font header][1].
//!
//! [1]: https://learn.microsoft.com/en-us/typography/opentype/spec/head

pub mod macintosh;

use crate::{Result, q32};

table! {
    /// A font header.
    #[derive(Copy)]
    pub Table {
        major_version (u16) = { 1 }, // majorVersion

        minor_version (u16) |_, tape| { // minorVersion
            let value = tape.take()?;
            if value != 0 && !cfg!(feature = "ignore-invalid-font-header-versions") {
                raise!("found an unknown minor version of the font header ({value})");
            }
            Ok(value)
        },
                                                       //
        revision             (q32             ), // fontRevision
        checksum_adjustment  (u32             ), // checkSumAdjustment
        magic_number         (u32             ) = { 0x5F0F3CF5 }, // MagicNumber
        flags                (Flags           ), // flags
        units_per_em         (u16             ), // unitsPerEm
        created              (i64             ), // created
        modified             (i64             ), // modified
        min_x                (i16             ), // xMin
        min_y                (i16             ), // yMin
        max_x                (i16             ), // xMax
        max_y                (i16             ), // yMax
        macintosh_flags      (macintosh::Flags), // macStyle
        lowest_ppem          (u16             ), // lowestRecPPEM
        direction_hint       (i16             ), // fontDirectionHint
        glyph_mapping_format (i16             ), // indexToLocFormat
        glyph_data_format    (i16             ), // glyphDataFormat
    }
}

flags! {
    /// Font-header flags.
    pub Flags(u16) {
        0b0000_0000_0000_0001 => is_baseline_at_0,
        0b0000_0000_0000_0010 => is_left_side_bearing_at_0,
        0b1000_0000_0000_0000 => is_invalid,
    }
}

impl Table {
    /// The magic number for computing the checksum adjustment.
    pub const CHECKSUM_ADJUSTMENT: u32 = 0xB1B0AFBA;

    /// Compute the checksum.
    pub fn checksum<T: crate::tape::Read>(tape: &mut T) -> Result<u32> {
        let mut data = vec![];
        tape.read_to_end(&mut data)?;
        let (chunks, remainder) = data.as_chunks::<4>();
        if !remainder.is_empty() {
            raise!("found a malformed table layout");
        }
        let sum = chunks
            .iter()
            .copied()
            .map(u32::from_be_bytes)
            .fold(0u32, |sum, value| sum.wrapping_add(value));
        Ok(Self::CHECKSUM_ADJUSTMENT.wrapping_sub(sum))
    }
}
