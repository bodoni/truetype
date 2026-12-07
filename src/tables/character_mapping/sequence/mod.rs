//! Variation sequences.

pub mod mapping;
pub mod range;

table! {
    /// A default variation-sequence table.
    pub struct Default { // DefaultUVS Table
        range_count: u32,           // numUnicodeValueRanges
        #[count(range_count)]
        ranges: Vec<range::Record>, // ranges
    }
}

table! {
    /// A non-default variation-sequence table.
    pub struct NonDefault { // NonDefaultUVS Table
        mapping_count: u32,             // numUVSMappings
        #[count(mapping_count)]
        mappings: Vec<mapping::Record>, // uvsMappings
    }
}
