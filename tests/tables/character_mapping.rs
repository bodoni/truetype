use truetype::value::Read;

use crate::support::Fixture;

#[test]
fn encoding_format12() {
    use truetype::tables::CharacterMapping;
    use truetype::tables::character_mapping::encoding;

    let table = ok!(CharacterMapping::read(&mut setup!(MPlus2P, "cmap")));
    let tables = encodings(&table);
    assert!(tables.len() == 6);
    for index in [1, 5] {
        match &tables[index] {
            encoding::Record::Format12(table) => {
                assert!(table.group_count == 3849);
                assert!(table.groups.len() == 3849);
                let ranges = table.codes::<u32>();
                assert!(ranges.len() == 3849);
                assert!(ranges[0] == (32, 126));
                assert!(ranges[3848] == (983040, 983040));
                assert!(ranges.iter().all(|(start, end)| start <= end));
                assert!(ranges.windows(2).all(|pair| pair[0].1 < pair[1].0));
                let mut codes = ranges
                    .into_iter()
                    .flat_map(|(start, end)| start..=end)
                    .collect::<Vec<_>>();
                assert!(codes.len() == 8545);
                let mut other = table.mapping::<u32>().into_keys().collect::<Vec<_>>();
                codes.sort();
                other.sort();
                assert!(codes == other);
            }
            _ => unreachable!(),
        }
    }
}

#[test]
fn encoding_format14() {
    use truetype::tables::CharacterMapping;
    use truetype::tables::character_mapping::encoding;
    use truetype::u24;

    let table = ok!(CharacterMapping::read(&mut setup!(MPlus2P, "cmap")));
    let table = ok!(encodings(&table).into_iter().find_map(|table| match table {
        encoding::Record::Format14(table) => Some(table),
        _ => None,
    }));
    assert_eq!(table.selectors.len(), 7);
    assert_eq!(table.selectors[0].character, u24(0xE0100));
    let range_count = table
        .selectors
        .iter()
        .flat_map(|selector| selector.default_sequences.iter())
        .map(|table| table.ranges.len())
        .sum::<usize>();
    assert_eq!(range_count, 6);
    let mapping_count = table
        .selectors
        .iter()
        .flat_map(|selector| selector.non_default_sequences.iter())
        .map(|table| table.mappings.len())
        .sum::<usize>();
    assert_eq!(mapping_count, 280);

    let mapping = table.mapping::<u32>();
    assert_eq!(mapping.len(), 280);
    assert_eq!(mapping[&(0x5026, 0xE0101)], 8591);
    assert_eq!(mapping[&(0x5026, 0xE0103)], 8591);
    assert_eq!(mapping[&(0x5132, 0xE0101)], 8677);
    assert!(!mapping.contains_key(&(0x5026, 0xE0100)));
}

#[test]
fn encoding_format4() {
    use truetype::tables::CharacterMapping;
    use truetype::tables::character_mapping::encoding;

    let table = ok!(CharacterMapping::read(&mut setup!(SourceSerif, "cmap")));
    let tables = encodings(&table);
    assert!(tables.len() == 3);
    match &tables[0] {
        encoding::Record::Format4(table) => {
            assert!(table.segment_count_x2 == 2 * 103);
            assert!(table.search_range == 2 * (1 << 103f64.log2().floor() as usize));
            assert!(table.end_codes.len() == 103);
            assert!(table.start_codes.len() == 103);
            assert!(table.id_deltas.len() == 103);
            assert!(table.id_range_offsets.len() == 103);
            assert!(table.glyph_ids.len() == 353);
            assert!(table.mapping::<u32>() == Fixture::SourceSerif.mappings()[0]);
        }
        _ => unreachable!(),
    }
    match &tables[2] {
        encoding::Record::Format4(table) => {
            assert!(table.segment_count_x2 == 2 * 103);
        }
        _ => unreachable!(),
    }
}

#[test]
fn encoding_format6() {
    use truetype::tables::CharacterMapping;
    use truetype::tables::character_mapping::encoding;

    let table = ok!(CharacterMapping::read(&mut setup!(SourceSerif, "cmap")));
    let tables = encodings(&table);
    assert!(tables.len() == 3);
    match &tables[1] {
        encoding::Record::Format6(table) => {
            assert!(table.first_code == 9);
            assert!(table.entry_count == 247);
            assert!(table.glyph_ids.len() == 247);
        }
        _ => unreachable!(),
    }
}

#[test]
fn encoding_formats() {
    use truetype::tables::CharacterMapping;
    use truetype::tables::character_mapping::encoding;

    let fixtures = &[
        Fixture::MPlus2P,
        Fixture::OpenSans,
        Fixture::SourceSerif,
        Fixture::VeraMono,
    ];
    for fixture in fixtures {
        let table = ok!(CharacterMapping::read(&mut crate::support::setup(
            *fixture,
            Some("cmap"),
        )));
        let expected_mappings = fixture.mappings();
        let encodings = encodings(&table);
        assert!(encodings.len() == expected_mappings.len());
        for (encoding, expected_mapping) in encodings.into_iter().zip(expected_mappings) {
            let mut mapping = match encoding {
                encoding::Record::Format0(encoding) => encoding.mapping::<u32>(),
                encoding::Record::Format4(encoding) => encoding.mapping::<u32>(),
                encoding::Record::Format6(encoding) => encoding.mapping::<u32>(),
                encoding::Record::Format12(encoding) => encoding.mapping::<u32>(),
                &encoding::Record::Format14(_) => continue,
                _ => unreachable!(),
            };
            mapping.retain(|_, value| value != &0);
            assert!(mapping == expected_mapping);
        }
    }
}

#[test]
fn encoding_mapping() {
    use truetype::tables::CharacterMapping;

    let cases = [
        (Fixture::MPlus2P, 1),
        (Fixture::SourceSerif, 0),
        (Fixture::VeraMono, 1),
    ];
    for (fixture, index) in cases {
        let table = ok!(CharacterMapping::read(&mut crate::support::setup(
            fixture,
            Some("cmap"),
        )));
        let mut mapping = ok!(ok!(table.select()).mapping::<u32>());
        mapping.retain(|_, value| value != &0);
        assert!(mapping == fixture.mappings()[index]);
    }
    let table = ok!(CharacterMapping::read(&mut setup!(MPlus2P, "cmap")));
    assert!(encodings(&table)[2].mapping::<u32>().is_err());
}

#[test]
fn header() {
    use truetype::tables::CharacterMapping;

    let table = ok!(CharacterMapping::read(&mut setup!(SourceSerif, "cmap")));
    assert!(table.version == 0);
    assert!(table.record_count == 3);
}

#[test]
fn records() {
    use truetype::tables::CharacterMapping;

    let table = ok!(CharacterMapping::read(&mut setup!(SourceSerif, "cmap")));
    let tables = &table.records;
    assert!(tables.len() == 3);
    assert!(tables[0].platform_id == 0);
    assert!(tables[0].encoding_id == 3);
    assert!(tables[1].platform_id == 1);
    assert!(tables[1].encoding_id == 0);
    assert!(tables[2].platform_id == 3);
    assert!(tables[2].encoding_id == 1);
}

#[test]
fn remap() {
    use truetype::mapping::{Mapping, Remap};
    use truetype::tables::CharacterMapping;
    use truetype::value::Write;

    for fixture in [Fixture::MPlus2P, Fixture::SourceSerif, Fixture::VeraMono] {
        let table = ok!(CharacterMapping::read(&mut crate::support::setup(
            fixture,
            Some("cmap")
        )));
        let original = ok!(ok!(table.select()).mapping::<u32>());
        let glyph_ids = (0x20..0x7F)
            .filter_map(|code| original.get(&code).copied())
            .chain([0])
            .collect::<std::collections::BTreeSet<_>>();
        for mapping in [
            Mapping::identity(glyph_ids.iter().copied()),
            Mapping::consecutive(glyph_ids.iter().copied()),
        ] {
            let mut other = table.clone();
            assert!(other.remap(&mapping));
            let other: CharacterMapping =
                ok!(Read::read(&mut std::io::Cursor::new(ok!(other.to_bytes()))));
            // The characters of the glyphs kept stay, and the others are dropped.
            let expected = original
                .iter()
                .filter_map(|(code, glyph_id)| Some((*code, mapping.get(*glyph_id)?)))
                .filter(|(_, glyph_id)| *glyph_id != 0)
                .collect::<std::collections::HashMap<_, _>>();
            let mut actual = ok!(ok!(other.select()).mapping::<u32>());
            actual.retain(|_, glyph_id| *glyph_id != 0);
            assert_eq!(actual, expected);
            assert_eq!(other.records.len(), table.records.len());
            // The variation sequences of the glyphs kept stay too.
            let sequences = |table: &CharacterMapping| {
                table
                    .records
                    .iter()
                    .find_map(|record| match &*record.encoding {
                        truetype::tables::character_mapping::encoding::Record::Format14(table) => {
                            Some(table.mapping::<u32>())
                        }
                        _ => None,
                    })
            };
            if let Some(original) = sequences(&table) {
                let expected = original
                    .iter()
                    .filter_map(|(key, glyph_id)| Some((*key, mapping.get(*glyph_id)?)))
                    .collect::<std::collections::HashMap<_, _>>();
                assert_eq!(ok!(sequences(&other)), expected);
            }
        }
    }
}

#[test]
fn select() {
    use truetype::tables::CharacterMapping;

    let table = ok!(CharacterMapping::read(&mut setup!(MPlus2P, "cmap")));
    assert!(std::ptr::eq(
        ok!(table.select()),
        &*table.records[1].encoding
    ));
    let table = ok!(CharacterMapping::read(&mut setup!(SourceSerif, "cmap")));
    assert!(std::ptr::eq(
        ok!(table.select()),
        &*table.records[0].encoding
    ));
    let table = ok!(CharacterMapping::read(&mut setup!(VeraMono, "cmap")));
    assert!(std::ptr::eq(
        ok!(table.select()),
        &*table.records[1].encoding
    ));
}

#[test]
fn write() {
    use truetype::tables::CharacterMapping;
    use truetype::tables::character_mapping::encoding;
    use truetype::value::Write;

    for mut tape in [setup!(MPlus2P, "cmap"), setup!(SourceSerif, "cmap")] {
        let table = ok!(CharacterMapping::read(&mut tape));
        let data = ok!(table.to_bytes());
        let other: CharacterMapping = ok!(Read::read(&mut std::io::Cursor::new(&data)));
        assert_eq!(other.records.len(), table.records.len());
        for (one, other) in encodings(&table).into_iter().zip(encodings(&other)) {
            match (one, other) {
                (encoding::Record::Format14(one), encoding::Record::Format14(other)) => {
                    assert_eq!(one.mapping::<u32>(), other.mapping::<u32>());
                    assert_eq!(
                        one.default_sequences::<u32>(),
                        other.default_sequences::<u32>(),
                    );
                }
                (one, other) => assert_eq!(ok!(one.mapping::<u32>()), ok!(other.mapping::<u32>())),
            }
        }
        // Identical encodings are written once.
        let offset = |index: usize| {
            let start = 4 + 8 * index + 4;
            u32::from_be_bytes(ok!(data[start..(start + 4)].try_into()))
        };
        let encodings = encodings(&table);
        for (i, one) in encodings.iter().enumerate() {
            for (j, another) in encodings.iter().enumerate() {
                if ok!(one.to_bytes()) == ok!(another.to_bytes()) {
                    assert_eq!(offset(i), offset(j));
                }
            }
        }
    }
}

#[test]
fn write_from_mapping() {
    use truetype::tables::CharacterMapping;
    use truetype::tables::character_mapping::encoding;

    let table = ok!(CharacterMapping::read(&mut setup!(MPlus2P, "cmap")));
    let mapping = ok!(ok!(table.select()).mapping::<u32>());
    let other = ok!(encoding::Format12::from_mapping(
        mapping.iter().map(|(&key, &value)| (key, value))
    ));
    assert_eq!(other.mapping::<u32>(), mapping);
    let other = ok!(encoding::Format4::from_mapping(
        mapping
            .iter()
            .filter(|(key, _)| **key < 0xFFFF)
            .map(|(&key, &value)| (key as u16, value))
    ));
    let expected = mapping
        .into_iter()
        .filter(|(key, _)| *key < 0xFFFF)
        .collect::<std::collections::HashMap<_, _>>();
    assert_eq!(other.mapping::<u32>(), expected);
}

fn encodings(
    table: &truetype::tables::CharacterMapping,
) -> Vec<&truetype::tables::character_mapping::encoding::Record> {
    table
        .records
        .iter()
        .map(|record| &*record.encoding)
        .collect()
}
