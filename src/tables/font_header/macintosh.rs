//! Macintosh styles.

flags! {
    /// Macintosh style flags.
    pub struct Flags(u16) {
        0b0000_0000_0000_0001 => is_bold,
        0b0000_0000_0000_0010 => is_italic,
        0b0000_0000_0000_0100 => is_underline,
        0b0000_0000_0000_1000 => is_outline,
        0b0000_0000_0001_0000 => is_shadow,
        0b0000_0000_0010_0000 => is_condensed,
        0b0000_0000_0100_0000 => is_extended,
        0b1111_1111_1000_0000 => is_invalid,
    }
}
