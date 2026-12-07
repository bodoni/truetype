use std::io::Cursor;

use std::collections::HashMap;

use super::{Format4, Format12, Format14};
use crate::tape::Read;
use crate::u24;
use crate::value::Write;

macro_rules! ok(($result:expr) => ($result.unwrap()));

#[test]
fn format12_from_mapping() {
    let mapping = HashMap::from([
        (0x20, 1),
        (0x21, 2),
        (0x22, 4),
        (0x1f600, 5),
        (0x1f601, 6),
        (0x1f602, 0),
    ]);
    let table = ok!(Format12::from_mapping(
        mapping.iter().map(|(&key, &value)| (key, value))
    ));
    assert_eq!(table.groups.len(), 3);
    let data = ok!(table.to_bytes());
    assert_eq!(data.len(), table.size as usize);
    let other = ok!(Cursor::new(data).take::<Format12>());
    let mut expected = mapping;
    expected.remove(&0x1f602);
    assert_eq!(other.mapping::<u32>(), expected);
}

#[test]
fn format14() {
    #[rustfmt::skip]
    let mut tape = Cursor::new(vec![
        0xffu8, 0xff, // padding
        0x00, 0x0e, 0x00, 0x00, 0x00, 0x36, 0x00, 0x00, 0x00, 0x02, // header
        0x00, 0xfe, 0x00, 0x00, 0x00, 0x00, 0x20, 0x00, 0x00, 0x00, 0x00, // VariationSelector
        0x0e, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x28, // VariationSelector
        0x00, 0x00, 0x00, 0x01, // DefaultUVS
        0x00, 0x00, 0x41, 0x02, // UnicodeRange
        0x00, 0x00, 0x00, 0x02, // NonDefaultUVS
        0x00, 0x4e, 0x00, 0x00, 0x05, // UVSMapping
        0x02, 0x00, 0x00, 0x00, 0x06, // UVSMapping
    ]);
    ok!(tape.jump(2));
    let table = ok!(tape.take::<Format14>());
    assert_eq!(table.size, 54);
    assert_eq!(table.selectors.len(), 2);

    let selector = &table.selectors[0];
    assert_eq!(selector.character, u24(0xfe00));
    let ranges = &ok!(selector.default_sequences.as_ref()).ranges;
    assert_eq!(ranges.len(), 1);
    assert_eq!(ranges[0].start_character, u24(0x41));
    assert_eq!(ranges[0].additional_count, 2);
    assert!(selector.non_default_sequences.is_none());

    let selector = &table.selectors[1];
    assert_eq!(selector.character, u24(0xe0100));
    assert!(selector.default_sequences.is_none());
    let mappings = &ok!(selector.non_default_sequences.as_ref()).mappings;
    assert_eq!(mappings.len(), 2);
    assert_eq!(mappings[1].character, u24(0x20000));
    assert_eq!(mappings[1].glyph_id, 6);

    let mapping = table.mapping::<u32>();
    assert_eq!(mapping.len(), 2);
    assert_eq!(mapping[&(0x4e00, 0xe0100)], 5);
    assert_eq!(mapping[&(0x20000, 0xe0100)], 6);
    assert_eq!(
        table.default_sequences::<u32>(),
        [(0x41, 0xfe00), (0x42, 0xfe00), (0x43, 0xfe00)].into(),
    );
}

#[test]
fn format14_from_mapping() {
    let default = [
        (0x41, 0xfe00),
        (0x42, 0xfe00),
        (0x44, 0xfe00),
        (0x4e00, 0xe0100),
    ];
    let non_default = [((0x4e00, 0xe0101), 5), ((0x20000, 0xe0101), 6)];
    let table = ok!(Format14::from_mapping(non_default, default));
    assert_eq!(table.selectors.len(), 3);
    let data = ok!(table.to_bytes());
    assert_eq!(data.len(), table.size as usize);
    let other = ok!(Cursor::new(data).take::<Format14>());
    assert_eq!(other.default_sequences::<u32>(), default.into());
    assert_eq!(other.mapping::<u32>(), non_default.into());
    let ranges = &ok!(other.selectors[0].default_sequences.as_ref()).ranges;
    assert_eq!(ranges.len(), 2);
    assert_eq!(ranges[0].additional_count, 1);
}

#[test]
fn format4_from_mapping() {
    // Characters 0x20–0x22 map to consecutive glyphs, 0x41–0x42 do not, 0x100 stands alone,
    // and 0x101 maps to glyph zero.
    let mapping = HashMap::from([
        (0x20, 1),
        (0x21, 2),
        (0x22, 3),
        (0x41, 10),
        (0x42, 5),
        (0x100, 7),
        (0x101, 0),
    ]);
    let table = ok!(Format4::from_mapping(
        mapping.iter().map(|(&key, &value)| (key, value))
    ));
    assert_eq!(table.segment_count_x2, 2 * 4);
    assert_eq!(table.search_range, 8);
    assert_eq!(table.entry_selector, 2);
    assert_eq!(table.range_shift, 0);
    assert_eq!(table.glyph_ids, [10, 5]);
    let data = ok!(table.to_bytes());
    assert_eq!(data.len(), table.size as usize);
    let other = ok!(Cursor::new(data).take::<Format4>());
    let mut expected = mapping
        .into_iter()
        .map(|(key, value)| (key as u32, value))
        .collect::<HashMap<_, _>>();
    expected.remove(&0x101);
    assert_eq!(other.mapping::<u32>(), expected);
}
