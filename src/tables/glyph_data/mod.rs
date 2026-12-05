//! The [glyph data][1].
//!
//! [1]: https://learn.microsoft.com/en-us/typography/opentype/spec/glyf

pub mod component;
pub mod description;
pub mod glyph;
pub mod point;

use std::collections::BTreeSet;

use crate::tables::FontHeader;
use crate::tables::GlyphMapping;
use crate::{GlyphID, Result};

/// Glyph data.
#[derive(Clone, Debug)]
pub struct Table(pub Vec<Option<glyph::Record>>);

dereference! { Table::0 => [Option<glyph::Record>] }

impl Table {
    /// Compute the closure of a set of glyphs.
    ///
    /// The result contains the given glyphs and all the glyphs that they are composed of.
    pub fn closure(&self, glyph_ids: &BTreeSet<GlyphID>) -> BTreeSet<GlyphID> {
        let mut values = glyph_ids.clone();
        let mut glyph_ids = glyph_ids.iter().copied().collect::<Vec<_>>();
        while let Some(glyph_id) = glyph_ids.pop() {
            let description = match self.get(glyph_id as usize) {
                Some(Some(glyph::Record {
                    description: description::Record::Composite(description),
                    ..
                })) => description,
                _ => continue,
            };
            for component in description.components.iter() {
                if values.insert(component.glyph_id) {
                    glyph_ids.push(component.glyph_id);
                }
            }
        }
        values
    }
}

impl<'l> crate::walue::Read<'l> for Table {
    type Parameter = &'l GlyphMapping;

    fn read<T: crate::tape::Read>(tape: &mut T, mapping: &GlyphMapping) -> Result<Self> {
        macro_rules! reject(
            () => (
                raise!("found a malformed glyph-to-location mapping")
            );
            ($index:ident) => (
                raise!("found a malformed glyph-to-location mapping at index {}", $index)
            );
            ($index:ident, $error:ident) => (
                raise!(@context $error, "found a malformed glyph-to-location mapping at index {}", $index)
            );
        );
        let offsets: Vec<_> = match mapping {
            GlyphMapping::HalfOffsets(offsets) => {
                offsets.iter().map(|&offset| 2 * (offset as u64)).collect()
            }
            GlyphMapping::Offsets(offsets) => offsets.iter().map(|&offset| offset as u64).collect(),
        };
        if offsets.is_empty() {
            reject!();
        }
        let glyph_count = offsets.len() - 1;
        let mut glyphs = Vec::with_capacity(glyph_count);
        let position = tape.position()?;
        for i in 0..glyph_count {
            if offsets[i] > offsets[i + 1] {
                reject!(i);
            }
            if offsets[i] == offsets[i + 1] {
                glyphs.push(None);
                continue;
            }
            match tape.jump_take(position, offsets[i]) {
                Ok(glyph) => glyphs.push(Some(glyph)),
                Err(error) => reject!(i, error),
            }
            if tape.position()? > position + offsets[i + 1] {
                reject!(i);
            }
        }
        Ok(Table(glyphs))
    }
}

/// Join the raw data of individual glyphs into glyph data.
pub fn join<T, U>(header: &FontHeader, glyphs: T) -> Result<(Vec<u8>, GlyphMapping)>
where
    T: IntoIterator<Item = U>,
    U: AsRef<[u8]>,
{
    let mut data = vec![];
    let mut sizes = vec![];
    for glyph in glyphs {
        let glyph = glyph.as_ref();
        data.extend_from_slice(glyph);
        let mut size = glyph.len();
        if header.glyph_mapping_format == 0 && size % 2 != 0 {
            data.push(0);
            size += 1;
        }
        sizes.push(size);
    }
    let mapping = GlyphMapping::from_sizes(header, sizes)?;
    Ok((data, mapping))
}

/// Split glyph data into the raw data of individual glyphs.
pub fn split<'l>(data: &'l [u8], mapping: &GlyphMapping) -> Result<Vec<&'l [u8]>> {
    let offsets: Vec<usize> = match mapping {
        GlyphMapping::HalfOffsets(offsets) => {
            offsets.iter().map(|&offset| 2 * offset as usize).collect()
        }
        GlyphMapping::Offsets(offsets) => offsets.iter().map(|&offset| offset as usize).collect(),
    };
    if offsets.is_empty() {
        raise!("found a malformed glyph-to-location mapping");
    }
    let mut glyphs = Vec::with_capacity(offsets.len() - 1);
    for (i, pair) in offsets.windows(2).enumerate() {
        if pair[0] > pair[1] || pair[1] > data.len() {
            raise!("found a malformed glyph-to-location mapping at index {}", i);
        }
        glyphs.push(&data[pair[0]..pair[1]]);
    }
    Ok(glyphs)
}

#[cfg(test)]
mod tests {
    use super::{Table, component, description, glyph};

    #[test]
    fn closure() {
        // The glyphs at 1 and 4 are composed of each other, and the one at 6 lies outside.
        let table = Table(vec![
            Some(simple()),
            Some(composite(&[0, 4])),
            None,
            Some(simple()),
            Some(composite(&[1, 3])),
            Some(composite(&[2, 6])),
        ]);
        assert!(table.closure(&[].into()).is_empty());
        assert_eq!(table.closure(&[0, 2].into()), [0, 2].into());
        assert_eq!(table.closure(&[1].into()), [0, 1, 3, 4].into());
        assert_eq!(table.closure(&[4].into()), [0, 1, 3, 4].into());
        assert_eq!(table.closure(&[5, 7].into()), [2, 5, 6, 7].into());

        fn simple() -> glyph::Record {
            glyph::Record {
                contour_count: 1,
                ..Default::default()
            }
        }

        fn composite(glyph_ids: &[u16]) -> glyph::Record {
            glyph::Record {
                contour_count: -1,
                description: description::Record::Composite(description::Composite {
                    components: glyph_ids
                        .iter()
                        .map(|glyph_id| component::Record {
                            glyph_id: *glyph_id,
                            ..Default::default()
                        })
                        .collect(),
                    instruction_size: 0,
                    instructions: vec![],
                }),
                ..Default::default()
            }
        }
    }
}
