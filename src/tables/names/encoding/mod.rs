pub mod macintosh;
pub mod unicode;
pub mod windows;

use crate::Result;
use crate::tables::names::{language, platform};

/// An encoding identifier.
pub type ID = u16;

pub fn decode(
    platform_id: platform::ID,
    encoding_id: ID,
    language_id: language::ID,
    data: &[u8],
) -> Option<String> {
    match platform_id {
        platform::ID::Unicode => unicode::decode(data, encoding_id),
        platform::ID::Macintosh => macintosh::decode(data, encoding_id, language_id),
        platform::ID::Windows => windows::decode(data, encoding_id),
    }
}

pub fn encode(
    platform_id: platform::ID,
    encoding_id: ID,
    language_id: language::ID,
    value: &str,
    data: &mut Vec<u8>,
    context: &mut macintosh::Context,
) -> Result<()> {
    match platform_id {
        platform::ID::Unicode => unicode::encode(value, encoding_id, data),
        platform::ID::Macintosh => {
            macintosh::encode(value, encoding_id, language_id, data, context)
        }
        platform::ID::Windows => windows::encode(value, encoding_id, data),
    }
}
