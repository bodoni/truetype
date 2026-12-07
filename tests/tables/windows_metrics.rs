mod bungee_color {
    use truetype::tables::WindowsMetrics;
    use truetype::value::Read;

    #[test]
    #[cfg_attr(not(feature = "ignore-invalid-embedding-flags"), should_panic)]
    fn read() {
        match ok!(WindowsMetrics::read(&mut setup!(BungeeColor, "OS/2"))) {
            WindowsMetrics::Version3(_) => {}
            _ => unreachable!(),
        }
    }
}

mod source_serif {
    use truetype::Tag;
    use truetype::tables::WindowsMetrics;
    use truetype::value::Read;

    #[test]
    fn read() {
        match ok!(WindowsMetrics::read(&mut setup!(SourceSerif, "OS/2"))) {
            WindowsMetrics::Version3(ref table) => {
                assert_eq!(table.panose, [2, 4, 6, 3, 5, 4, 5, 2, 2, 4]);
                assert_eq!(table.vendor_id, Tag(*b"ADBE"));
                assert_eq!(table.break_character, 32);
            }
            _ => unreachable!(),
        }
    }
}

#[test]
fn prune() {
    use std::io::Cursor;

    use truetype::tables::WindowsMetrics;
    use truetype::value::{Read, Write};

    use crate::support::Fixture;

    let ranges = |table: &WindowsMetrics| {
        macro_rules! ranges(
            ($table:ident) => (
                (
                    $table.first_character_index,
                    $table.last_character_index,
                    [
                        $table.unicode_range1,
                        $table.unicode_range2,
                        $table.unicode_range3,
                        $table.unicode_range4,
                    ],
                )
            );
        );
        match table {
            WindowsMetrics::Version0(table) => ranges!(table),
            WindowsMetrics::Version1(table) => ranges!(table),
            WindowsMetrics::Version2(table)
            | WindowsMetrics::Version3(table)
            | WindowsMetrics::Version4(table) => ranges!(table),
            WindowsMetrics::Version5(table) => ranges!(table),
        }
    };
    for fixture in [
        Fixture::MPlus2P,
        Fixture::OpenSans,
        Fixture::SourceSerif,
        Fixture::VeraMono,
    ] {
        let data = crate::support::read(fixture, "OS/2");
        let table = ok!(WindowsMetrics::read(&mut Cursor::new(&data)));
        assert_eq!(ok!(table.to_bytes()), data);
        let (_, _, original) = ranges(&table);

        // Printable ASCII keeps only Basic Latin, provided it was set.
        let mut other = table;
        other.prune(0x20..0x7f);
        let (first, last, value) = ranges(&other);
        assert_eq!((first, last), (0x20, 0x7e));
        assert_eq!(value[0], original[0] & 1);
        assert_eq!(value[1], 0);
        assert_eq!(value[2], 0);
        // The reserved bits are kept.
        assert_eq!(value[3], original[3] & !((1 << 27) - 1));

        // Characters beyond the Basic Multilingual Plane keep Non-Plane 0, provided it was set,
        // and are capped as the last character.
        let mut other = table;
        other.prune([0x41, 0x1f600]);
        let (first, last, value) = ranges(&other);
        assert_eq!((first, last), (0x41, 0xffff));
        assert_eq!(value[1], original[1] & (1 << (57 - 32)));

        let data = ok!(other.to_bytes());
        let another = ok!(WindowsMetrics::read(&mut Cursor::new(&data)));
        assert_eq!(ranges(&another), ranges(&other));
    }
}
