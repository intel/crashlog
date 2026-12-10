// Copyright (C) 2026 Intel Corporation
// SPDX-License-Identifier: MIT

//! Lists all the Crash Log record types.
//! cbindgen:ignore

pub const PMC: u8 = 0x1;
pub const PMC_FW_TRACE: u8 = 0x2;
pub const PUNIT: u8 = 0x3;
pub const PCORE: u8 = 0x4;
pub const ECORE: u8 = 0x6;
pub const UNCORE: u8 = 0x8;
pub const PMC_TRACE: u8 = 0x11;
pub const TCSS: u8 = 0x16;
pub const PMC_RST: u8 = 0x17;
pub const PCODE: u8 = 0x19;
pub const CRASHLOG_AGENT: u8 = 0x1C;
pub const BOX: u8 = 0x3D;
pub const MCA: u8 = 0x3E;
