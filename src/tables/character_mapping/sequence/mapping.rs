//! Mappings from characters to glyphs.

use crate::{GlyphID, u24};

table! {
    /// A mapping from a character to a glyph.
    #[derive(Copy)]
    pub struct Record { // UVSMapping
        character: u24,    // unicodeValue
        glyph_id: GlyphID, // glyphID
    }
}
