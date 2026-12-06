//! Sequential mapping groups.

table! {
    /// A sequential mapping group.
    pub struct Record { // SequentialMapGroup
        start_code: u32,     // startCharCode
        end_code: u32,       // endCharCode
        start_glyph_id: u32, // startGlyphID
    }
}
