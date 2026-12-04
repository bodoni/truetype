//! Mappings from characters to glyphs.

use crate::{GlyphID, u24};

table! {
    @write
    /// A mapping from a character to a glyph.
    #[derive(Copy)]
    pub Record { // UVSMapping
        character (u24    ), // unicodeValue
        glyph_id  (GlyphID), // glyphID
    }
}
