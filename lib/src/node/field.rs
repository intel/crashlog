// Copyright (C) 2026 Intel Corporation
// SPDX-License-Identifier: MIT

use super::error_marker::ErrorMarker;
#[cfg(not(feature = "std"))]
use alloc::fmt;
#[cfg(feature = "std")]
use std::fmt;

#[derive(Debug, Default, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum FieldState {
    #[default]
    Valid,
    Invalid(ErrorMarker),
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Field {
    pub value: u64,
    pub is_bitfield: bool,
    pub state: FieldState,
}

impl fmt::Display for Field {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self.state {
            FieldState::Valid => write!(f, "0x{:x}", self.value),
            FieldState::Invalid(ErrorMarker::NotSpecified) => write!(f, "INVALID"),
            FieldState::Invalid(error_marker) => write!(f, "INVALID ({error_marker})"),
        }
    }
}

impl Field {
    pub fn bitfield(value: u64) -> Self {
        Self {
            value,
            is_bitfield: true,
            state: FieldState::Valid,
        }
    }

    pub fn new(value: u64) -> Self {
        Self {
            value,
            is_bitfield: false,
            state: ErrorMarker::from_magic_number(value)
                .map(FieldState::Invalid)
                .unwrap_or(FieldState::Valid),
        }
    }

    pub fn is_valid(&self) -> bool {
        self.state == FieldState::Valid
    }

    pub fn valid_value(&self) -> Option<u64> {
        if self.is_valid() {
            Some(self.value)
        } else {
            None
        }
    }

    pub(super) fn reinterpret_as_error_marker(&mut self) {
        self.state = FieldState::Invalid(if self.is_bitfield {
            ErrorMarker::NotSpecified
        } else {
            ErrorMarker::from_u8(self.value.to_le_bytes()[0])
        });
    }

    pub(super) fn is_first_error_marker(&self) -> bool {
        if self.is_bitfield {
            return false;
        }

        match self.state {
            FieldState::Invalid(ErrorMarker::Skipped) => false,
            FieldState::Invalid(_) => true,
            _ => false,
        }
    }
}
