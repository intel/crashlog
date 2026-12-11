// Copyright (C) 2026 Intel Corporation
// SPDX-License-Identifier: MIT

#[cfg(not(feature = "std"))]
use alloc::fmt;
#[cfg(feature = "std")]
use std::fmt;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ErrorMarker {
    #[default]
    NotSpecified,
    Skipped,
    PreconditionNotMet,
    GenericFault,
    Timeout,
    UnsupportedRequest,
    Unknown(u8),
}

impl fmt::Display for ErrorMarker {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Self::NotSpecified => write!(f, "NOT_SPECIFIED"),
            Self::Skipped => write!(f, "SKIPPED"),
            Self::PreconditionNotMet => write!(f, "PRECONDITION_NOT_MET"),
            Self::GenericFault => write!(f, "GENERIC_FAULT"),
            Self::Timeout => write!(f, "TIMEOUT"),
            Self::UnsupportedRequest => write!(f, "UNSUPPORTED_REQUEST"),
            Self::Unknown(marker) => write!(f, "0x{:02x}", marker),
        }
    }
}

impl ErrorMarker {
    pub fn from_u8(marker: u8) -> Self {
        match marker {
            0 => Self::Skipped,
            1 => Self::PreconditionNotMet,
            2 => Self::GenericFault,
            3 => Self::Timeout,
            4 => Self::UnsupportedRequest,
            _ => Self::Unknown(marker),
        }
    }

    pub fn from_magic_number(value: u64) -> Option<Self> {
        match value & 0xFFFFFFFF {
            0xDEADBEEF => Some(Self::NotSpecified),
            0xBAAAAAAD => Some(Self::Timeout),
            _ => None,
        }
    }
}
