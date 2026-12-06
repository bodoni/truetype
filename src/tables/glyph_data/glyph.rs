//! Glyphs.

use crate::tables::glyph_data::description;

table! {
    @read
    /// A glyph.
    pub struct Record { // Glyph Header
        contour_count: i16, // numberOfContours
        min_x: i16,         // xMin
        min_y: i16,         // yMin
        max_x: i16,         // xMax
        max_y: i16,         // yMax

        description: description::Record |this, tape| {
            tape.take_given(this.contour_count)
        },
    }
}
