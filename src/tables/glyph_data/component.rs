//! The components.

use crate::{GlyphID, Result, q16};

table! {
    /// A component of a composite glyph.
    #[derive(Copy)]
    pub Record { // Component Glyph Table
        flags    (Flags  ), // flags
        glyph_id (GlyphID), // glyphIndex

        arguments (Arguments) |this, tape| { // argument1, argument2
            tape.take_given(this.flags)
        },

        options (Options) |this, tape| {
            tape.take_given(this.flags)
        },
    }
}

flags! {
    @define
    /// Component flags.
    pub Flags(u16) { // Component Glyph Flags
        0b0000_0000_0000_0001 => are_arguments_words,
        0b0000_0000_0000_0010 => are_arguments_xy,
        0b0000_0000_0000_0100 => should_round_xy_to_grid,
        0b0000_0000_0000_1000 => has_scalar_scale,
        0b0000_0000_0010_0000 => has_more_components,
        0b0000_0000_0100_0000 => has_vector_scale,
        0b0000_0000_1000_0000 => has_matrix_scale,
        0b0000_0001_0000_0000 => has_instructions,
        0b0000_0010_0000_0000 => should_use_metrics,
        0b0000_0100_0000_0000 => has_overlap,
        0b0000_1000_0000_0000 => is_offset_scaled,
        0b0001_0000_0000_0000 => is_offset_unscaled,
        0b1110_0000_0001_0000 => is_invalid,
    }
}

#[cfg(not(feature = "ignore-invalid-component-flags"))]
flags!(@read pub Flags(u16));

#[cfg(feature = "ignore-invalid-component-flags")]
impl crate::value::Read for Flags {
    #[inline]
    fn read<T: crate::tape::Read>(tape: &mut T) -> Result<Self> {
        Ok(Self(tape.take()?))
    }
}

/// Arguments of a component.
#[derive(Clone, Copy, Debug)]
pub enum Arguments {
    /// Offsets relative to the current point.
    Offsets(i16, i16),
    /// Indices of the points to match.
    Indices(u16, u16),
}

/// Options of a component.
#[derive(Clone, Copy, Debug, Default)]
pub enum Options {
    /// No options.
    #[default]
    None,
    /// A scaling coefficient for both coordinates.
    Scalar(q16),
    /// Separate scaling coefficients for the two coordinates.
    Vector(q16, q16),
    /// A 2-by-2 affine transformation matrix.
    Matrix(q16, q16, q16, q16),
}

impl Default for Arguments {
    #[inline]
    fn default() -> Self {
        Self::Offsets(0, 0)
    }
}

impl crate::walue::Read<'static> for Arguments {
    type Parameter = Flags;

    fn read<T: crate::tape::Read>(tape: &mut T, flags: Flags) -> Result<Self> {
        match (flags.are_arguments_words(), flags.are_arguments_xy()) {
            (true, true) => {
                let x = tape.take::<i16>()?;
                let y = tape.take::<i16>()?;
                Ok(Self::Offsets(x, y))
            }
            (false, true) => {
                let x = tape.take::<i8>()? as i16;
                let y = tape.take::<i8>()? as i16;
                Ok(Self::Offsets(x, y))
            }
            (true, false) => {
                let i = tape.take::<u16>()?;
                let j = tape.take::<u16>()?;
                Ok(Self::Indices(i, j))
            }
            (false, false) => {
                let i = tape.take::<u8>()? as u16;
                let j = tape.take::<u8>()? as u16;
                Ok(Self::Indices(i, j))
            }
        }
    }
}

impl crate::walue::Read<'static> for Options {
    type Parameter = Flags;

    fn read<T: crate::tape::Read>(tape: &mut T, flags: Flags) -> Result<Self> {
        if flags.has_scalar_scale() {
            Ok(Self::Scalar(tape.take()?))
        } else if flags.has_vector_scale() {
            Ok(Self::Vector(tape.take()?, tape.take()?))
        } else if flags.has_matrix_scale() {
            Ok(Self::Matrix(
                tape.take()?,
                tape.take()?,
                tape.take()?,
                tape.take()?,
            ))
        } else {
            Ok(Self::None)
        }
    }
}
