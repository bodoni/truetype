use truetype::value::Read as ValueRead;
use truetype::walue::Read as WalueRead;

use crate::support::Fixture;

#[test]
fn read() {
    use truetype::tables::{HorizontalHeader, HorizontalMetrics, MaximumProfile};

    let parameter1 = ok!(HorizontalHeader::read(&mut setup!(SourceSerif, "hhea")));
    let parameter2 = ok!(MaximumProfile::read(&mut setup!(SourceSerif, "maxp")));
    let table = ok!(HorizontalMetrics::read(
        &mut setup!(SourceSerif, "hmtx"),
        (&parameter1, &parameter2),
    ));
    assert!(table.records.len() == 547);
    assert!(table.left_side_bearings.len() == 547 - 547);
    assert!(table.get(42) == (549, 45));
}

#[test]
fn remap() {
    use std::io::Cursor;

    use truetype::glyph::{Mapping, Remap};
    use truetype::tables::maximum_profile::Version0;
    use truetype::tables::{HorizontalHeader, HorizontalMetrics, MaximumProfile};
    use truetype::value::Write;

    for fixture in [Fixture::OpenSans, Fixture::SourceSerif] {
        let tape = |tag| Cursor::new(crate::support::read(fixture, tag));
        let header = ok!(HorizontalHeader::read(&mut tape("hhea")));
        let profile = ok!(MaximumProfile::read(&mut tape("maxp")));
        let table = ok!(HorizontalMetrics::read(
            &mut tape("hmtx"),
            (&header, &profile)
        ));
        let glyph_ids = (0..profile.glyph_count() as u16).step_by(5);
        for mapping in [
            Mapping::identity(glyph_ids.clone()),
            Mapping::consecutive(glyph_ids.clone()),
        ] {
            let mut other = table.clone();
            assert!(other.remap(&mapping));
            // The metrics of the glyphs kept stay, and the others are zero.
            let count = other.records.len() + other.left_side_bearings.len();
            for glyph_id in 0..count as u16 {
                let expected = mapping
                    .iter()
                    .find(|(_, other_glyph_id)| *other_glyph_id == glyph_id)
                    .map(|(glyph_id, _)| table.get(glyph_id))
                    .unwrap_or((0, 0));
                assert_eq!(other.get(glyph_id), expected);
            }
            // The number of records is the smallest possible.
            let records = &other.records;
            assert!(
                records.len() == 1
                    || records[records.len() - 2].advance_width
                        != records[records.len() - 1].advance_width,
            );
            // The table is read back the same given the number of records and glyphs.
            let mut header = header;
            header.horizontal_metric_count = records.len() as u16;
            let data = ok!(header.to_bytes());
            let header = ok!(HorizontalHeader::read(&mut Cursor::new(data)));
            let profile = MaximumProfile::Version0(Version0 {
                glyph_count: count as u16,
                ..Default::default()
            });
            let data = ok!(other.to_bytes());
            assert_eq!(
                data.len(),
                4 * records.len() + 2 * other.left_side_bearings.len(),
            );
            let another = ok!(HorizontalMetrics::read(
                &mut Cursor::new(data),
                (&header, &profile)
            ));
            assert_eq!(format!("{another:?}"), format!("{other:?}"));
        }
    }
}
