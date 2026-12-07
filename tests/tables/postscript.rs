use truetype::value::Read;

#[test]
fn read() {
    use truetype::tables::PostScript;

    match ok!(PostScript::read(&mut setup!(OpenSans, "post"))) {
        PostScript::Version2(ref table) => {
            assert!(table.glyph_count == 938);
            assert!(table.glyph_names.len() == 938);
            assert!(&table.glyph_names[0] == ".notdef");
            assert!(&table.glyph_names[42] == "G");
        }
        _ => unreachable!(),
    }
    match ok!(PostScript::read(&mut setup!(SourceSerif, "post"))) {
        PostScript::Version3(ref table) => {
            assert!(f32::from(table.version) == 3.0);
            assert!(table.underline_position == -75);
        }
        _ => unreachable!(),
    }
}

#[test]
fn remap() {
    use std::io::Cursor;

    use truetype::glyph::{Mapping, Remap};
    use truetype::tables::PostScript;
    use truetype::value::Write;

    let table = ok!(PostScript::read(&mut setup!(OpenSans, "post")));
    let names = |table: &PostScript| match table {
        PostScript::Version2(table) => table
            .glyph_name_indices
            .iter()
            .map(|index| match index {
                258..=32767 => table.glyph_names[*index as usize - 258].clone(),
                _ => format!("standard {index}"),
            })
            .collect::<Vec<_>>(),
        _ => unreachable!(),
    };
    let original = names(&table);
    for mapping in [
        Mapping::identity((0..938).step_by(3)),
        Mapping::consecutive((0..938).step_by(3)),
    ] {
        let mut other = table.clone();
        assert!(other.remap(&mapping));
        // The names of the glyphs kept stay, and the others are .notdef.
        let other = ok!(PostScript::read(&mut Cursor::new(ok!(other.to_bytes()))));
        let actual = names(&other);
        for (glyph_id, name) in actual.iter().enumerate() {
            let expected = mapping
                .iter()
                .find(|(_, other_glyph_id)| *other_glyph_id as usize == glyph_id)
                .map(|(glyph_id, _)| original[glyph_id as usize].clone())
                .unwrap_or_else(|| "standard 0".into());
            assert_eq!(name, &expected);
        }
        // The custom names no glyph kept refers to are dropped.
        match other {
            PostScript::Version2(table) => assert_eq!(table.glyph_names.len(), mapping.len()),
            _ => unreachable!(),
        }
    }
}

#[test]
fn remap_version1() {
    use truetype::glyph::{Mapping, Remap};
    use truetype::tables::PostScript;
    use truetype::tables::postscript::Version1;

    // The names of version 1 follow from the identifiers, so version 1 stays if they are kept
    // and becomes version 2 referring to the standard names otherwise.
    let table = PostScript::Version1(Version1 {
        version: truetype::q32(0x00010000),
        ..Default::default()
    });
    let mut other = table.clone();
    assert!(other.remap(&Mapping::identity([0, 3, 36])));
    assert!(matches!(other, PostScript::Version1(_)));
    let mut other = table;
    assert!(other.remap(&Mapping::consecutive([0, 3, 36])));
    match other {
        PostScript::Version2(table) => {
            assert_eq!(table.glyph_name_indices, [0, 3, 36]);
            assert!(table.glyph_names.is_empty());
        }
        _ => unreachable!(),
    }
}

#[test]
fn shared_names() {
    use std::io::Cursor;

    use truetype::tables::PostScript;
    use truetype::tables::postscript::Version2;
    use truetype::value::Write;

    // Glyphs referring to the same name do not imply more names.
    let table = PostScript::Version2(Version2 {
        version: truetype::q32(0x00020000),
        glyph_count: 4,
        glyph_name_indices: vec![0, 258, 258, 259],
        glyph_names: vec!["a".into(), "b".into()],
        ..Default::default()
    });
    let data = ok!(table.to_bytes());
    match ok!(PostScript::read(&mut Cursor::new(&data))) {
        PostScript::Version2(table) => assert_eq!(table.glyph_names, ["a", "b"]),
        _ => unreachable!(),
    }
}

#[test]
fn write() {
    use std::io::Cursor;

    use truetype::tables::PostScript;
    use truetype::value::Write;

    // Version 3 is written as it is read.
    let table = ok!(PostScript::read(&mut setup!(SourceSerif, "post")));
    let data = ok!(table.to_bytes());
    assert_eq!(data.len(), 32);
    match ok!(PostScript::read(&mut Cursor::new(data))) {
        PostScript::Version3(other) => {
            assert!(f32::from(other.version) == 3.0);
            assert_eq!(other.underline_position, -75);
        }
        _ => unreachable!(),
    }

    // Version 2 is written as it is read.
    let original = crate::support::read(crate::support::Fixture::OpenSans, "post");
    let table = ok!(PostScript::read(&mut Cursor::new(&original)));
    assert_eq!(ok!(table.to_bytes()), original);

    // Version 2 is converted to version 3, which keeps the header.
    let header = match table {
        PostScript::Version2(ref table) => (
            table.italic_angle,
            table.underline_position,
            table.underline_thickness,
            table.is_fixed_pitch,
        ),
        _ => unreachable!(),
    };
    let data = ok!(PostScript::Version3(table.to_version3()).to_bytes());
    assert_eq!(data.len(), 32);
    match ok!(PostScript::read(&mut Cursor::new(data))) {
        PostScript::Version3(other) => {
            assert!(f32::from(other.version) == 3.0);
            assert_eq!(
                (
                    other.italic_angle,
                    other.underline_position,
                    other.underline_thickness,
                    other.is_fixed_pitch,
                ),
                header,
            );
        }
        _ => unreachable!(),
    }
}
