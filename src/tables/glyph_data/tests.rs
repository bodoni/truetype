use super::{Table, component, description, glyph};

#[test]
fn closure() {
    // The glyphs at 1 and 4 are composed of each other, and the one at 6 lies outside.
    let table = Table(vec![
        Some(simple()),
        Some(composite(&[0, 4])),
        None,
        Some(simple()),
        Some(composite(&[1, 3])),
        Some(composite(&[2, 6])),
    ]);
    assert!(table.closure(&[].into()).is_empty());
    assert_eq!(table.closure(&[0, 2].into()), [0, 2].into());
    assert_eq!(table.closure(&[1].into()), [0, 1, 3, 4].into());
    assert_eq!(table.closure(&[4].into()), [0, 1, 3, 4].into());
    assert_eq!(table.closure(&[5, 7].into()), [2, 5, 6, 7].into());

    fn simple() -> glyph::Record {
        glyph::Record {
            contour_count: 1,
            ..Default::default()
        }
    }

    fn composite(glyph_ids: &[u16]) -> glyph::Record {
        glyph::Record {
            contour_count: -1,
            description: description::Record::Composite(description::Composite {
                components: glyph_ids
                    .iter()
                    .map(|glyph_id| component::Record {
                        glyph_id: *glyph_id,
                        ..Default::default()
                    })
                    .collect(),
                instruction_size: 0,
                instructions: vec![],
            }),
            ..Default::default()
        }
    }
}
