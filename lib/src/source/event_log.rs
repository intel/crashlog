// Copyright (C) 2026 Intel Corporation
// SPDX-License-Identifier: MIT

#[cfg(target_family = "windows")]
mod win;

use crate::CrashLog;
use crate::error::Error;
#[cfg(not(feature = "std"))]
use alloc::vec::Vec;
#[cfg(all(target_family = "windows", feature = "std"))]
use std::path::{Path, PathBuf};

#[derive(Default)]
pub(super) struct EventLog {
    #[cfg(all(target_family = "windows", feature = "std"))]
    path: Option<PathBuf>,
}

impl EventLog {
    #[cfg(all(target_family = "windows", feature = "std"))]
    fn from_path(path: &Path) -> Self {
        Self {
            path: Some(path.to_owned()),
        }
    }

    pub fn is_available(&self) -> bool {
        cfg!(target_family = "windows")
    }

    pub fn extract(&self) -> Result<Vec<CrashLog>, Error> {
        #[cfg(all(target_family = "windows", feature = "std"))]
        {
            match win::extract_crashlogs(self.path.as_deref()) {
                Ok(crashlogs) => return Ok(crashlogs),
                Err(err) => log::error!("Cannot extract Crash Log from EventLog: {err}"),
            }
        }

        Err(Error::NoCrashLogFound)
    }

    #[cfg(feature = "control_commands")]
    pub fn clear(&self) -> Result<(), Error> {
        #[cfg(all(target_family = "windows", feature = "std"))]
        {
            match win::clear_whea_errors() {
                Ok(_) => return Ok(()),
                Err(err) => log::error!("Cannot clear event log: {err}"),
            }
        }

        Err(Error::Unsupported)
    }
}

impl CrashLog {
    /// Reads the Intel Crash Log records stored in an exported Windows Event Log (`.evtx`) file.
    ///
    /// The Windows event logs typically capture the records reported through ACPI.
    #[cfg(any(
        all(target_family = "windows", feature = "std", feature = "extraction"),
        doc
    ))]
    pub fn from_evtx_file(path: &std::path::Path) -> Result<Vec<Self>, Error> {
        EventLog::from_path(path).extract()
    }
}
