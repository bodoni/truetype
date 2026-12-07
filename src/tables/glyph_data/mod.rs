//! The [glyph data][1].
//!
//! [1]: https://learn.microsoft.com/en-us/typography/opentype/spec/glyf

pub mod component;
pub mod description;
pub mod glyph;
pub mod point;

#[cfg(test)]
mod tests;

use std::collections::BTreeSet;

use crate::glyph::Mapping;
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

impl crate::walue::Read<&GlyphMapping> for Table {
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

/// Remap the raw data of individual glyphs.
///
/// Each glyph kept is placed at its new identifier, with the identifiers of the components of
/// composite glyphs rewritten, and the identifiers that no glyph is mapped to are left empty. The
/// components of the glyphs kept are to be kept too, as they are with the closure.
pub fn remap<T: AsRef<[u8]>>(glyphs: &[T], mapping: &Mapping) -> Result<Vec<Vec<u8>>> {
    let count = mapping
        .iter()
        .map(|(_, glyph_id)| glyph_id as usize + 1)
        .max()
        .unwrap_or(0);
    let mut values = vec![vec![]; count];
    for (glyph_id, other_glyph_id) in mapping.iter() {
        let glyph = match glyphs.get(glyph_id as usize) {
            Some(value) => value,
            _ => raise!("found no glyph to remap ({glyph_id})"),
        };
        let mut glyph = glyph.as_ref().to_vec();
        rewrite(&mut glyph, mapping)?;
        values[other_glyph_id as usize] = glyph;
    }
    Ok(values)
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

// Rewrite the identifiers of the components of a glyph if it is a composite one.
fn rewrite(glyph: &mut [u8], mapping: &Mapping) -> Result<()> {
    use component::Flags;

    let take = |glyph: &[u8], position: usize| -> Result<u16> {
        match glyph.get(position..position + 2) {
            Some(value) => Ok(u16::from_be_bytes([value[0], value[1]])),
            _ => raise!("found a malformed composite glyph"),
        }
    };
    if glyph.len() < 10 || (take(glyph, 0)? as i16) >= 0 {
        return Ok(());
    }
    let mut position = 10;
    loop {
        let flags = Flags(take(glyph, position)?);
        let glyph_id = take(glyph, position + 2)?;
        let other_glyph_id = match mapping.get(glyph_id) {
            Some(value) => value,
            _ => raise!("found a component of a composite glyph that is dropped ({glyph_id})"),
        };
        glyph[position + 2..position + 4].copy_from_slice(&other_glyph_id.to_be_bytes());
        position += 4 + if flags.are_arguments_words() { 4 } else { 2 };
        position += if flags.has_scalar_scale() {
            2
        } else if flags.has_vector_scale() {
            4
        } else if flags.has_matrix_scale() {
            8
        } else {
            0
        };
        if !flags.has_more_components() {
            return Ok(());
        }
    }
}
