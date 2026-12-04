//! Ranges of characters.

use crate::u24;

table! {
    @write
    /// A range of characters.
    #[derive(Copy)]
    pub Record { // UnicodeRange
        start_character  (u24), // startUnicodeValue
        additional_count (u8 ), // additionalCount
    }
}
