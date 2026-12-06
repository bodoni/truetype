//! Points.

flags! {
    /// Point flags.
    pub struct Flags(u8) { // Simple Glyph Flags
        0b0000_0001 => is_on_curve,
        0b0000_0010 => is_x_short,
        0b0000_0100 => is_y_short,
        0b0000_1000 => is_repeated,
        0b0001_0000 => is_x_positive,
        0b0001_0000 => is_x_same,
        0b0010_0000 => is_y_positive,
        0b0010_0000 => is_y_same,
        0b0100_0000 => is_overlap_simple,
        0b1000_0000 => is_invalid,
    }
}
