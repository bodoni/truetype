use crate::tables::windows_metrics::{Table, unicode};

impl Table {
    /// Prune the ranges of characters to the given characters.
    ///
    /// The first and the last character indices are set to the smallest and the largest of the
    /// characters, capped at the end of the Basic Multilingual Plane, and the bits of the Unicode
    /// ranges none of the characters belongs to are cleared, without setting others.
    pub fn prune<T: IntoIterator<Item = u32>>(&mut self, characters: T) {
        let mut first = u32::MAX;
        let mut last = 0;
        let mut bits = 0u128;
        for character in characters {
            first = first.min(character);
            last = last.max(character);
            let index = unicode::RANGES.partition_point(|(start, _, _)| *start <= character);
            if let Some((_, end, bit)) = index.checked_sub(1).map(|index| unicode::RANGES[index])
                && character <= end
            {
                bits |= 1 << bit;
            }
            if (0x10000..0x110000).contains(&character) {
                bits |= 1 << unicode::NON_PLANE_0;
            }
        }
        // The bits beyond those of the ranges are reserved and kept.
        let mask = bits | !((1u128 << unicode::RESERVED) - 1);
        macro_rules! prune(
            ($table:ident) => ({
                if first <= last {
                    $table.first_character_index = first.min(0xffff) as u16;
                    $table.last_character_index = last.min(0xffff) as u16;
                }
                let value = (($table.unicode_range4 as u128) << 96)
                    | (($table.unicode_range3 as u128) << 64)
                    | (($table.unicode_range2 as u128) << 32)
                    | ($table.unicode_range1 as u128);
                let value = value & mask;
                $table.unicode_range1 = value as u32;
                $table.unicode_range2 = (value >> 32) as u32;
                $table.unicode_range3 = (value >> 64) as u32;
                $table.unicode_range4 = (value >> 96) as u32;
            });
        );
        match self {
            Table::Version0(table) => prune!(table),
            Table::Version1(table) => prune!(table),
            Table::Version2(table) | Table::Version3(table) | Table::Version4(table) => {
                prune!(table)
            }
            Table::Version5(table) => prune!(table),
        }
    }
}
