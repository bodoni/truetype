use std::io::Cursor;

use truetype::tables::{FontHeader, GlyphMapping, MaximumProfile};
use truetype::tape::Read as TapeRead;
use truetype::value::{Read as ValueRead, Write};
use truetype::walue::Read as WalueRead;

#[test]
fn from_sizes() {
    let header = ok!(FontHeader::read(&mut setup!(OpenSans, "head")));
    let profile = ok!(MaximumProfile::read(&mut setup!(OpenSans, "maxp")));
    let mapping = ok!(GlyphMapping::read(
        &mut setup!(OpenSans, "loca"),
        (&header, &profile),
    ));
    let offsets = match &mapping {
        GlyphMapping::HalfOffsets(offsets) => offsets,
        _ => unreachable!(),
    };
    let sizes = offsets
        .windows(2)
        .map(|pair| 2 * (pair[1] - pair[0]) as usize)
        .collect::<Vec<_>>();
    assert_eq!(sizes.len(), profile.glyph_count());
    assert_eq!(
        ok!(GlyphMapping::from_sizes(&header, sizes.iter().copied())),
        mapping,
    );

    let mut other = header;
    other.glyph_mapping_format = 1;
    let expected = offsets
        .iter()
        .map(|offset| 2 * *offset as u32)
        .collect::<Vec<_>>();
    assert_eq!(
        ok!(GlyphMapping::from_sizes(&other, sizes.iter().copied())),
        GlyphMapping::Offsets(expected),
    );

    assert!(GlyphMapping::from_sizes(&header, [2, 3]).is_err());
    assert!(GlyphMapping::from_sizes(&header, [2 * u16::MAX as usize, 2]).is_err());
    assert!(GlyphMapping::from_sizes(&other, [u32::MAX as usize, 2]).is_err());
    other.glyph_mapping_format = 2;
    assert!(GlyphMapping::from_sizes(&other, [2]).is_err());
}

#[test]
fn read() {
    let parameter1 = ok!(FontHeader::read(&mut setup!(OpenSans, "head")));
    let parameter2 = ok!(MaximumProfile::read(&mut setup!(OpenSans, "maxp")));
    match ok!(GlyphMapping::read(
        &mut setup!(OpenSans, "loca"),
        (&parameter1, &parameter2),
    )) {
        GlyphMapping::HalfOffsets(ref offsets) => {
            assert!(offsets[0..10] == [0, 27, 27, 27, 27, 73, 102, 189, 293, 403]);
        }
        _ => unreachable!(),
    }
}

#[test]
fn write() {
    let header = ok!(FontHeader::read(&mut setup!(OpenSans, "head")));
    let profile = ok!(MaximumProfile::read(&mut setup!(OpenSans, "maxp")));
    let mut file = setup!(OpenSans, "loca");
    let data = ok!(file.take_bytes(2 * (profile.glyph_count() + 1)));
    let mapping = ok!(GlyphMapping::read(
        &mut Cursor::new(&data),
        (&header, &profile),
    ));

    let mut cursor = Cursor::new(vec![]);
    ok!(mapping.write(&mut cursor));
    assert_eq!(cursor.into_inner(), data);

    let mut other = header;
    other.glyph_mapping_format = 1;
    let mapping = match mapping {
        GlyphMapping::HalfOffsets(offsets) => {
            GlyphMapping::Offsets(offsets.iter().map(|offset| 2 * *offset as u32).collect())
        }
        _ => unreachable!(),
    };
    let mut cursor = Cursor::new(vec![]);
    ok!(mapping.write(&mut cursor));
    ok!(cursor.jump(0));
    assert_eq!(
        ok!(GlyphMapping::read(&mut cursor, (&other, &profile))),
        mapping,
    );
}
