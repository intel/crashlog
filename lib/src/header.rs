// Copyright (C) 2025 Intel Corporation
// SPDX-License-Identifier: MIT

//! Data structures used in the Crash Log record headers.

mod header_type;
mod reason;
mod record_size;
/// cbindgen:ignore
pub mod record_types;
mod version;

#[cfg(feature = "collateral_manager")]
use crate::collateral::{CollateralManager, CollateralTree, ItemPath, PVSS};
use crate::errata::Errata;
use crate::error::Error;
use crate::node::Node;
#[cfg(not(feature = "std"))]
use alloc::{
    fmt, format,
    string::{String, ToString},
    vec,
    vec::Vec,
};
#[cfg(feature = "std")]
use std::fmt;

pub use header_type::HeaderType;
pub use reason::Reason;
pub use record_size::RecordSize;
pub use version::Version;

/// Header of a Crash Log record
#[derive(Debug, Default, Clone)]
pub struct Header {
    /// Version ID
    pub version: Version,
    /// Size of the record
    pub size: RecordSize,
    /// Optional fields
    pub header_type: HeaderType,
}

impl Header {
    /// Decodes a header of a raw Crash Log record.
    pub fn from_slice(slice: &[u8]) -> Result<Option<Self>, Error> {
        let Some(version) = Version::from_slice(slice) else {
            // Termination marker
            return Ok(None);
        };
        let errata = Errata::from_version(&version);

        let size = if errata.type0_legacy_server || errata.type0_legacy_gpu {
            RecordSize::from_slice_type0_legacy(slice).ok_or(Error::InvalidHeader)?
        } else {
            RecordSize::from_slice(slice).ok_or(Error::InvalidHeader)?
        };

        let header_type = if errata.type0_legacy_server {
            HeaderType::from_slice_type0_legacy_server(slice)?
        } else if errata.type0_legacy_gpu {
            HeaderType::from_slice_type0_legacy_gpu(slice)?
        } else {
            HeaderType::from_slice(version.header_type, slice)?
        };

        Ok(Some(Header {
            version,
            size,
            header_type,
        }))
    }

    /// Returns the granularity of the record size fields in bytes
    #[inline]
    fn record_size_granularity(&self) -> usize {
        if self.version.errata().core_record_size_bytes {
            return 1;
        }
        4
    }

    /// Returns the size of the record in bytes.
    #[inline]
    pub fn record_size(&self) -> usize {
        (self.size.record_size as usize + self.size.extended_record_size as usize)
            * self.record_size_granularity()
    }

    /// Returns the offset of the extended record in bytes if present.
    #[inline]
    pub fn extended_record_offset(&self) -> Option<usize> {
        if self.size.extended_record_size > 0 {
            Some(self.size.record_size as usize * self.record_size_granularity())
        } else {
            None
        }
    }

    /// Returns the size of the record in bytes.
    #[inline]
    pub fn revision(&self) -> u32 {
        self.version.revision
    }

    /// Returns the product ID of the record.
    #[inline]
    pub fn product_id(&self) -> u32 {
        self.version.product_id
    }

    /// Returns the Three-Letter Acronym associated to the product ID specified in the header.
    #[cfg(feature = "collateral_manager")]
    pub fn product<'a, T: CollateralTree>(
        &self,
        cm: &'a CollateralManager<T>,
    ) -> Result<&'a str, Error> {
        cm.target_info
            .get(&self.product_id())
            .map(|target_info| target_info.product.as_str())
            .ok_or_else(|| Error::InvalidProductID(self.product_id()))
    }

    /// Returns the product variant associated to the product ID specified in the header.
    #[cfg(feature = "collateral_manager")]
    pub fn variant<'a, T: CollateralTree>(&self, cm: &'a CollateralManager<T>) -> Option<&'a str> {
        cm.target_info
            .get(&self.product_id())
            .map(|target_info| target_info.variant.as_str())
    }

    /// Returns the ID of the socket that generated the record.
    pub fn socket_id(&self) -> u8 {
        match self.header_type {
            HeaderType::Type6 { socket_id, .. } => socket_id,
            HeaderType::Type0LegacyServer { socket_id, .. } => socket_id,
            _ => 0,
        }
    }

    /// Returns the ID of the die that generated the record.
    pub fn die_id(&self) -> Option<u8> {
        match self.header_type {
            HeaderType::Type6 { die_id, .. } => Some(die_id),
            HeaderType::Type0LegacyServer { die_id, .. } => Some(die_id),
            _ => None,
        }
    }

    /// Returns the name of the die that generated the record.
    ///
    /// This requires a [CollateralManager] as the die names are product-specific.
    #[cfg(feature = "collateral_manager")]
    pub fn die<'a, T: CollateralTree>(&self, cm: &'a CollateralManager<T>) -> Option<&'a str> {
        self.get_die_name(&self.die_id()?, cm)
    }

    #[cfg(feature = "collateral_manager")]
    pub(crate) fn get_die_name<'a, T: CollateralTree>(
        &self,
        die_id: &u8,
        cm: &'a CollateralManager<T>,
    ) -> Option<&'a str> {
        let target_info = cm.target_info.get(&self.product_id())?;
        let die_name = target_info.die_id.get(die_id)?;
        Some(die_name)
    }

    /// Returns the type of the record.
    pub fn record_type(&self) -> Result<&'static str, Error> {
        self.version.record_type_as_str()
    }

    #[cfg(feature = "collateral_manager")]
    pub(super) fn decode_definitions_paths<T: CollateralTree>(
        &self,
        cm: &CollateralManager<T>,
    ) -> Result<Vec<ItemPath>, Error> {
        let record_type = self.record_type()?;
        let revision = self.revision().to_string();

        Ok(if let Some(die) = self.die(cm) {
            let die_id = die.trim_end_matches(char::is_numeric);
            vec![ItemPath::new([
                "decode-defs",
                record_type,
                die_id,
                &revision,
            ])]
        } else {
            vec![
                ItemPath::new(["decode-defs", record_type, &revision]),
                ItemPath::new(["decode-defs", record_type, "all"]),
            ]
        })
    }

    #[cfg(feature = "collateral_manager")]
    /// Returns the [PVSS] associated to this header.
    pub fn pvss<T: CollateralTree>(&self, cm: &CollateralManager<T>) -> Result<PVSS, Error> {
        let product = match self.product(cm) {
            Err(Error::InvalidProductID(0)) => "all",
            res => res?,
        };
        let variant = self.variant(cm).unwrap_or("all");

        Ok(PVSS {
            product: product.into(),
            variant: variant.into(),
            ..PVSS::default()
        })
    }

    #[cfg(feature = "collateral_manager")]
    pub(crate) fn decode<T: CollateralTree>(&self, cm: &mut CollateralManager<T>) -> Node {
        let mut root = Node::from(self);
        if let Err(err) = self.decode_project_specific_reason(cm, &mut root) {
            log::error!("Failed to decode reason field: {}", err);
        }
        root
    }

    /// Returns the size of the header in bytes.
    pub fn header_size(&self) -> usize {
        match self.header_type {
            HeaderType::Type0 | HeaderType::Type1 => 8,
            HeaderType::Type2 { .. } => 24,
            HeaderType::Type3 { .. } => 28,
            HeaderType::Type4 { .. } => 32,
            HeaderType::Type5 { .. } => 32,
            HeaderType::Type6 {
                completion_status_size,
                ..
            } => 28 + completion_status_size as usize * 4,
            HeaderType::Type0LegacyServer { .. } => 32,
            HeaderType::Type0LegacyGpu { .. } => 32,
        }
    }

    #[cfg(feature = "collateral_manager")]
    pub(super) fn get_root_path_using_cm<T: CollateralTree>(
        &self,
        cm: &CollateralManager<T>,
    ) -> Option<String> {
        if let HeaderType::Type6 { socket_id, .. } | HeaderType::Type0LegacyServer { socket_id, .. } =
            self.header_type
            && let Some(die) = self.die(cm)
        {
            return Some(format!("processors.cpu{socket_id}.{die}"));
        }

        None
    }

    pub(super) fn get_root_path(&self) -> Option<String> {
        if let HeaderType::Type6 {
            socket_id, die_id, ..
        }
        | HeaderType::Type0LegacyServer {
            socket_id, die_id, ..
        } = self.header_type
        {
            return Some(format!("processors.cpu{socket_id}.die{die_id}"));
        }

        None
    }
}

impl fmt::Display for Header {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let record_type = self.record_type().unwrap_or("RECORD");
        let version = format!(
            "product_id=0x{0:x}, record_type=0x{1:x}, revision=0x{2:x}",
            self.version.product_id, self.version.record_type, self.version.revision
        );
        let header_type = match self.header_type {
            HeaderType::Type6 {
                socket_id, die_id, ..
            }
            | HeaderType::Type0LegacyServer {
                socket_id, die_id, ..
            } => {
                format!("die_id={die_id}, socket_id={socket_id}")
            }
            _ => "..".to_string(),
        };

        write!(f, "{record_type} - ({version}, {header_type})")
    }
}

impl From<&Header> for Node {
    fn from(header: &Header) -> Self {
        let mut node = Node::section("hdr");
        node.add(Node::from(&header.version));
        node.add(Node::from(&header.size));

        match header.header_type {
            HeaderType::Type2 {
                timestamp,
                agent_version,
                reason,
            } => {
                node.add(Node::field("timestamp", timestamp));
                node.add(Node::field("agent_version", agent_version as u64));
                node.add(Node::from(&reason));
            }
            HeaderType::Type3 {
                timestamp,
                agent_version,
                reason,
                completion_status,
                collection_complete,
            } => {
                node.add(Node::field("timestamp", timestamp));
                node.add(Node::field("agent_version", agent_version as u64));
                node.add(Node::from(&reason));

                let mut completion_status_node = Node::section("completion_status");
                completion_status_node
                    .add(Node::field("completion_status", completion_status as u64));
                completion_status_node.add(Node::field(
                    "record_collection_completed",
                    collection_complete as u64,
                ));
                node.add(completion_status_node);
            }
            HeaderType::Type4 {
                timestamp,
                agent_version,
                reason,
                whoami,
                misc,
            } => {
                node.add(Node::field("timestamp", timestamp));
                node.add(Node::field("agent_version", agent_version as u64));
                node.add(Node::from(&reason));
                node.add(Node::field("whoami", whoami as u64));
                node.add(Node::field("misc", misc as u64));
            }
            HeaderType::Type5 {
                timestamp,
                agent_version,
                reason,
                completion_status,
                collection_complete,
                error_status,
            } => {
                node.add(Node::field("timestamp", timestamp));
                node.add(Node::field("agent_version", agent_version as u64));
                node.add(Node::from(&reason));
                node.add(Node::field("error_status", error_status as u64));

                let mut completion_status_node = Node::section("completion_status");
                completion_status_node
                    .add(Node::field("completion_status", completion_status as u64));
                completion_status_node.add(Node::field(
                    "record_collection_completed",
                    collection_complete as u64,
                ));
                node.add(completion_status_node);
            }
            HeaderType::Type6 {
                timestamp,
                agent_version,
                reason,
                die_id,
                socket_id,
                ref completion_status,
                completion_status_size,
                collection_complete,
            } => {
                node.add(Node::field("timestamp", timestamp));
                node.add(Node::field("agent_version", agent_version as u64));
                node.add(Node::from(&reason));
                let mut die_skt_info = Node::section("die_skt_info");
                die_skt_info.add(Node::field("die_id", die_id as u64));
                die_skt_info.add(Node::field("socket_id", socket_id as u64));
                die_skt_info.add(Node::field(
                    "completion_status_size",
                    completion_status_size as u64,
                ));
                die_skt_info.add(Node::field(
                    "record_collection_completed",
                    collection_complete as u64,
                ));
                node.add(die_skt_info);

                for (i, completion_status) in completion_status.iter().enumerate() {
                    node.add(Node::field(
                        &format!("completion_status{i}"),
                        *completion_status as u64,
                    ));
                }
            }
            HeaderType::Type0LegacyServer {
                timestamp,
                agent_version,
                reason,
                die_id,
                socket_id,
                completion_status,
                collection_complete,
            } => {
                node.add(Node::field("timestamp", timestamp));
                node.add(Node::field("agent_version", agent_version as u64));
                node.add(Node::from(&reason));
                node.add(Node::field("die_id", die_id as u64));
                node.add(Node::field("socket_id", socket_id as u64));
                node.add(Node::field("completion_status", completion_status as u64));
                node.add(Node::field(
                    "record_collection_completed",
                    collection_complete as u64,
                ));
            }
            HeaderType::Type0LegacyGpu {
                timestamp,
                agent_version,
                reason,
                completion_status,
                collection_complete,
            } => {
                node.add(Node::field("timestamp", timestamp));
                node.add(Node::field("agent_version", agent_version as u64));
                node.add(Node::from(&reason));
                node.add(Node::field("completion_status", completion_status as u64));
                node.add(Node::field(
                    "record_collection_completed",
                    collection_complete as u64,
                ));
            }
            _ => (),
        }

        node
    }
}
