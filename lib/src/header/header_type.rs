// Copyright (C) 2026 Intel Corporation
// SPDX-License-Identifier: MIT

use super::reason::Reason;
use crate::error::Error;
#[cfg(not(feature = "std"))]
use alloc::vec::Vec;

#[derive(Debug, Default, Clone)]
#[non_exhaustive]
pub enum HeaderType {
    Type0,
    #[default]
    Type1,
    Type2 {
        timestamp: u64,
        agent_version: u32,
        reason: Reason,
    },
    Type3 {
        timestamp: u64,
        agent_version: u32,
        reason: Reason,
        completion_status: u32,
        collection_complete: bool,
    },
    Type4 {
        timestamp: u64,
        agent_version: u32,
        reason: Reason,
        whoami: u32,
        misc: u32,
    },
    Type5 {
        timestamp: u64,
        agent_version: u32,
        reason: Reason,
        completion_status: u32,
        collection_complete: bool,
        error_status: u32,
    },
    Type6 {
        timestamp: u64,
        agent_version: u32,
        reason: Reason,
        die_id: u8,
        socket_id: u8,
        completion_status_size: u16,
        completion_status: Vec<u32>,
        collection_complete: bool,
    },
    Type0LegacyServer {
        timestamp: u64,
        agent_version: u32,
        reason: Reason,
        die_id: u8,
        socket_id: u8,
        completion_status: u32,
        collection_complete: bool,
    },
    Type0LegacyGpu {
        timestamp: u64,
        agent_version: u32,
        reason: Reason,
        completion_status: u32,
        collection_complete: bool,
    },
}

impl HeaderType {
    fn type2_from_slice(slice: &[u8]) -> Option<Self> {
        let timestamp = u64::from_le_bytes(slice.get(8..16)?.try_into().ok()?);
        let agent_version = u32::from_le_bytes(slice.get(16..20)?.try_into().ok()?);
        let reason = Reason::from_slice(slice.get(20..24)?)?;

        Some(HeaderType::Type2 {
            timestamp,
            agent_version,
            reason,
        })
    }

    fn type3_from_slice(slice: &[u8]) -> Option<Self> {
        let timestamp = u64::from_le_bytes(slice.get(8..16)?.try_into().ok()?);
        let agent_version = u32::from_le_bytes(slice.get(16..20)?.try_into().ok()?);
        let reason = Reason::from_slice(slice.get(20..24)?)?;
        let cs_data = u32::from_le_bytes(slice.get(24..28)?.try_into().ok()?);
        let completion_status = cs_data & 0x7FFFFFFF;
        let collection_complete = (cs_data >> 31) != 0;

        Some(HeaderType::Type3 {
            timestamp,
            agent_version,
            reason,
            completion_status,
            collection_complete,
        })
    }

    fn type4_from_slice(slice: &[u8]) -> Option<Self> {
        let timestamp = u64::from_le_bytes(slice.get(8..16)?.try_into().ok()?);
        let agent_version = u32::from_le_bytes(slice.get(16..20)?.try_into().ok()?);
        let reason = Reason::from_slice(slice.get(20..24)?)?;
        let whoami = u32::from_le_bytes(slice.get(24..28)?.try_into().ok()?);
        let misc = u32::from_le_bytes(slice.get(28..32)?.try_into().ok()?);

        Some(HeaderType::Type4 {
            timestamp,
            agent_version,
            reason,
            whoami,
            misc,
        })
    }

    fn type5_from_slice(slice: &[u8]) -> Option<Self> {
        let timestamp = u64::from_le_bytes(slice.get(8..16)?.try_into().ok()?);
        let agent_version = u32::from_le_bytes(slice.get(16..20)?.try_into().ok()?);
        let reason = Reason::from_slice(slice.get(20..24)?)?;
        let cs_data = u32::from_le_bytes(slice.get(24..28)?.try_into().ok()?);
        let completion_status = cs_data & 0x7FFFFFFF;
        let collection_complete = (cs_data >> 31) != 0;
        let error_status = u32::from_le_bytes(slice.get(28..32)?.try_into().ok()?);

        Some(HeaderType::Type5 {
            timestamp,
            agent_version,
            reason,
            completion_status,
            collection_complete,
            error_status,
        })
    }

    fn type6_from_slice(slice: &[u8]) -> Option<Self> {
        let timestamp = u64::from_le_bytes(slice.get(8..16)?.try_into().ok()?);
        let agent_version = u32::from_le_bytes(slice.get(16..20)?.try_into().ok()?);
        let reason = Reason::from_slice(slice.get(20..24)?)?;
        let die_skt_info = slice.get(24..28)?;

        let die_id = die_skt_info[0];
        let socket_id = die_skt_info[1];
        let completion_status_size = u16::from_le_bytes(die_skt_info[2..4].try_into().ok()?) & 0x7F;
        let collection_complete = (die_skt_info[3] & 0x80) != 0;

        let completion_status = (0..completion_status_size)
            .map(|dword| {
                let index = (28 + dword * 4) as usize;
                Some(u32::from_le_bytes(
                    slice.get(index..index + 4)?.try_into().ok()?,
                ))
            })
            .collect::<Option<Vec<u32>>>()?;

        Some(HeaderType::Type6 {
            timestamp,
            agent_version,
            reason,
            die_id,
            socket_id,
            completion_status_size,
            completion_status,
            collection_complete,
        })
    }

    fn type0_legacy_server_from_slice(slice: &[u8]) -> Option<Self> {
        let reason = Reason::from_slice(slice.get(4..8)?)?;
        let timestamp = u64::from_le_bytes(slice.get(8..16)?.try_into().ok()?);
        let agent_version = u32::from_le_bytes(slice.get(20..24)?.try_into().ok()?);
        let socket_id = *slice.get(24)?;
        let cs_data = u32::from_le_bytes(slice.get(28..32)?.try_into().ok()?);
        let completion_status = cs_data & 0x7FFFFFFF;
        let collection_complete = (cs_data >> 31) != 0;

        // Encoded die_id
        let revision = slice.first()?;
        let die_idx = revision & 0x3;

        let die_id = if ((revision >> 7) & 1) == 1 {
            die_idx + 9
        } else {
            die_idx << 2
        };

        Some(HeaderType::Type0LegacyServer {
            timestamp,
            agent_version,
            reason,
            die_id,
            socket_id,
            completion_status,
            collection_complete,
        })
    }

    fn type0_legacy_gpu_from_slice(slice: &[u8]) -> Option<Self> {
        let reason = Reason::from_slice(slice.get(4..8)?)?;
        let timestamp = u64::from_le_bytes(slice.get(8..16)?.try_into().ok()?);
        let agent_version = u32::from_le_bytes(slice.get(20..24)?.try_into().ok()?);
        let cs_data = u32::from_le_bytes(slice.get(28..32)?.try_into().ok()?);
        let completion_status = cs_data & 0x7FFFFFFF;
        let collection_complete = (cs_data >> 31) != 0;

        Some(HeaderType::Type0LegacyGpu {
            timestamp,
            agent_version,
            reason,
            completion_status,
            collection_complete,
        })
    }

    pub fn from_slice(header_type_value: u16, slice: &[u8]) -> Result<Self, Error> {
        match header_type_value {
            0 => Ok(HeaderType::Type0),
            1 => Ok(HeaderType::Type1),
            2 => Self::type2_from_slice(slice).ok_or(Error::InvalidHeader),
            3 => Self::type3_from_slice(slice).ok_or(Error::InvalidHeader),
            4 => Self::type4_from_slice(slice).ok_or(Error::InvalidHeader),
            5 => Self::type5_from_slice(slice).ok_or(Error::InvalidHeader),
            6 => Self::type6_from_slice(slice).ok_or(Error::InvalidHeader),
            type_value => Err(Error::InvalidHeaderType(type_value)),
        }
    }

    pub fn from_slice_type0_legacy_server(slice: &[u8]) -> Result<Self, Error> {
        Self::type0_legacy_server_from_slice(slice).ok_or(Error::InvalidHeader)
    }

    pub fn from_slice_type0_legacy_gpu(slice: &[u8]) -> Result<Self, Error> {
        Self::type0_legacy_gpu_from_slice(slice).ok_or(Error::InvalidHeader)
    }
}
