#[cfg(test)]
mod tests;

use crate::Result;

/// A four-byte tag.
#[derive(Clone, Copy, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct Tag(pub [u8; 4]);

impl Tag {
    /// Create an instance from a string if possible.
    #[allow(clippy::should_implement_trait)]
    pub fn from_str(value: &str) -> Option<Self> {
        if let Ok(value) = value.as_bytes().try_into() {
            Some(Self(value))
        } else {
            None
        }
    }

    /// Convert into a string if possible.
    pub fn as_str(&self) -> Option<&str> {
        if !self.0.iter().any(u8::is_ascii_control) {
            std::str::from_utf8(&self.0[..]).ok()
        } else {
            None
        }
    }
}

dereference! { Tag::0 => [u8; 4] }

impl std::fmt::Debug for Tag {
    fn fmt(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self.as_str() {
            Some(value) => write!(formatter, "Tag({value})"),
            _ => write!(formatter, "Tag(0x{:08X})", u32::from(*self)),
        }
    }
}

impl std::cmp::PartialEq<[u8; 4]> for Tag {
    #[inline]
    fn eq(&self, other: &[u8; 4]) -> bool {
        self.0.eq(other)
    }
}

impl std::cmp::PartialEq<&[u8; 4]> for Tag {
    #[inline]
    fn eq(&self, other: &&[u8; 4]) -> bool {
        self.0.eq(*other)
    }
}

impl From<u32> for Tag {
    #[inline]
    fn from(value: u32) -> Self {
        Tag(u32::from_be(value).to_ne_bytes())
    }
}

impl From<Tag> for u32 {
    #[inline]
    fn from(tag: Tag) -> Self {
        u32::from_be_bytes(tag.0)
    }
}

impl crate::value::Read for Tag {
    #[inline]
    fn read<T: crate::tape::Read>(tape: &mut T) -> Result<Self> {
        Ok(Tag(tape.take()?))
    }
}

impl crate::value::Write for Tag {
    #[inline]
    fn write<T: crate::tape::Write>(&self, tape: &mut T) -> Result<()> {
        tape.give(&self.0)
    }
}

graph! { Tag }
