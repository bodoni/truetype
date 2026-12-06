//! The font selection.

flags! {
    /// Font-selection flags.
    pub struct Flags(u16) {
        0b0000_0000_0000_0001 => is_italic,
        0b0000_0000_0000_0010 => is_underline,
        0b0000_0000_0000_0100 => is_negative,
        0b0000_0000_0000_1000 => is_outline,
        0b0000_0000_0001_0000 => is_strikeout,
        0b0000_0000_0010_0000 => is_bold,
        0b0000_0000_0100_0000 => is_regular,
        0b0000_0000_1000_0000 => should_use_typographic_metrics,
        0b0000_0001_0000_0000 => is_wws,
        0b0000_0010_0000_0000 => is_oblique,
        0b1111_1100_0000_0000 => is_invalid,
    }
}
