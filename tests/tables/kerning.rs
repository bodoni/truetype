use std::io::Cursor;

use truetype::tables::Kerning;
use truetype::tables::kerning::{Format0, Record, pair};
use truetype::value::{Read, Write};

use crate::support::Fixture;

#[test]
fn format0_from_pairs() {
    let table = ok!(Kerning::read(&mut setup!(UbuntuCondensed, "kern")));
    let record = match &table.records[0] {
        Record::Format0(record) => record,
        _ => unreachable!(),
    };

    // Rebuilding from the pairs in any order gives the same subtable.
    let other = ok!(Format0::from_pairs(
        record.flags,
        record.pairs.iter().rev().copied()
    ));
    assert_eq!(
        ok!(Record::Format0(other).to_bytes()),
        ok!(table.records[0].to_bytes()),
    );

    // Pruning to pairs of kept glyphs gives a consistent subtable.
    let pairs = record
        .pairs
        .iter()
        .filter(|pair| pair.left < 100 && pair.right < 100)
        .copied()
        .collect::<Vec<_>>();
    assert!(!pairs.is_empty());
    let other = ok!(Format0::from_pairs(record.flags, pairs.clone()));
    assert_eq!(other.pair_count as usize, pairs.len());
    assert_eq!(other.size as usize, 14 + 6 * pairs.len());
    let power = 1 << (pairs.len() as u32).ilog2();
    assert_eq!(other.search_range as usize, 6 * power);
    assert_eq!(other.entry_selector as u32, (power as u32).ilog2());
    assert_eq!(other.range_shift as usize, 6 * (pairs.len() - power));
    let data = ok!(Record::Format0(other).to_bytes());
    match ok!(Record::read(&mut Cursor::new(data))) {
        Record::Format0(other) => {
            let values = |pairs: &[pair::Record]| {
                pairs
                    .iter()
                    .map(|pair| (pair.left, pair.right, pair.value))
                    .collect::<Vec<_>>()
            };
            assert_eq!(values(&other.pairs), values(&pairs));
        }
        _ => unreachable!(),
    }
}

#[test]
fn read() {
    // The length of the subtable has overflowed, and the number of pairs is relied on.
    let table = ok!(Kerning::read(&mut setup!(OpenSans, "kern")));
    assert_eq!(table.records.len(), 1);
    match &table.records[0] {
        Record::Format0(record) => {
            assert!(record.flags.is_horizontal());
            assert_eq!(record.flags.format(), 0);
            assert_eq!(record.pair_count, 18694);
            assert_eq!(record.pairs.len(), 18694);
            assert_eq!(record.size, (14 + 6 * 18694) as u16);
        }
        _ => unreachable!(),
    }

    let table = ok!(Kerning::read(&mut setup!(UbuntuCondensed, "kern")));
    match &table.records[0] {
        Record::Format0(record) => assert_eq!(record.pairs.len(), 8401),
        _ => unreachable!(),
    }
}

#[test]
fn read_apple() {
    // The header of the version of Apple has a 32-bit version and a 32-bit number of subtables.
    let data = [0x00, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00];
    assert!(Kerning::read(&mut Cursor::new(&data[..])).is_err());
}

#[test]
fn remap() {
    use truetype::glyph::{Mapping, Remap};

    let table = ok!(Kerning::read(&mut setup!(UbuntuCondensed, "kern")));
    let pairs = |table: &Kerning| match &table.records[0] {
        Record::Format0(record) => record
            .pairs
            .iter()
            .map(|pair| (pair.left, pair.right, pair.value))
            .collect::<Vec<_>>(),
        _ => unreachable!(),
    };
    // The pairs of the glyphs kept stay with the glyphs renumbered.
    let mapping = Mapping::consecutive((0..200).step_by(2));
    let mut other = table.clone();
    assert!(other.remap(&mapping));
    let expected = pairs(&table)
        .into_iter()
        .filter_map(|(left, right, value)| Some((mapping.get(left)?, mapping.get(right)?, value)))
        .collect::<Vec<_>>();
    assert!(!expected.is_empty());
    assert_eq!(pairs(&other), expected);
    let data = ok!(other.to_bytes());
    let another = ok!(Kerning::read(&mut Cursor::new(&data)));
    assert_eq!(pairs(&another), expected);
    // The subtable is dropped if no pair remains.
    let mut other = table.clone();
    assert!(other.remap(&Mapping::identity([0])));
    assert!(other.records.is_empty());
}

#[test]
fn write() {
    // The tables are written exactly as they are read, including the overflowed length.
    for (fixture, size) in [
        (Fixture::OpenSans, 112182),
        (Fixture::UbuntuCondensed, 50424),
    ] {
        let data = ok!(std::fs::read(fixture.path()));
        let offset = fixture.offset("kern") as usize;
        let original = &data[offset..offset + size];
        let table = ok!(Kerning::read(&mut Cursor::new(original)));
        assert_eq!(ok!(table.to_bytes()), original);
    }
}
