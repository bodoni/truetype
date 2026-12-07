use crate::Result;
use crate::glyph::Mapping;
use crate::tables::glyph_data::component;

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
