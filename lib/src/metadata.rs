// Copyright (C) 2025 Intel Corporation
// SPDX-License-Identifier: MIT

//! Information extracted alongside the Crash Log records.

mod time;

#[cfg(not(feature = "std"))]
use alloc::vec::Vec;
#[cfg(not(feature = "std"))]
use alloc::{fmt, string::String};
#[cfg(feature = "std")]
use std::fmt;

use crate::cper::CperSectionBody;
use crate::source::SourceProperties;

pub use time::{Time, TimeZone};

/// Crash Log Metadata
#[derive(Debug, Default, Clone, Eq, PartialEq)]
#[non_exhaustive]
pub struct Metadata {
    /// Name of the computer where the Crash Log has been extracted from.
    pub computer: Option<String>,
    /// Properties of the source where the Crash Log has been extracted from.
    pub source_properties: Option<SourceProperties>,
    /// Time of the extraction
    pub time: Option<Time>,
    /// When the Crash Log is extracted from a CPER, this field stores the extra CPER sections that
    /// could be read from the CPER structure.
    pub extra_cper_sections: Vec<CperSectionBody>,
}

impl fmt::Display for Metadata {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let mut sep = "";

        if let Some(computer) = &self.computer {
            write!(f, "{computer}")?;
            sep = "-";
        }

        if let Some(properties) = &self.source_properties {
            write!(f, "{sep}{}", properties.to_filename())?;
            sep = "-";
        }

        if let Some(time) = &self.time {
            write!(f, "{sep}{time}")?;
            sep = "-";
        }

        if sep.is_empty() {
            write!(f, "unnamed")?;
        }

        Ok(())
    }
}
