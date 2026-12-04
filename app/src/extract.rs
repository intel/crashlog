// Copyright (C) 2025 Intel Corporation
// SPDX-License-Identifier: MIT

use intel_crashlog::prelude::*;
use std::ffi::{OsStr, OsString};
use std::iter;
use std::path::{Path, PathBuf};

/// Highest `-N` suffix tried.
const MAX_IDX: u32 = 100_000;
const EXTENSION: &str = ".crashlog";

/// Splits `dir/name.ext` into (`dir/name`, `.ext`).
fn split_ext(path: &Path) -> (PathBuf, OsString) {
    match path.extension() {
        Some(ext) => {
            let mut dot_ext = OsString::from(".");
            dot_ext.push(ext);
            (path.with_extension(""), dot_ext)
        }
        None => (path.to_path_buf(), OsString::new()),
    }
}

/// Returns the output path without extension, and the extension.
fn get_base_path(output_path: Option<&Path>, crashlog: &CrashLog) -> (PathBuf, OsString) {
    let filename = crashlog.metadata.to_string();
    match output_path {
        Some(path) if path.is_dir() => (path.join(filename), EXTENSION.into()),
        Some(path) => split_ext(path),
        None => (PathBuf::from(filename), EXTENSION.into()),
    }
}

fn get_unique_path(base: &Path, ext: &OsStr) -> Option<PathBuf> {
    let candidate = |idx: Option<u32>| {
        let mut name = base.as_os_str().to_os_string();
        if let Some(idx) = idx {
            name.push(format!("-{idx}"));
        }
        name.push(ext);
        PathBuf::from(name)
    };

    iter::once(None)
        .chain((1..=MAX_IDX).map(Some))
        .map(candidate)
        .find(|candidate| !candidate.exists())
}

pub fn extract(output_path: Option<&Path>, sources: Vec<CrashLogSource>) -> Result<(), Error> {
    let crashlogs: Vec<CrashLog> = if sources.is_empty() {
        CrashLog::extract().unwrap_or_default()
    } else {
        sources
            .iter()
            .filter_map(|src| {
                src.extract()
                    .inspect_err(|err| log::error!("Error while extracting from {src}: {err}"))
                    .ok()
            })
            .flatten()
            .collect()
    };

    if crashlogs.is_empty() {
        return Err(Error::NoCrashLogFound);
    }

    for crashlog in &crashlogs {
        let (base, ext) = get_base_path(output_path, crashlog);
        let unique_path = get_unique_path(&base, &ext).ok_or_else(|| {
            log::error!(
                "No available filename for {}{} (tried up to -{MAX_IDX})",
                base.display(),
                ext.display()
            );
            Error::InvalidFilename
        })?;
        std::fs::write(&unique_path, crashlog.to_bytes()).inspect_err(|err| {
            log::error!("Failed to write Crash Log {}: {err}", unique_path.display())
        })?;
        println!("{}", unique_path.display());
    }

    Ok(())
}
