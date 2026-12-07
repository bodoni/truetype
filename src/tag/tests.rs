use std::io::Cursor;

use super::Tag;
use crate::value::Read;

macro_rules! ok(($result:expr) => ($result.unwrap()));

#[test]
fn as_str() {
    assert_eq!(Tag(*b"CFF ").as_str(), Some("CFF "));
    assert_eq!(Tag(*b"OS/2").as_str(), Some("OS/2"));
    assert_eq!(Tag(*b"true").as_str(), Some("true"));
    assert_eq!(Tag([0, 1, 0, 0]).as_str(), None);
}

#[test]
fn debug() {
    assert_eq!(format!("{:?}", Tag(*b"true")), "Tag(true)");
    assert_eq!(format!("{:?}", Tag([0, 1, 0, 0])), "Tag(0x00010000)");
    assert_eq!(format!("{:?}", Tag([0, 0, 0xab, 0xcd])), "Tag(0x0000abcd)");
}

#[test]
fn equal() {
    let tag = Tag(*b"true");
    assert!(tag == b"true");
    assert_eq!(tag, b"true");

    let tag = &tag;
    assert!(tag == b"true");
    assert_eq!(tag, b"true");
}

#[test]
fn from() {
    assert_eq!(Tag(*b"true"), Tag::from(0x74727565));
}

#[test]
fn from_str() {
    assert_eq!(ok!(Tag::from_str("true")), Tag(*b"true"));
}

#[test]
fn into() {
    assert_eq!(u32::from(Tag(*b"true")), 0x74727565);
}

#[test]
fn read() {
    let mut tape = Cursor::new(b"true".to_vec());
    assert_eq!(ok!(Tag::read(&mut tape)), Tag(*b"true"));
}
