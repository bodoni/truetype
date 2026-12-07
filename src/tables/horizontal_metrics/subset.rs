use crate::glyph::{Mapping, Remap};
use crate::tables::horizontal_metrics::{Record, Table};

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
