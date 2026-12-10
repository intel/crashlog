// Copyright (C) 2026 Intel Corporation
// SPDX-License-Identifier: MIT

use super::record_types;
use crate::errata::Errata;
use crate::error::Error;
use crate::node::Node;
#[cfg(not(feature = "std"))]
use alloc::fmt;
#[cfg(feature = "std")]
use std::fmt;

/// Version of the Crash Log record
#[derive(Clone, Debug, Default)]
pub struct Version {
    /// Revision of the record
    pub revision: u32,
    /// Type of the header
    pub header_type: u16,
    /// Product that generated the record
    pub product_id: u32,
    /// Type of the record
    pub record_type: u8,
    /// Indicates if the record has been consumed by IAFW
    pub consumed: bool,
    /// Integrity checker present
    pub cldic: bool,
}

impl Version {
    /// Creates a [Version] from the raw record
    pub fn from_slice(slice: &[u8]) -> Option<Self> {
        let version = u32::from_le_bytes(slice.get(0..4)?.try_into().ok()?);
        log::trace!("Decoding record version: {:#x}", version);

        if version == 0 || version == 0xdeadbeef {
            // Termination marker
            return None;
        }

        Some(Version {
            cldic: (version >> 30) & 1 == 1,
            consumed: (version >> 31) & 1 == 1,
            revision: version & 0xFF,
            header_type: ((version >> 8) & 0xF) as u16,
            product_id: (version >> 12) & 0xFFF,
            record_type: ((version >> 24) & 0x3F) as u8,
        })
    }

    pub fn as_u32(&self) -> u32 {
        ((self.consumed as u32) << 31)
            | ((self.cldic as u32) << 30)
            | ((self.record_type as u32) << 24)
            | (self.product_id << 12)
            | ((self.header_type as u32) << 8)
            | self.revision
    }

    pub(super) fn record_type_as_str(&self) -> Result<&'static str, Error> {
        Ok(match self.record_type {
            record_types::PMC => "PMC",
            record_types::PMC_FW_TRACE => "PMC_FW_Trace",
            record_types::PUNIT => "Punit",
            record_types::PCORE => "PCORE",
            record_types::ECORE => "ECORE",
            record_types::UNCORE => "UNCORE",
            record_types::PMC_TRACE => "PMC_TRACE",
            record_types::TCSS => "TCSS",
            record_types::PMC_RST => "PMC_RST",
            record_types::PCODE => "PCODE",
            record_types::CRASHLOG_AGENT => "CRASHLOG_AGENT",
            record_types::BOX => "BOX",
            record_types::MCA => "MCA",
            rt => return Err(Error::InvalidRecordType(rt)),
        })
    }

    pub fn errata(&self) -> Errata {
        Errata::from_version(self)
    }
}

impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let record_type = self.record_type_as_str().unwrap_or("UNKNOWN");
        write!(f, "{} revision {}", record_type, self.revision)
    }
}

impl From<&Version> for Node {
    fn from(version: &Version) -> Self {
        let mut node = Node::field("version", version.as_u32() as u64);
        node.add(Node::field("revision", version.revision as u64));
        node.add(Node::field("header_type", version.header_type as u64));
        node.add(Node::field("product_id", version.product_id as u64));
        node.add(Node::field("record_type", version.record_type as u64));
        node
    }
}
