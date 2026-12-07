use truetype::value::Read;

#[test]
fn read() {
    use truetype::tables::HorizontalHeader;

    let table = ok!(HorizontalHeader::read(&mut setup!(SourceSerif, "hhea")));
    assert!(table.ascender == 918);
    assert!(table.descender == -335);
    assert!(table.horizontal_metric_count == 547);
}

#[test]
fn write() {
    use truetype::tables::HorizontalHeader;
    use truetype::value::Write;

    use crate::support::Fixture;

    for fixture in [Fixture::OpenSans, Fixture::SourceSerif] {
        let data = crate::support::read(fixture, "hhea");
        let table = ok!(HorizontalHeader::read(&mut std::io::Cursor::new(&data)));
        assert_eq!(ok!(table.to_bytes()), data);
    }
}
