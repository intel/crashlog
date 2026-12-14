// Copyright (C) 2026 Intel Corporation
// SPDX-License-Identifier: MIT

use super::pmt::{PciBdf, PmtGuid};
#[cfg(not(feature = "std"))]
use alloc::{collections::BTreeSet, string::String, string::ToString};
#[cfg(feature = "std")]
use std::collections::BTreeSet;

/// Properties of the Crash Log source
///
/// Variants are `#[non_exhaustive]`: outside this crate, match them with `{ .. }`,
/// e.g. `SourceProperties::Acpi { .. }`.
#[derive(Debug, Clone, Eq, Ord, PartialEq, PartialOrd)]
#[non_exhaustive]
pub enum SourceProperties {
    /// ACPI BERT table
    #[non_exhaustive]
    Acpi,
    /// OS Event Log
    #[non_exhaustive]
    EventLog,
    /// Intel PMT Device
    #[non_exhaustive]
    Pmt {
        /// Name of the PMT Crash Log endpoint
        name: Option<String>,
        /// PCI Segment, Bus, Device and Function of the PMT Crash Log endpoints
        bdf: Option<PciBdf>,
        /// GUIDs of the PMT Crash Log endpoints
        guids: BTreeSet<PmtGuid>,
    },
}

impl SourceProperties {
    /// Returns a name that can be used for files holding Crash Logs with these properties
    ///
    /// - `Acpi`: `acpi`
    /// - `EventLog`: `evt`
    /// - `Pmt`: `pmt[_<name>][_<bdf>][_<guid>+<guid>…]`, each part present only when known.
    ///   GUIDs are in ascending numeric order, shown by name if known, otherwise as `0x` followed
    ///   by 8 hex digits:
    ///
    /// ```text
    /// pmt_crashlog0_0000_03_00.0_BMG_X2_PUNIT        (named endpoint)
    /// pmt_0000_03_00.0_BMG_X2_PUNIT+BMG_X2_OOBMSM    (BDF source)
    /// ```
    pub(crate) fn to_filename(&self) -> String {
        match self {
            Self::Acpi => String::from("acpi"),
            Self::EventLog => String::from("evt"),
            Self::Pmt { name, bdf, guids } => {
                let mut filename = String::from("pmt");

                if let Some(name) = name {
                    filename.push('_');
                    filename.push_str(name);
                }

                if let Some(bdf) = bdf {
                    filename.push('_');
                    filename.push_str(&bdf.to_filename());
                }

                if !guids.is_empty() {
                    filename.push('_');
                }

                let mut guid_sep = "";
                for guid in guids {
                    filename.push_str(guid_sep);
                    filename.push_str(&guid.to_string());
                    guid_sep = "+";
                }

                filename
            }
        }
    }
}
