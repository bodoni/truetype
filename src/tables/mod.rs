//! Tables.

pub mod character_mapping;
pub mod font_header;
pub mod glyph_data;
pub mod glyph_mapping;
pub mod horizontal_header;
pub mod horizontal_metrics;
pub mod kerning;
pub mod maximum_profile;
pub mod names;
pub mod offsets;
pub mod postscript;
pub mod windows_metrics;

pub use character_mapping::Table as CharacterMapping;
pub use font_header::Table as FontHeader;
pub use glyph_data::Table as GlyphData;
pub use glyph_mapping::Table as GlyphMapping;
pub use horizontal_header::Table as HorizontalHeader;
pub use horizontal_metrics::Table as HorizontalMetrics;
pub use kerning::Table as Kerning;
pub use maximum_profile::Table as MaximumProfile;
pub use names::Table as Names;
pub use offsets::Table as Offsets;
pub use postscript::Table as PostScript;
pub use windows_metrics::Table as WindowsMetrics;
