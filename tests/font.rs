#[macro_use]
mod support;

use std::io::Cursor;

use truetype::tables::{FontHeader, Offsets};
use truetype::tape::Read;

#[test]
fn opentype() {
    write(setup!(SourceSerif));
}

#[test]
fn truetype() {
    write(setup!(OpenSans));
}

fn write(mut file: std::fs::File) {
    let offsets: Offsets = ok!(file.take());
    let mut tables = vec![];
    for record in offsets.records.iter().rev() {
        ok!(file.jump(record.offset as u64));
        tables.push((record.tag, ok!(file.take_bytes(record.size as usize))));
    }

    let mut cursor = Cursor::new(vec![]);
    ok!(truetype::write(
        &mut cursor,
        offsets.header.version.into(),
        tables.iter().map(|(tag, data)| (*tag, data)),
    ));

    ok!(cursor.jump(0));
    let other: Offsets = ok!(cursor.take());
    assert_eq!(other.header.version, offsets.header.version);
    assert_eq!(other.header.table_count, offsets.header.table_count);
    assert_eq!(other.header.search_range, offsets.header.search_range);
    assert_eq!(other.header.entry_selector, offsets.header.entry_selector);
    assert_eq!(other.header.range_shift, offsets.header.range_shift);
    for (record, other) in offsets.records.iter().zip(other.records.iter()) {
        assert_eq!(record.tag, other.tag);
        assert_eq!(record.size, other.size);
        assert_eq!(record.checksum, other.checksum);
        assert_eq!(other.checksum, ok!(other.checksum(&mut cursor)));
        assert_eq!(other.offset % 4, 0);
        ok!(cursor.jump(other.offset as u64));
        let data = ok!(cursor.take_bytes(other.size as usize));
        let (_, original) = ok!(tables.iter().find(|(tag, _)| tag == &other.tag));
        if other.tag == b"head" {
            assert_eq!(data[..8], original[..8]);
            assert_eq!(data[12..], original[12..]);
        } else {
            assert_eq!(&data, original);
        }
    }

    ok!(cursor.jump(0));
    assert_eq!(ok!(FontHeader::checksum(&mut cursor)), 0);
}
