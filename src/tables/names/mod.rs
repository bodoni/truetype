//! The [naming table][1].
//!
//! [1]: https://learn.microsoft.com/en-us/typography/opentype/spec/name

pub mod language;

mod encoding;
mod name;
mod platform;

pub use encoding::ID as EncodingID;
pub use language::{ID as LanguageID, Tag as LanguageTag};
pub use name::ID as NameID;
pub use platform::ID as PlatformID;

use std::collections::HashMap;

use crate::Result;

/// A naming table.
#[derive(Clone, Debug)]
pub enum Table {
    /// Version 0.
    Version0(Version0),
    /// Version 1.
    Version1(Version1),
}

table! {
    @read
    /// A naming table of version 0.
    pub struct Version0 { // Naming table version 0
        version: u16,         // version
        record_count: u16,    // count
        storage_offset: u16,  // storageOffset
        #[count(record_count)]
        records: Vec<Record>, // nameRecord

        data: Vec<u8> |this, tape, position| {
            tape.jump(position + this.storage_offset as u64)?;
            tape.take_bytes(measure(&this.records))
        },
    }
}

table! {
    @read
    /// A naming table of version 1.
    pub struct Version1 { // Naming table version 1
        version: u16,                      // version
        record_count: u16,                 // count
        storage_offset: u16,               // storageOffset
        #[count(record_count)]
        records: Vec<Record>,              // nameRecord
        language_tag_count: u16,           // langTagCount
        #[count(language_tag_count)]
        language_tags: Vec<language::Tag>, // langTagRecord

        data: Vec<u8> |this, tape, position| {
            tape.jump(position + this.storage_offset as u64)?;
            tape.take_bytes(measure(&this.records))
        },
    }
}

table! {
    /// A record of a naming table.
    #[derive(Copy)]
    pub struct Record { // NameRecord
        platform_id: PlatformID, // platformID
        encoding_id: EncodingID, // encodingID

        language_id: LanguageID |this, tape| { // languageID
            tape.take_given(this.platform_id)
        },

        name_id: NameID, // nameID
        size: u16,       // length
        offset: u16,     // stringOffset
    }
}

/// An encoding context.
pub type Context = encoding::macintosh::Context;

impl Table {
    /// Iterate over name records.
    pub fn iter(
        &self,
    ) -> impl DoubleEndedIterator<
        Item = ((PlatformID, EncodingID, LanguageID, NameID), Option<String>),
    > + '_ {
        let (records, data) = match self {
            Self::Version0(table) => (&table.records, &table.data),
            Self::Version1(table) => (&table.records, &table.data),
        };
        records.iter().map(move |record| {
            let offset = record.offset as usize;
            let size = record.size as usize;
            (
                (
                    record.platform_id,
                    record.encoding_id,
                    record.language_id,
                    record.name_id,
                ),
                if cfg!(feature = "ignore-invalid-name-records") {
                    if offset + size <= data.len() {
                        encoding::decode(
                            record.platform_id,
                            record.encoding_id,
                            record.language_id,
                            &data[offset..(offset + size)],
                        )
                    } else {
                        None
                    }
                } else {
                    encoding::decode(
                        record.platform_id,
                        record.encoding_id,
                        record.language_id,
                        &data[offset..(offset + size)],
                    )
                },
            )
        })
    }

    /// Create an instance given name records and language tags.
    pub fn from_records<T, U, V, W>(
        records: T,
        language_tags: U,
        context: &mut Context,
    ) -> Result<Self>
    where
        T: IntoIterator<Item = ((PlatformID, EncodingID, LanguageID, NameID), V)>,
        U: IntoIterator<Item = W>,
        V: AsRef<str>,
        W: AsRef<str>,
    {
        let mut data = vec![];
        let records = records
            .into_iter()
            .filter_map(
                |((platform_id, encoding_id, language_id, name_id), value)| {
                    let offset = data.len();
                    let result = encoding::encode(
                        platform_id,
                        encoding_id,
                        language_id,
                        value.as_ref(),
                        &mut data,
                        context,
                    );
                    if cfg!(feature = "ignore-invalid-name-records") {
                        if result.is_err() {
                            return None;
                        }
                    } else if let Err(error) = result {
                        return Some(Err(error));
                    }
                    Some(Ok(Record {
                        platform_id,
                        encoding_id,
                        language_id,
                        name_id,
                        size: (data.len() - offset) as _,
                        offset: offset as _,
                    }))
                },
            )
            .collect::<Result<Vec<_>>>()?;
        let language_tags = language_tags
            .into_iter()
            .map(|value| {
                let offset = data.len();
                encoding::unicode::encode_utf16(value.as_ref(), &mut data);
                language::Tag {
                    size: (data.len() - offset) as _,
                    offset: offset as _,
                }
            })
            .collect::<Vec<_>>();
        let (records, language_tags, data) = pack(&records, &language_tags, &data)?;
        let table = if language_tags.is_empty() {
            Self::Version0(Version0 {
                version: 0,
                record_count: records.len() as _,
                storage_offset: (2 * (3 + records.len() * 6)) as _,
                records,
                data,
            })
        } else {
            Self::Version1(Version1 {
                version: 1,
                record_count: records.len() as _,
                storage_offset: (2 * (3 + records.len() * 6 + 1 + language_tags.len() * 2)) as _,
                records,
                language_tag_count: language_tags.len() as _,
                language_tags,
                data,
            })
        };
        Ok(table)
    }

    /// Iterate over the language tags.
    pub fn language_tags(&self) -> impl DoubleEndedIterator<Item = Option<String>> + '_ {
        let (records, data) = match self {
            Self::Version0(table) => (&[][..], &table.data),
            Self::Version1(table) => (&table.language_tags[..], &table.data),
        };
        records.iter().map(|record| {
            let offset = record.offset as usize;
            let size = record.size as usize;
            encoding::unicode::decode_utf16(&data[offset..(offset + size)])
        })
    }
}

impl crate::value::Read for Table {
    fn read<T: crate::tape::Read>(tape: &mut T) -> Result<Self> {
        Ok(match tape.peek::<u16>()? {
            0 => Self::Version0(tape.take()?),
            1 => Self::Version1(tape.take()?),
            _ => raise!("found an unknown version of the naming table"),
        })
    }
}

impl crate::value::Write for Table {
    fn write<T: crate::tape::Write>(&self, tape: &mut T) -> Result<()> {
        match self {
            Self::Version0(value) => tape.give(value),
            Self::Version1(value) => tape.give(value),
        }
    }
}

impl crate::value::Write for Version0 {
    fn write<T: crate::tape::Write>(&self, tape: &mut T) -> Result<()> {
        // The count and the offsets are computed, and each string is stored once.
        let (records, _, data) = pack(&self.records, &[], &self.data)?;
        tape.give(&self.version)?;
        tape.give(&narrow(records.len())?)?;
        tape.give(&narrow(6 + 12 * records.len())?)?;
        for record in records.iter() {
            tape.give(record)?;
        }
        tape.give_bytes(&data)
    }
}

impl crate::value::Write for Version1 {
    fn write<T: crate::tape::Write>(&self, tape: &mut T) -> Result<()> {
        // The counts and the offsets are computed, and each string is stored once.
        let (records, language_tags, data) = pack(&self.records, &self.language_tags, &self.data)?;
        tape.give(&self.version)?;
        tape.give(&narrow(records.len())?)?;
        tape.give(&narrow(
            6 + 12 * records.len() + 2 + 4 * language_tags.len(),
        )?)?;
        for record in records.iter() {
            tape.give(record)?;
        }
        tape.give(&narrow(language_tags.len())?)?;
        for language_tag in language_tags.iter() {
            tape.give(language_tag)?;
        }
        tape.give_bytes(&data)
    }
}

fn measure(records: &[Record]) -> usize {
    let mut size = 0;
    for record in records {
        let end = record.offset + record.size;
        if end > size {
            size = end;
        }
    }
    size as usize
}

fn narrow(value: usize) -> Result<u16> {
    match u16::try_from(value) {
        Ok(value) => Ok(value),
        _ => raise!("found too large a naming table"),
    }
}

// Store each string once, possibly within a longer one, and return the updated records, language
// tags, and storage. Strings outside the storage are an error unless invalid records are ignored,
// in which case they become empty.
fn pack(
    records: &[Record],
    language_tags: &[language::Tag],
    data: &[u8],
) -> Result<(Vec<Record>, Vec<language::Tag>, Vec<u8>)> {
    let take = |offset: u16, size: u16| -> Result<Option<&[u8]>> {
        let start = offset as usize;
        match data.get(start..(start + size as usize)) {
            Some(value) => Ok(Some(value)),
            _ if cfg!(feature = "ignore-invalid-name-records") => Ok(None),
            _ => raise!("found a malformed name record"),
        }
    };
    let values = records
        .iter()
        .map(|record| take(record.offset, record.size))
        .chain(
            language_tags
                .iter()
                .map(|language_tag| take(language_tag.offset, language_tag.size)),
        )
        .collect::<Result<Vec<_>>>()?;
    let mut order = values.iter().flatten().collect::<Vec<_>>();
    order.sort_by_key(|value| std::cmp::Reverse(value.len()));
    let mut storage: Vec<u8> = vec![];
    let mut offsets: HashMap<&[u8], u16> = HashMap::new();
    for value in order {
        if offsets.contains_key(value) {
            continue;
        }
        // An empty string is within any other and hence needs no storage. Searching for it is
        // not possible, since a window cannot be empty.
        let offset = if value.is_empty() {
            0
        } else {
            match storage
                .windows(value.len())
                .position(|window| window == *value)
            {
                Some(offset) => offset,
                _ => {
                    storage.extend_from_slice(value);
                    storage.len() - value.len()
                }
            }
        };
        offsets.insert(value, narrow(offset)?);
    }
    let mut values = values.into_iter().map(|value| match value {
        Some(value) => (offsets[value], value.len() as u16),
        _ => (0, 0),
    });
    let records = records
        .iter()
        .zip(values.by_ref())
        .map(|(record, (offset, size))| Record {
            offset,
            size,
            ..*record
        })
        .collect();
    let language_tags = values
        .map(|(offset, size)| language::Tag { offset, size })
        .collect();
    Ok((records, language_tags, storage))
}
