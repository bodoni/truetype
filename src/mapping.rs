//! Glyph mappings.

use std::collections::{BTreeMap, BTreeSet};

use crate::{GlyphID, Result};

/// A mapping of glyphs to new identifiers.
///
/// Glyphs absent from the mapping are dropped. The new identifiers increase with the original
/// ones, which keeps the order of glyphs in the tables referring to them, such as coverages and
/// class definitions.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Mapping(BTreeMap<GlyphID, GlyphID>);

/// A type referring to glyphs.
pub trait Remap {
    /// Remap the glyphs, dropping what refers to dropped glyphs, and return whether anything
    /// remains.
    fn remap(&mut self, mapping: &Mapping) -> bool;
}

impl Mapping {
    /// Create an instance given pairs of original and new identifiers, which are to increase
    /// together.
    pub fn new<T: IntoIterator<Item = (GlyphID, GlyphID)>>(pairs: T) -> Result<Self> {
        let values = pairs.into_iter().collect::<BTreeMap<_, _>>();
        if values
            .values()
            .zip(values.values().skip(1))
            .any(|(one, other)| one >= other)
        {
            raise!("found a glyph mapping whose identifiers do not increase together");
        }
        Ok(Self(values))
    }

    /// Create an instance renumbering glyphs consecutively from zero in their order.
    pub fn consecutive<T: IntoIterator<Item = GlyphID>>(glyph_ids: T) -> Self {
        let glyph_ids = glyph_ids.into_iter().collect::<BTreeSet<_>>();
        Self(glyph_ids.into_iter().zip(0..=GlyphID::MAX).collect())
    }

    /// Create an instance keeping glyphs with their identifiers.
    pub fn identity<T: IntoIterator<Item = GlyphID>>(glyph_ids: T) -> Self {
        Self(
            glyph_ids
                .into_iter()
                .map(|glyph_id| (glyph_id, glyph_id))
                .collect(),
        )
    }

    /// Return the new identifier of a glyph if it is kept.
    #[inline]
    pub fn get(&self, glyph_id: GlyphID) -> Option<GlyphID> {
        self.0.get(&glyph_id).copied()
    }

    /// Check if no glyph is kept.
    #[inline]
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Check if the glyphs kept keep their identifiers.
    pub fn is_identity(&self) -> bool {
        self.0.iter().all(|(one, other)| one == other)
    }

    /// Iterate over the original and new identifiers.
    #[inline]
    pub fn iter(&self) -> impl Iterator<Item = (GlyphID, GlyphID)> + '_ {
        self.0.iter().map(|(one, other)| (*one, *other))
    }

    /// Return the number of glyphs kept.
    #[inline]
    pub fn len(&self) -> usize {
        self.0.len()
    }
}

impl<T: Remap> Remap for bytewise::offset::Offset16<T> {
    #[inline]
    fn remap(&mut self, mapping: &Mapping) -> bool {
        self.0.remap(mapping)
    }
}

impl<T: Remap> Remap for bytewise::offset::Offset32<T> {
    #[inline]
    fn remap(&mut self, mapping: &Mapping) -> bool {
        self.0.remap(mapping)
    }
}

impl<T: Remap> Remap for Box<T> {
    #[inline]
    fn remap(&mut self, mapping: &Mapping) -> bool {
        (**self).remap(mapping)
    }
}

#[cfg(test)]
mod tests {
    use super::Mapping;

    #[test]
    fn new() {
        assert!(Mapping::new([(1, 1), (3, 2)]).is_ok());
        assert!(Mapping::new([(1, 2), (3, 2)]).is_err());
        assert!(Mapping::new([(1, 3), (3, 2)]).is_err());
        let mapping = Mapping::consecutive([7, 3, 5]);
        assert_eq!(mapping.iter().collect::<Vec<_>>(), [(3, 0), (5, 1), (7, 2)]);
        assert_eq!(Mapping::identity([2, 4]).get(4), Some(4));
        assert_eq!(Mapping::identity([2, 4]).get(3), None);
        assert!(Mapping::identity([2, 4]).is_identity());
        assert!(!mapping.is_identity());
    }
}
