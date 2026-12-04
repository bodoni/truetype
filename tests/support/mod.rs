use std::collections::HashMap;
use std::fs::{self, File};
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};

macro_rules! ok(($result:expr) => ($result.unwrap()));

macro_rules! setup(
    ($fixture:ident) => (
        crate::support::setup(crate::support::Fixture::$fixture, None)
    );
    ($fixture:ident, $table:expr) => (
        crate::support::setup(crate::support::Fixture::$fixture, Some($table))
    );
);

#[allow(dead_code)]
#[derive(Clone, Copy, Debug)]
pub enum Fixture {
    AoboshiOne,
    BungeeColor,
    CSSTest,
    Englebert,
    MPlus2P,
    OpenSans,
    SourceSerif,
    UbuntuCondensed,
    VeraMono,
    ZenLoop,
}

#[allow(dead_code)]
impl Fixture {
    pub fn file_name(&self) -> &'static str {
        match *self {
            Fixture::AoboshiOne => "AoboshiOne-Regular.ttf",
            Fixture::BungeeColor => "BungeeColor-Regular.ttf",
            Fixture::CSSTest => "csstest-basic-regular.ttf",
            Fixture::Englebert => "Englebert-Regular.ttf",
            Fixture::MPlus2P => "MPlus2P-Regular.ttf",
            Fixture::OpenSans => "OpenSans-Italic.ttf",
            Fixture::SourceSerif => "SourceSerifPro-Regular.otf",
            Fixture::UbuntuCondensed => "UbuntuCondensed-Regular.ttf",
            Fixture::VeraMono => "VeraMono-Roman.ttf",
            Fixture::ZenLoop => "ZenLoop-Regular.ttf",
        }
    }

    pub fn path(&self) -> PathBuf {
        PathBuf::from("tests")
            .join("fixtures")
            .join(self.file_name())
    }

    pub fn offset(&self, table: &str) -> u64 {
        match *self {
            Fixture::AoboshiOne => match table {
                "name" => 105912,
                _ => unreachable!(),
            },
            Fixture::BungeeColor => match table {
                "OS/2" => 376,
                "glyf" => 6976,
                "head" => 252,
                "loca" => 5236,
                "maxp" => 344,
                _ => unreachable!(),
            },
            Fixture::CSSTest => match table {
                "name" => 101988,
                _ => unreachable!(),
            },
            Fixture::Englebert => match table {
                "head" => 268,
                _ => unreachable!(),
            },
            Fixture::MPlus2P => match table {
                "cmap" => 36100,
                _ => unreachable!(),
            },
            Fixture::OpenSans => match table {
                "cmap" => 4276,
                "glyf" => 9608,
                "head" => 316,
                "kern" => 82856,
                "loca" => 7728,
                "maxp" => 408,
                "name" => 195040,
                "post" => 196560,
                _ => unreachable!(),
            },
            Fixture::SourceSerif => match table {
                "OS/2" => 304,
                "cmap" => 15620,
                "head" => 204,
                "hhea" => 260,
                "hmtx" => 55460,
                "maxp" => 296,
                "name" => 400,
                "post" => 17700,
                _ => unreachable!(),
            },
            Fixture::UbuntuCondensed => match table {
                "glyf" => 42520,
                "head" => 348,
                "kern" => 172840,
                "loca" => 39992,
                "maxp" => 440,
                _ => unreachable!(),
            },
            Fixture::VeraMono => match table {
                "cmap" => 40360,
                _ => unreachable!(),
            },
            Fixture::ZenLoop => match table {
                "glyf" => 6404,
                "head" => 300,
                "loca" => 5900,
                "maxp" => 392,
                _ => unreachable!(),
            },
        }
    }

    pub fn mappings(&self) -> Vec<HashMap<u32, u16>> {
        let path = PathBuf::from("tests")
            .join("fixtures")
            .join("char_mappings")
            .join(self.file_name());
        let mut file_names = ok!(fs::read_dir(&path))
            .map(|entry| ok!(ok!(entry).file_name().into_string()))
            .collect::<Vec<_>>();
        file_names.sort();
        file_names
            .iter()
            .map(|file_name| read_mapping(&path.join(file_name)))
            .collect::<Vec<_>>()
    }
}

#[allow(dead_code)]
pub fn read(fixture: Fixture, table: &str) -> Vec<u8> {
    use truetype::Tag;
    use truetype::tables::Offsets;
    use truetype::tape::Read;

    let mut file = setup(fixture, None);
    let offsets: Offsets = ok!(file.take());
    let tag = ok!(Tag::from_str(table));
    let record = ok!(offsets.records.iter().find(|record| record.tag == tag));
    ok!(file.jump(record.offset as u64));
    ok!(file.take_bytes(record.size as usize))
}

pub fn setup(fixture: Fixture, table: Option<&str>) -> File {
    use std::io::{Seek, SeekFrom};

    let mut file = ok!(File::open(fixture.path()));
    ok!(file.seek(SeekFrom::Start(
        table.map(|table| fixture.offset(table)).unwrap_or(0),
    )));
    file
}

fn read_mapping(path: &Path) -> HashMap<u32, u16> {
    let reader = BufReader::new(ok!(File::open(path)));
    let mut mapping = HashMap::new();
    for line in reader.lines().map(|line| ok!(line)) {
        let parts = line.split(" => ").collect::<Vec<_>>();
        mapping.insert(ok!(parts[0].parse()), ok!(parts[1].parse()));
    }
    mapping
}
