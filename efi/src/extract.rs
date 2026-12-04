// Copyright (C) 2025 Intel Corporation
// SPDX-License-Identifier: MIT

use alloc::string::{String, ToString};
use alloc::{format, vec::Vec};
use core::{fmt, iter};
use intel_crashlog::CrashLog;
use uefi::fs::{FileSystem, Path, PathBuf};
use uefi::prelude::*;
use uefi::{CString16, println};

/// Highest `-N` suffix tried. Lower than in the OS app, as each check opens a file.
const MAX_IDX: u32 = 999;
const EXTENSION: &str = ".crashlog";

/// Output file: `dir\stem[-N]ext`.
struct Target {
    dir: PathBuf,
    stem: String,
    /// Extension with its dot, or empty.
    ext: String,
}

impl Target {
    fn file_name(&self, idx: Option<u32>) -> String {
        match idx {
            Some(index) => format!("{}-{index}{}", self.stem, self.ext),
            None => format!("{}{}", self.stem, self.ext),
        }
    }

    fn file_path(&self, idx: Option<u32>) -> Result<PathBuf, uefi::Error> {
        let file_name = self.file_name(idx);
        let name = CString16::try_from(file_name.as_str()).map_err(|err| {
            log::error!("Cannot use filename {file_name}: {err:?}");
            uefi::Error::from(Status::INVALID_PARAMETER)
        })?;

        Ok(self.dir.join(PathBuf::from(name)))
    }
}

impl fmt::Display for Target {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.dir.is_empty() {
            write!(f, "{}", self.file_name(None))
        } else {
            write!(f, "{}\\{}", self.dir, self.file_name(None))
        }
    }
}

fn fs_error(err: uefi::fs::Error) -> uefi::Error {
    match err {
        uefi::fs::Error::Io(err) => err.uefi_error,
        _ => uefi::Error::from(Status::INVALID_PARAMETER),
    }
}

/// An empty path is the volume root.
fn is_dir(fs: &mut FileSystem, path: &Path) -> bool {
    path.is_empty() || fs.metadata(path).is_ok_and(|info| info.is_directory())
}

fn split_ext(file_name: &str) -> (String, String) {
    match file_name.rfind('.') {
        Some(idx) if idx > 0 => (file_name[..idx].into(), file_name[idx..].into()),
        _ => (file_name.to_string(), String::new()),
    }
}

fn normalize_path(path: &Path) -> PathBuf {
    let mut normalized_path = PathBuf::new();

    for component in path.components() {
        normalized_path.push(PathBuf::from(component));
    }

    normalized_path
}

/// Returns where the Crash Log is written: directory, file stem and extension
fn get_base_target(
    fs: &mut FileSystem,
    output_path: Option<&Path>,
    crashlog: &CrashLog,
) -> Result<Target, uefi::Error> {
    let name = crashlog.metadata.to_string();
    let Some(path) = output_path else {
        return Ok(Target {
            dir: PathBuf::new(),
            stem: name,
            ext: EXTENSION.into(),
        });
    };

    let normalized_path = normalize_path(path);
    if is_dir(fs, &normalized_path) {
        return Ok(Target {
            dir: normalized_path,
            stem: name,
            ext: EXTENSION.into(),
        });
    }

    // A trailing `\` (or `/`) means the user asked for a directory, which does not exist.
    if path.to_string().ends_with('\\') {
        log::error!("Output directory {path} does not exist");
        return Err(uefi::Error::from(Status::NOT_FOUND));
    }

    let filename = normalized_path
        .components()
        .last()
        .map(|component| component.to_string())
        .unwrap_or_default();
    let (stem, ext) = split_ext(&filename);

    Ok(Target {
        dir: normalized_path.parent().unwrap_or_default(),
        stem,
        ext,
    })
}

fn get_unique_path(fs: &mut FileSystem, target: &Target) -> Result<PathBuf, uefi::Error> {
    for idx in iter::once(None).chain((1..=MAX_IDX).map(Some)) {
        let path = target.file_path(idx)?;
        if !fs.try_exists(&path).map_err(|err| {
            log::error!("Cannot check {path}: {err:?}");
            fs_error(err)
        })? {
            return Ok(path);
        }
    }

    log::error!("No available filename for {target} (tried up to -{MAX_IDX})");
    Err(uefi::Error::from(Status::ABORTED))
}

pub fn extract(output_path: Option<&Path>) -> Result<(), uefi::Error> {
    let crashlogs: Vec<CrashLog> = CrashLog::extract().unwrap_or_default();

    if crashlogs.is_empty() {
        log::error!("No Crash Log found");
        return Err(uefi::Error::from(Status::NOT_FOUND));
    }

    let image = uefi::boot::image_handle();
    let fs_protocol = uefi::boot::get_image_file_system(image)
        .inspect_err(|err| log::error!("Failed to open FileSystem protocol: {err}"))?;
    let mut fs = FileSystem::new(fs_protocol);

    for crashlog in &crashlogs {
        let target = get_base_target(&mut fs, output_path, crashlog)?;
        let unique_path = get_unique_path(&mut fs, &target)?;
        fs.write(&unique_path, crashlog.to_bytes()).map_err(|err| {
            log::error!("Failed to write Crash Log {unique_path}: {err:?}");
            fs_error(err)
        })?;
        println!("{unique_path}");
    }
    Ok(())
}
