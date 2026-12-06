//! Builder and parser of TrueType fonts.

#[macro_use(choices, dereference, flags, graph, raise, table)]
extern crate bytewise;

pub mod glyph;
pub mod tables;

mod font;
mod tag;

pub use bytewise::{Error, Result, q16, q32, tape, u24, value, walue};

pub use font::write;
pub use glyph::ID as GlyphID;
pub use tag::Tag;

/// Check if a tag is recognized.
#[inline]
pub fn accept(tag: &Tag) -> bool {
    tables::Offsets::accept(tag)
}
