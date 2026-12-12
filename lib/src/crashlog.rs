// Copyright (C) 2025 Intel Corporation
// SPDX-License-Identifier: MIT

use crate::Error;
use crate::bert::{Berr, Bert};
#[cfg(feature = "collateral_manager")]
use crate::collateral::{CollateralManager, CollateralTree};
use crate::cper::{Cper, CperSectionBody};
use crate::metadata::Metadata;
use crate::node::Node;
use crate::region::Region;
#[cfg(feature = "extraction")]
use crate::source::{Capability, CrashLogSource};
#[cfg(not(feature = "std"))]
use alloc::{collections::VecDeque, vec, vec::Vec};
#[cfg(feature = "std")]
use std::collections::VecDeque;

/// Set of all the Crash Log records captured on a platform.
#[derive(Default)]
pub struct CrashLog {
    /// Crash Log regions captured on the platform.
    pub regions: Vec<Region>,
    /// Extra information extracted alongside the Crash Log records
    pub metadata: Metadata,
}

impl CrashLog {
    pub(crate) fn from_regions(regions: Vec<Region>) -> Result<Self, Error> {
        let mut queue = VecDeque::from(regions);
        let mut regions = Vec::new();

        while let Some(region) = queue.pop_front() {
            for child in region.get_children() {
                queue.push_back(child);
            }
            regions.push(region)
        }

        if regions.is_empty() {
            return Err(Error::InvalidCrashLog);
        }

        Ok(CrashLog {
            regions,
            ..CrashLog::default()
        })
    }

    /// Extracts the Crash Log records from [Berr].
    pub(crate) fn from_berr(berr: Berr) -> Result<Self, Error> {
        let regions = berr
            .entries
            .iter()
            .filter_map(|entry| Region::from_cper_section(&entry.cper_section))
            .collect();
        CrashLog::from_regions(regions)
    }

    /// Extracts the Crash Log records from [Cper] record.
    pub(crate) fn from_cper(cper: Cper) -> Result<Self, Error> {
        let mut regions: Vec<Region> = Vec::new();
        let mut extra_cper_sections: Vec<CperSectionBody> = Vec::new();

        for section in cper.sections {
            if let Some(region) = Region::from_cper_section(&section.body) {
                regions.push(region);
            } else {
                extra_cper_sections.push(section.body);
            }
        }

        let mut crashlog = if !regions.is_empty() {
            CrashLog::from_regions(regions)?
        } else if !extra_cper_sections.is_empty() {
            CrashLog::default()
        } else {
            return Err(Error::NoCrashLogFound);
        };

        crashlog.metadata.extra_cper_sections = extra_cper_sections;
        Ok(crashlog)
    }

    /// Decodes a raw Crash Log binary.
    pub fn from_slice(s: &[u8]) -> Result<Self, Error> {
        if let Some(berr) = Berr::from_bert_file(s) {
            CrashLog::from_berr(berr)
        } else if let Some(cper) = Cper::from_slice(s) {
            CrashLog::from_cper(cper)
        } else {
            // Input file is a single Crash Log region
            CrashLog::from_regions(vec![Region::from_slice(s)?])
        }
    }

    /// Exports the [CrashLog] as a BERT file.
    pub fn to_bert(&self) -> Vec<u8> {
        let mut berr = Berr::from_crashlog(self).to_bytes();
        let bert = Bert {
            region: 0,
            region_length: berr.len() as u32,
            ..Bert::dummy()
        };

        let mut bytes = bert.to_bytes();
        bytes.append(&mut berr);
        bytes
    }

    /// Exports the [CrashLog] as a CPER file that wraps the Crash Log regions into Firmware Error
    /// Record sections.
    pub fn to_bytes(&self) -> Vec<u8> {
        Cper::from_raw_crashlog(self).to_bytes()
    }

    /// Returns the register tree representation of the Crash Log record headers.
    pub fn decode_without_cm(&self) -> Node {
        let mut root = Node::root_with_metadata(self.metadata.clone());
        for region in self.regions.iter() {
            for record in region.records.iter() {
                root.merge(record.decode_without_cm())
            }
        }
        root
    }

    /// Returns the register tree representation of the Crash Log record content.
    #[cfg(feature = "collateral_manager")]
    pub fn decode<T: CollateralTree>(&self, cm: &mut CollateralManager<T>) -> Node {
        let mut root = Node::root_with_metadata(self.metadata.clone());
        for region in self.regions.iter() {
            for record in region.records.iter() {
                root.merge(record.decode(cm))
            }
        }
        root
    }

    /// Reads the Crash Log records reported from the system.
    ///
    /// The extraction uses the distinct sources that have the [`Capability::Extract`] capability.
    /// If a source fails during extraction, it is logged and skipped.
    ///
    /// Returns [`Error::NoCrashLogFound`] when nothing was extracted.
    #[cfg(feature = "extraction")]
    pub fn extract() -> Result<Vec<Self>, Error> {
        let crashlogs: Vec<_> = CrashLogSource::discover_distinct()
            .into_iter()
            .filter(|src| src.capabilities().contains(&Capability::Extract))
            .filter_map(|src| {
                src.extract()
                    .inspect_err(|err| log::warn!("Cannot extract Crash Log from {src}: {err}"))
                    .ok()
            })
            .flatten()
            .collect();

        if crashlogs.is_empty() {
            return Err(Error::NoCrashLogFound);
        }

        Ok(crashlogs)
    }
}
