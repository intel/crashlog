// Copyright (C) 2025 Intel Corporation
// SPDX-License-Identifier: MIT

use intel_crashlog::prelude::*;
use std::path::{Path, PathBuf};

pub fn extract(output_path: Option<&Path>, sources: Vec<CrashLogSource>) {
    let result: Vec<CrashLog> = if sources.is_empty() {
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

    if result.is_empty() {
        log::error!("{}", Error::NoCrashLogFound);
    }

    for crashlog in result {
        let mut idx = 0;

        loop {
            let filename = if idx > 0 {
                format!("{}-{}.crashlog", crashlog.metadata, idx)
            } else {
                format!("{}.crashlog", crashlog.metadata)
            };

            let path = if let Some(output_path) = output_path {
                let mut path = output_path.to_path_buf();
                if output_path.is_dir() {
                    path.push(filename);
                }
                path
            } else {
                PathBuf::from(filename)
            };

            if path.exists() {
                if let Some(output_path) = output_path
                    && output_path.is_file()
                {
                    log::error!("{}: file already exists.", path.display());
                    break;
                }

                idx += 1;
                continue;
            }

            println!("{}", path.display());
            if let Err(err) = std::fs::write(path, crashlog.to_bytes()) {
                log::error!("Failed to write Crash Log file: {err}");
            }

            break;
        }
    }
}
