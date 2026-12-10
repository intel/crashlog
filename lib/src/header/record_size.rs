// Copyright (C) 2026 Intel Corporation
// SPDX-License-Identifier: MIT

use crate::node::Node;

/// Size of the Crash Log record
#[derive(Debug, Default, Clone)]
pub struct RecordSize {
    /// Size of the main section of the record in dwords
    pub record_size: u16,
    /// Size of the extended section of the record in dwords
    pub extended_record_size: u16,
}

impl RecordSize {
    /// Creates a [RecordSize] from the raw record
    pub fn from_slice(slice: &[u8]) -> Option<Self> {
        Some(RecordSize {
            record_size: u16::from_le_bytes(slice.get(4..6)?.try_into().ok()?),
            extended_record_size: u16::from_le_bytes(slice.get(6..8)?.try_into().ok()?),
        })
    }

    /// Creates a [RecordSize] from the raw record of a product with legacy header type0
    pub fn from_slice_type0_legacy(slice: &[u8]) -> Option<Self> {
        Some(RecordSize {
            record_size: u16::from_le_bytes(slice.get(16..18)?.try_into().ok()?),
            extended_record_size: 0,
        })
    }
}

impl From<&RecordSize> for Node {
    fn from(size: &RecordSize) -> Self {
        let mut node = Node::section("record_size");
        node.add(Node::field("record_size", size.record_size as u64));
        node.add(Node::field(
            "extended_record_size",
            size.extended_record_size as u64,
        ));
        node
    }
}
