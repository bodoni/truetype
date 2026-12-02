//! Embedding licensing rights.

flags! {
    @define
    /// Embedding licensing-rights flags.
    pub Flags(u16) {
        0b0000_0000_0000_0010 => has_restricted_license,
        0b0000_0000_0000_0100 => allows_preview_and_print,
        0b0000_0000_0000_1000 => allows_editable,
        0b0000_0001_0000_0000 => forbids_subsetting,
        0b0000_0010_0000_0000 => is_bitmap_only,
        0b1111_1100_1111_0001 => is_invalid,
    }
}

#[cfg(not(feature = "ignore-invalid-embedding-flags"))]
flags!(@read pub Flags(u16));

#[cfg(feature = "ignore-invalid-embedding-flags")]
impl crate::value::Read for Flags {
    #[inline]
    fn read<T: crate::tape::Read>(tape: &mut T) -> crate::Result<Self> {
        Ok(Self(tape.take()?))
    }
}
