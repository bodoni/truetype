//! Variation sequences.

pub mod mapping;
pub mod range;

table! {
    /// A default variation-sequence table.
    pub struct Default { // DefaultUVS
        range_count: u32, // numUnicodeValueRanges

        ranges: Vec<range::Record> |this, tape| { // ranges
            (0..this.range_count).map(|_| tape.take()).collect()
        },
    }
}

table! {
    /// A non-default variation-sequence table.
    pub struct NonDefault { // NonDefaultUVS
        mapping_count: u32, // numUVSMappings

        mappings: Vec<mapping::Record> |this, tape| { // uvsMappings
            (0..this.mapping_count).map(|_| tape.take()).collect()
        },
    }
}
