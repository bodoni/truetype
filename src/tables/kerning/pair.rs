//! Pairs.

use crate::GlyphID;

table! {
    /// A kerning pair.
    #[derive(Copy)]
    pub struct Record { // KernPair
        left: GlyphID,  // left
        right: GlyphID, // right
        value: i16,     // value
    }
}
