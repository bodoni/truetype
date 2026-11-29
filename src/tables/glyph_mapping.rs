//! The [glyph-to-location mapping][1].
//!
//! [1]: https://learn.microsoft.com/en-us/typography/opentype/spec/loca

use crate::Result;
use crate::tables::font_header::FontHeader;
use crate::tables::maximum_profile::MaximumProfile;

/// A glyph-to-location mapping.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum GlyphMapping {
    /// Offsets devided by two.
    HalfOffsets(Vec<u16>),
    /// Offsets.
    Offsets(Vec<u32>),
}

impl GlyphMapping {
    /// Create an instance given the sizes of glyphs.
    pub fn from_sizes<T: IntoIterator<Item = usize>>(
        header: &FontHeader,
        sizes: T,
    ) -> Result<Self> {
        let sizes = sizes.into_iter();
        let mut offsets = Vec::with_capacity(sizes.size_hint().0 + 1);
        let mut offset: usize = 0;
        offsets.push(offset);
        for size in sizes {
            offset = match offset.checked_add(size) {
                Some(value) => value,
                _ => raise!("found too large an offset in the glyph-to-location mapping"),
            };
            offsets.push(offset);
        }
        match header.glyph_mapping_format {
            0 => offsets
                .into_iter()
                .map(|offset| {
                    if offset % 2 != 0 {
                        raise!("found an odd offset in the glyph-to-location mapping");
                    }
                    match u16::try_from(offset / 2) {
                        Ok(value) => Ok(value),
                        _ => raise!("found too large an offset in the glyph-to-location mapping"),
                    }
                })
                .collect::<Result<_>>()
                .map(GlyphMapping::HalfOffsets),
            1 => offsets
                .into_iter()
                .map(|offset| match u32::try_from(offset) {
                    Ok(value) => Ok(value),
                    _ => raise!("found too large an offset in the glyph-to-location mapping"),
                })
                .collect::<Result<_>>()
                .map(GlyphMapping::Offsets),
            _ => raise!("found an unknown format of the glyph-to-location mapping"),
        }
    }
}

impl<'l> crate::walue::Read<'l> for GlyphMapping {
    type Parameter = (&'l FontHeader, &'l MaximumProfile);

    fn read<T: crate::tape::Read>(
        tape: &mut T,
        (header, profile): Self::Parameter,
    ) -> Result<Self> {
        let glyph_count = profile.glyph_count();
        match header.glyph_mapping_format {
            0 => Ok(GlyphMapping::HalfOffsets(tape.take_given(glyph_count + 1)?)),
            1 => Ok(GlyphMapping::Offsets(tape.take_given(glyph_count + 1)?)),
            _ => raise!("found an unknown format of the glyph-to-location mapping"),
        }
    }
}

impl crate::value::Write for GlyphMapping {
    fn write<T: crate::tape::Write>(&self, tape: &mut T) -> Result<()> {
        match self {
            GlyphMapping::HalfOffsets(offsets) => tape.give(&**offsets),
            GlyphMapping::Offsets(offsets) => tape.give(&**offsets),
        }
    }
}
