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

    // Version 2 is converted to version 3, which keeps the header.
    let table = ok!(PostScript::read(&mut setup!(OpenSans, "post")));
    assert!(table.to_bytes().is_err());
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
