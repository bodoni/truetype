mod bungee_color {
    use std::collections::BTreeSet;

    use truetype::value::Read as ValueRead;
    use truetype::walue::Read as WalueRead;

    #[test]
    fn closure() {
        use truetype::tables::{FontHeader, GlyphData, GlyphMapping, MaximumProfile};

        let parameter1 = ok!(FontHeader::read(&mut setup!(BungeeColor, "head")));
        let parameter2 = ok!(MaximumProfile::read(&mut setup!(BungeeColor, "maxp")));
        let parameter = ok!(GlyphMapping::read(
            &mut setup!(BungeeColor, "loca"),
            (&parameter1, &parameter2),
        ));
        let table = ok!(GlyphData::read(
            &mut setup!(BungeeColor, "glyf"),
            &parameter
        ));

        let glyph_ids = (0..868).collect::<BTreeSet<_>>();
        assert_eq!(table.closure(&glyph_ids), glyph_ids);

        let glyph_ids = (0..100).collect::<BTreeSet<_>>();
        let other = table.closure(&glyph_ids);
        assert_eq!(other.len(), 103);
        assert!(other.is_superset(&glyph_ids));

        let glyph_ids = (0..868).step_by(7).collect::<BTreeSet<_>>();
        let other = table.closure(&glyph_ids);
        assert_eq!(other.len(), 217);
        assert!(other.is_superset(&glyph_ids));
        assert_eq!(table.closure(&other), other);
    }
}

mod open_sans {
    use truetype::value::Read as ValueRead;
    use truetype::walue::Read as WalueRead;

    #[test]
    fn join() {
        use truetype::tables::GlyphMapping;
        use truetype::tables::glyph_data::{join, split};

        let (header, mapping, data) = raw();
        let glyphs = ok!(split(&data, &mapping));

        let (other_data, other_mapping) = ok!(join(&header, &glyphs));
        assert_eq!(other_data, data);
        assert_eq!(other_mapping, mapping);

        let glyphs = glyphs
            .iter()
            .enumerate()
            .map(|(i, glyph)| if i % 2 == 0 { glyph } else { &[][..] })
            .collect::<Vec<_>>();
        let (other_data, other_mapping) = ok!(join(&header, &glyphs));
        assert!(other_data.len() < data.len());
        assert_eq!(ok!(split(&other_data, &other_mapping)), glyphs);

        let mut other = header;
        other.glyph_mapping_format = 1;
        let (other_data, other_mapping) = ok!(join(&other, [&[1, 2, 3][..], &[], &[4]]));
        assert_eq!(other_data, [1, 2, 3, 4]);
        assert_eq!(other_mapping, GlyphMapping::Offsets(vec![0, 3, 3, 4]));
        let (other_data, other_mapping) = ok!(join(&header, [&[1, 2, 3][..], &[], &[4]]));
        assert_eq!(other_data, [1, 2, 3, 0, 4, 0]);
        assert_eq!(other_mapping, GlyphMapping::HalfOffsets(vec![0, 2, 2, 3]));
    }

    #[test]
    fn read() {
        use truetype::tables::glyph_data::description;
        use truetype::tables::{FontHeader, GlyphData, GlyphMapping, MaximumProfile};

        let parameter1 = ok!(FontHeader::read(&mut setup!(OpenSans, "head")));
        let parameter2 = ok!(MaximumProfile::read(&mut setup!(OpenSans, "maxp")));
        let parameter = ok!(GlyphMapping::read(
            &mut setup!(OpenSans, "loca"),
            (&parameter1, &parameter2),
        ));
        let table = ok!(GlyphData::read(&mut setup!(OpenSans, "glyf"), &parameter));
        let glyph = ok!(table[0].as_ref());
        assert_eq!((glyph.min_x, glyph.max_x), (193, 1034));
        assert_eq!((glyph.min_y, glyph.max_y), (0, 1462));
        match glyph.description {
            description::Record::Simple(ref description) => {
                assert_eq!(&description.x, &[193, 841, 0, -841, 104, 633, 0, -633]);
                assert_eq!(&description.y, &[1462, 0, -1462, 0, 104, 0, 1254, 0])
            }
            _ => unreachable!(),
        }
    }

    #[test]
    fn split() {
        use truetype::tables::GlyphMapping;
        use truetype::tables::glyph_data::split;

        let (_, mapping, data) = raw();
        let glyphs = ok!(split(&data, &mapping));
        assert_eq!(glyphs.len(), 938);
        assert_eq!(
            glyphs
                .iter()
                .take(6)
                .map(|glyph| glyph.len())
                .collect::<Vec<_>>(),
            [54, 0, 0, 0, 92, 58],
        );
        assert_eq!(
            glyphs.iter().map(|glyph| glyph.len()).sum::<usize>(),
            data.len(),
        );

        assert!(split(&data[..100], &mapping).is_err());
        assert!(split(&data, &GlyphMapping::HalfOffsets(vec![])).is_err());
        assert!(split(&data, &GlyphMapping::HalfOffsets(vec![2, 1])).is_err());
    }

    fn raw() -> (
        truetype::tables::FontHeader,
        truetype::tables::GlyphMapping,
        Vec<u8>,
    ) {
        use truetype::tables::{FontHeader, GlyphMapping, MaximumProfile};

        use crate::support::{Fixture, read};

        let header = ok!(FontHeader::read(&mut setup!(OpenSans, "head")));
        let profile = ok!(MaximumProfile::read(&mut setup!(OpenSans, "maxp")));
        let mapping = ok!(GlyphMapping::read(
            &mut setup!(OpenSans, "loca"),
            (&header, &profile),
        ));
        (header, mapping, read(Fixture::OpenSans, "glyf"))
    }
}

mod ubuntu_condensed {
    use truetype::value::Read as ValueRead;
    use truetype::walue::Read as WalueRead;

    #[test]
    #[cfg_attr(not(feature = "ignore-invalid-component-flags"), should_panic)]
    fn read() {
        use truetype::tables::glyph_data::description;
        use truetype::tables::{FontHeader, GlyphData, GlyphMapping, MaximumProfile};

        let parameter1 = ok!(FontHeader::read(&mut setup!(UbuntuCondensed, "head")));
        let parameter2 = ok!(MaximumProfile::read(&mut setup!(UbuntuCondensed, "maxp")));
        let parameter = ok!(GlyphMapping::read(
            &mut setup!(UbuntuCondensed, "loca"),
            (&parameter1, &parameter2),
        ));
        let table = ok!(GlyphData::read(
            &mut setup!(UbuntuCondensed, "glyf"),
            &parameter,
        ));
        let glyph = ok!(table[0].as_ref());
        assert_eq!((glyph.min_x, glyph.max_x), (50, 450));
        assert_eq!((glyph.min_y, glyph.max_y), (0, 750));
        match glyph.description {
            description::Record::Simple(ref description) => {
                assert_eq!(&description.x, &[50, 0, 400, 0, -50, 0, -300, 0]);
                assert_eq!(&description.y, &[0, 750, 0, -750, 50, 650, 0, -650])
            }
            _ => unreachable!(),
        }
    }
}

mod zen_loop {
    use truetype::value::Read as ValueRead;
    use truetype::walue::Read as WalueRead;

    #[test]
    fn read() {
        use truetype::tables::glyph_data::component::{Arguments, Options};
        use truetype::tables::glyph_data::description;
        use truetype::tables::{FontHeader, GlyphData, GlyphMapping, MaximumProfile};

        let parameter1 = ok!(FontHeader::read(&mut setup!(ZenLoop, "head")));
        let parameter2 = ok!(MaximumProfile::read(&mut setup!(ZenLoop, "maxp")));
        let parameter = ok!(GlyphMapping::read(
            &mut setup!(ZenLoop, "loca"),
            (&parameter1, &parameter2),
        ));
        let table = ok!(GlyphData::read(&mut setup!(ZenLoop, "glyf"), &parameter,));
        let glyph = ok!(table[72].as_ref());
        match glyph.description {
            description::Record::Composite(ref description) => {
                assert_eq!(description.components.len(), 1);
                assert_eq!(description.components[0].glyph_id, 70);
                match description.components[0].arguments {
                    Arguments::Offsets(x, y) => {
                        assert_eq!(x, 298);
                        assert_eq!(y, 0);
                    }
                    _ => unreachable!(),
                }
                match description.components[0].options {
                    Options::Vector(x, y) => {
                        assert_eq!(-1.0f32, x.into());
                        assert_eq!(1.0f32, y.into());
                    }
                    _ => unreachable!(),
                }
            }
            _ => unreachable!(),
        }
    }
}
