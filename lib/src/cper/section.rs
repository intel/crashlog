// Copyright (C) 2025 Intel Corporation
// SPDX-License-Identifier: MIT

pub mod fer;
pub mod processor;

#[cfg(not(feature = "std"))]
use alloc::{fmt, vec::Vec};
#[cfg(feature = "std")]
use std::fmt;

use super::descr::CperSectionDescriptor;
use crate::region::Region;
use fer::FirmwareErrorRecord;
use processor::GenericProcessorError;
use serde::Serialize;
use uguid::Guid;

pub mod guids {
    //! GUIDs of the standard CPER sections
    use uguid::Guid;
    pub const FW_ERROR_RECORD: Guid = uguid::guid!("81212a96-09ed-4996-9471-8d729c8e69ed");
    pub const PROCESSOR_GENERIC: Guid = uguid::guid!("9876ccad-47b4-4bdb-b65e-16f193c4f3db");
}

/// One of the CPER section bodies defined in the UEFI 2.10 Specifications (N.2)
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "type")]
#[non_exhaustive]
pub enum CperSectionBody {
    FirmwareErrorRecord(FirmwareErrorRecord),
    GenericProcessorError(GenericProcessorError),
    Unknown {
        guid: Guid,
        #[serde(skip_serializing)]
        data: Vec<u8>,
    },
}

impl CperSectionBody {
    /// Parses a section from a slice.
    ///
    /// Sections of an unsupported type are returned as [CperSectionBody::Unknown]. [None] is
    /// returned if the section cannot be parsed (e.g. the slice is too short).
    pub fn from_slice(guid: uguid::Guid, s: &[u8]) -> Option<Self> {
        Some(match guid {
            guids::FW_ERROR_RECORD => {
                Self::FirmwareErrorRecord(FirmwareErrorRecord::from_slice(s)?)
            }
            guids::PROCESSOR_GENERIC => {
                Self::GenericProcessorError(GenericProcessorError::from_slice(s)?)
            }
            _ => Self::Unknown {
                guid,
                data: Vec::from(s),
            },
        })
    }

    /// Returns the GUID associated with section type
    pub fn guid(&self) -> Guid {
        match self {
            CperSectionBody::FirmwareErrorRecord(_) => guids::FW_ERROR_RECORD,
            CperSectionBody::GenericProcessorError(_) => guids::PROCESSOR_GENERIC,
            CperSectionBody::Unknown { guid, .. } => *guid,
        }
    }

    /// Returns the expected size of the section in bytes.
    pub fn len(&self) -> usize {
        match self {
            CperSectionBody::FirmwareErrorRecord(fer) => fer.header.len() + fer.payload.len(),
            CperSectionBody::GenericProcessorError(section) => section.len(),
            CperSectionBody::Unknown { data, .. } => data.len(),
        }
    }

    /// Converts the section into a byte vector.
    pub fn to_bytes(&self) -> Vec<u8> {
        let bytes = match self {
            CperSectionBody::FirmwareErrorRecord(fer) => fer.to_bytes(),
            CperSectionBody::GenericProcessorError(section) => section.to_bytes(),
            CperSectionBody::Unknown { data, .. } => data.clone(),
        };

        debug_assert_eq!(bytes.len(), self.len());
        bytes
    }
}

impl fmt::Display for CperSectionBody {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Self::FirmwareErrorRecord(fer) => write!(f, "Firmware Error Record - {fer}"),
            Self::GenericProcessorError(_) => write!(f, "Generic Processor Error"),
            Self::Unknown { .. } => write!(f, "Unknown"),
        }
    }
}

/// The descriptor and the body of the CPER Section.
pub struct CperSection {
    pub descriptor: CperSectionDescriptor,
    pub body: CperSectionBody,
}

impl CperSection {
    /// Create a CPER Section from a Crash Log record.
    pub fn from_crashlog_region(region: &Region) -> CperSection {
        Self::from_body(CperSectionBody::FirmwareErrorRecord(
            fer::FirmwareErrorRecord::from_crashlog_region(region),
        ))
    }

    /// Create a CPER Section from a CPER section body and automatically populated the associated
    /// descriptor fields.
    pub fn from_body(body: CperSectionBody) -> Self {
        Self {
            descriptor: CperSectionDescriptor {
                section_type: body.guid(),
                section_length: body.len() as u32,
                ..CperSectionDescriptor::default()
            },
            body,
        }
    }

    /// Converts the section body into a byte vector. The size of the vector matches the section
    /// length specified in the descriptor.
    pub fn body_bytes(&self) -> Vec<u8> {
        let mut bytes = self.body.to_bytes();
        bytes.resize(self.descriptor.section_length as usize, 0);
        bytes
    }
}
