//! Pairs.

use crate::GlyphID;

table! {
    @write
    /// A kerning pair.
    #[derive(Copy)]
    pub Record { // KernPair
        left  (GlyphID), // left
        right (GlyphID), // right
        value (i16    ), // value
    }
}
