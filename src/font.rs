use std::io::Cursor;

use crate::tables::font_header::FontHeader;
use crate::tables::offsets::{Header, Offsets, Record};
use crate::tag::Tag;
use crate::Result;

/// Write a font given its tables.
///
/// The tables are written in the given order, whereas the records in the offset table are sorted
/// by tag, as required by the format. The checksum of each table is computed, and the checksum
/// adjustment in the font header is set accordingly.
pub fn write<T, I, U>(tape: &mut T, version: Tag, tables: I) -> Result<()>
where
    T: crate::tape::Read + crate::tape::Write,
    I: IntoIterator<Item = (Tag, U)>,
    I::IntoIter: ExactSizeIterator,
    U: AsRef<[u8]>,
{
    if !Header::accept(&version) {
        raise!("found an unknown font format");
    }
    let tables = tables.into_iter();
    let table_count = match u16::try_from(tables.len()) {
        Ok(value) => value,
        _ => raise!("found too many tables"),
    };
    let entry_selector = table_count.checked_ilog2().unwrap_or(0) as u16;
    let search_range = (1 << entry_selector) * 16;
    let mut offsets = Offsets {
        header: Header {
            version: version.into(),
            table_count,
            search_range,
            entry_selector,
            range_shift: table_count * 16 - search_range,
        },
        records: Vec::with_capacity(table_count as usize),
    };

    let start = tape.position()?;
    tape.give(&offsets.header)?;
    tape.give_bytes(&vec![0; 16 * table_count as usize])?;

    let mut font_header_position = None;
    let mut total: u32 = 0;
    for (tag, data) in tables {
        let data = data.as_ref();
        if offsets.records.iter().any(|record| record.tag == tag) {
            raise!("found a duplicate table {:?}", tag);
        }
        let size = match u32::try_from(data.len()) {
            Ok(value) => value,
            _ => raise!("found too large a table {:?}", tag),
        };
        let position = tape.position()?;
        let checksum = if tag == b"head" {
            if data.len() < 12 {
                raise!("found a malformed font header");
            }
            font_header_position = Some(position);
            let mut data = data.to_vec();
            data[8..12].fill(0);
            tape.give_bytes(&data)?;
            checksum(&data)
        } else {
            tape.give_bytes(data)?;
            checksum(data)
        };
        tape.give_bytes(&[0; 4][..(4 - size as usize % 4) % 4])?;
        offsets.records.push(Record {
            tag,
            checksum,
            offset: position as u32,
            size,
        });
        total = total.wrapping_add(checksum);
    }
    let end = tape.position()?;

    offsets.records.sort_by_key(|record| record.tag);
    let directory = {
        let mut cursor = Cursor::new(vec![]);
        crate::tape::Write::give(&mut cursor, &offsets)?;
        cursor.into_inner()
    };
    total = total.wrapping_add(checksum(&directory));
    tape.jump(start)?;
    tape.give_bytes(&directory)?;

    match font_header_position {
        Some(position) => {
            tape.jump(position + 8)?;
            tape.give(&FontHeader::CHECKSUM_ADJUSTMENT.wrapping_sub(total))?;
        }
        _ => raise!("found no font header"),
    }
    tape.jump(end)?;
    Ok(())
}

fn checksum(data: &[u8]) -> u32 {
    let (chunks, remainder) = data.as_chunks::<4>();
    let mut total = chunks
        .iter()
        .copied()
        .map(u32::from_be_bytes)
        .fold(0u32, |total, value| total.wrapping_add(value));
    if !remainder.is_empty() {
        let mut chunk = [0; 4];
        chunk[..remainder.len()].copy_from_slice(remainder);
        total = total.wrapping_add(u32::from_be_bytes(chunk));
    }
    total
}
