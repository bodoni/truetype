//! Builder and parser of TrueType fonts.

#[macro_use(choices, dereference, flags, jump_take, jump_take_maybe, raise, table)]
extern crate typeface;

pub mod tables;

mod font;
mod tag;

pub use typeface::{Error, Result, q16, q32, tape, u24, value, walue};

pub use font::write;
pub use tag::Tag;

/// A glyph identifier.
pub type GlyphID = u16;

/// Check if a tag is recognized.
#[inline]
pub fn accept(tag: &Tag) -> bool {
    tables::offsets::Header::accept(tag)
}
