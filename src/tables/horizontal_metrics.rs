//! The [horizontal metrics][1].
//!
//! [1]: https://learn.microsoft.com/en-us/typography/opentype/spec/hmtx

use crate::glyph::{Mapping, Remap};
use crate::tables::HorizontalHeader;
use crate::tables::MaximumProfile;
use crate::{GlyphID, Result};

table! {
    @define
    /// Horizontal metrics.
    pub struct Table {
        records: Vec<Record>,         // hMetrics
        left_side_bearings: Vec<i16>, // leftSideBearing
    }
}

table! {
    /// A record of horizontal metrics.
    #[derive(Copy)]
    pub struct Record { // longHorMetric
        advance_width: u16,     // advanceWidth
        left_side_bearing: i16, // lsb
    }
}

impl Table {
    /// Return the advance width and left side bearing.
    pub fn get(&self, glyph_id: GlyphID) -> (u16, i16) {
        let mut index = glyph_id as usize;
        let longs = self.records.len();
        if index < longs {
            (
                self.records[index].advance_width,
                self.records[index].left_side_bearing,
            )
        } else {
            let shorts = self.left_side_bearings.len();
            index -= longs;
            if index < shorts {
                (
                    self.records[longs - 1].advance_width,
                    self.left_side_bearings[index],
                )
            } else {
                (
                    self.records[longs - 1].advance_width,
                    self.left_side_bearings[shorts - 1],
                )
            }
        }
    }
}

impl crate::walue::Read<(&HorizontalHeader, &MaximumProfile)> for Table {
    fn read<T: crate::tape::Read>(
        tape: &mut T,
        (header, profile): (&HorizontalHeader, &MaximumProfile),
    ) -> Result<Self> {
        let metric_count = header.horizontal_metric_count as usize;
        let glyph_count = profile.glyph_count();
        if metric_count == 0 || metric_count > glyph_count {
            raise!("found a malformed horizontal header");
        }
        let bearing_count = glyph_count - metric_count;
        let mut table = Table {
            records: Vec::with_capacity(metric_count),
            left_side_bearings: Vec::with_capacity(bearing_count),
        };
        for _ in 0..metric_count {
            table.records.push(tape.take()?);
        }
        for _ in 0..bearing_count {
            table.left_side_bearings.push(tape.take()?);
        }
        Ok(table)
    }
}

impl Remap for Table {
    fn remap(&mut self, mapping: &Mapping) -> bool {
        // Each glyph kept takes its metrics to its new identifier, and the identifiers that no
        // glyph is mapped to get zero metrics. The trailing run of equal advance widths is then
        // folded into the last record, so the number of records, which the horizontal header is
        // to be given, is the smallest possible.
        let count = mapping
            .iter()
            .map(|(_, glyph_id)| glyph_id as usize + 1)
            .max()
            .unwrap_or(0);
        let mut metrics = vec![(0, 0); count];
        for (glyph_id, other_glyph_id) in mapping.iter() {
            metrics[other_glyph_id as usize] = self.get(glyph_id);
        }
        let record_count = metrics
            .iter()
            .rposition(|(advance_width, _)| {
                Some(*advance_width) != metrics.last().map(|value| value.0)
            })
            .map(|index| index + 2)
            .unwrap_or(1)
            .min(metrics.len());
        self.left_side_bearings = metrics[record_count..]
            .iter()
            .map(|(_, left_side_bearing)| *left_side_bearing)
            .collect();
        self.records = metrics[..record_count]
            .iter()
            .map(|(advance_width, left_side_bearing)| Record {
                advance_width: *advance_width,
                left_side_bearing: *left_side_bearing,
            })
            .collect();
        !self.records.is_empty()
    }
}

impl crate::value::Write for Table {
    fn write<T: crate::tape::Write>(&self, tape: &mut T) -> Result<()> {
        for record in self.records.iter() {
            tape.give(record)?;
        }
        for value in self.left_side_bearings.iter() {
            tape.give(value)?;
        }
        Ok(())
    }
}
