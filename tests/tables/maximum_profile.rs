use truetype::value::Read;

#[test]
fn read() {
    use truetype::tables::MaximumProfile;

    match ok!(MaximumProfile::read(&mut setup!(SourceSerif, "maxp"))) {
        MaximumProfile::Version0(ref table) => {
            assert!(table.glyph_count == 547);
        }
        _ => unreachable!(),
    }
}

#[test]
fn remap() {
    use truetype::glyph::{Mapping, Remap};
    use truetype::tables::MaximumProfile;
    use truetype::value::Write;

    use crate::support::Fixture;

    for fixture in [Fixture::OpenSans, Fixture::SourceSerif] {
        let data = crate::support::read(fixture, "maxp");
        let table = ok!(MaximumProfile::read(&mut std::io::Cursor::new(&data)));
        assert_eq!(ok!(table.to_bytes()), data);
        let mut other = table;
        assert!(other.remap(&Mapping::identity([0, 3, 40])));
        assert_eq!(other.glyph_count(), 41);
        assert!(other.remap(&Mapping::consecutive([0, 3, 40])));
        assert_eq!(other.glyph_count(), 3);
        let other = ok!(MaximumProfile::read(&mut std::io::Cursor::new(ok!(
            other.to_bytes()
        ))));
        assert_eq!(other.glyph_count(), 3);
        assert_eq!(ok!(other.to_bytes()).len(), data.len());
    }
}
