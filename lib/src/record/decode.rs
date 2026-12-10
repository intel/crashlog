// Copyright (C) 2025 Intel Corporation
// SPDX-License-Identifier: MIT

use super::Record;
#[cfg(feature = "collateral_manager")]
use crate::collateral::{CollateralManager, CollateralTree};
use crate::error::Error;
use crate::header::record_types;
use crate::node::Node;
#[cfg(not(feature = "std"))]
use alloc::{str, string::String};
#[cfg(feature = "std")]
use std::str;

impl Record {
    /// Decodes a section of the [Record] located at the given `offset` into a [Node] tree using an
    /// arbitrary decode definition (`layout`).
    ///
    /// The decode definition must be CSV-encoded, use semi-colons as delimiters, and
    /// contain the following columns:
    /// - `name`:
    ///   Dot-separated path to the field in the decode output (example: `aaa.bbb.ccc`).
    ///   The path can be relative to the previous entry (example: `..bar.baz`).
    /// - `offset`: offset of the field in the record in bits.
    /// - `size`: size of the field in bits.
    /// - `description`: description of the field.
    ///
    /// # Examples
    ///
    /// ```
    /// use intel_crashlog::prelude::*;
    ///
    /// let record = Record {
    ///     header: Header::default(),
    ///     data: vec![0x42],
    ///     ..Record::default()
    /// };
    ///
    /// let csv = "name;offset;size;description;bitfield
    /// foo.bar;0;8;;0";
    ///
    /// let root = record.decode_with_csv(csv.as_bytes(), 0).unwrap();
    /// let field = root.get_by_path("foo.bar").unwrap();
    /// assert_eq!(field.kind, NodeType::Field { value: 0x42 });
    /// ```
    pub fn decode_with_csv(&self, layout: &[u8], offset: usize) -> Result<Node, Error> {
        Node::from_buffer(&self.data, layout, offset)
    }

    /// Decodes the [Record] header into a [Node] tree.
    pub fn decode_without_cm(&self) -> Node {
        let mut record = Node::record(self.header.record_type().unwrap_or("record"));
        record.add(Node::from(&self.header));

        let mut root = Node::root();
        let record_root = if let Some(custom_root) = self.get_root_path() {
            root.create_hierarchy(&custom_root)
        } else {
            &mut root
        };

        record_root.add(record);
        root
    }

    fn get_root_path(&self) -> Option<String> {
        if let Some(custom_root) = self.header.get_root_path() {
            return Some(custom_root);
        }

        if let Some(parent_header) = &self.context.parent_header {
            return parent_header.get_root_path();
        }

        None
    }

    #[cfg(feature = "collateral_manager")]
    fn get_root_path_using_cm<T: CollateralTree>(
        &self,
        cm: &mut CollateralManager<T>,
    ) -> Option<String> {
        if let Some(custom_root) = self.header.get_root_path_using_cm(cm) {
            return Some(custom_root);
        }

        if let Some(parent_header) = &self.context.parent_header
            && let Some(parent_custom_root) = parent_header.get_root_path_using_cm(cm)
        {
            return Some(parent_custom_root);
        }

        self.get_root_path()
    }

    /// Decodes a section of the [Record] located at the given `offset` into a [Node] tree using
    /// an arbitrary decode definition stored in the collateral tree.
    #[cfg(feature = "collateral_manager")]
    pub fn decode_with_decode_def<T: CollateralTree>(
        &self,
        cm: &mut CollateralManager<T>,
        decode_def: &str,
        offset: usize,
    ) -> Result<Node, Error> {
        let paths = self.header.decode_definitions_paths(cm)?;

        let mut root = Node::root();

        for mut path in paths {
            path.push(decode_def);
            let Ok(layout) = cm.get_item_with_header(&self.header, path) else {
                continue;
            };
            root.merge(self.decode_with_csv(layout, offset)?);
            return Ok(root);
        }

        Err(Error::MissingDecodeDefinitions(self.header.version.clone()))
    }

    /// Decodes the whole [Record] into a [Node] tree using the decode definitions stored in the
    /// collateral tree.
    #[cfg(feature = "collateral_manager")]
    pub fn decode<T: CollateralTree>(&self, cm: &mut CollateralManager<T>) -> Node {
        let is_core = ((self.header.version.record_type == record_types::PCORE)
            || (self.header.version.record_type == record_types::ECORE))
            && !self.header.version.errata().type0_legacy_server_box;

        let mut record = Node::record(self.header.record_type().unwrap_or("record"));
        record.add(self.header.decode(cm));

        let mut root = Node::root();
        let record_root = if let Some(custom_root) = self.get_root_path_using_cm(cm) {
            root.create_hierarchy(&custom_root)
        } else {
            &mut root
        };
        record_root.add(record);

        let project_specific_nodes = if is_core {
            self.decode_as_core_record(cm)
        } else {
            self.decode_with_decode_def(cm, "layout.csv", 0)
        };

        match project_specific_nodes {
            Ok(nodes) => record_root.merge_override(nodes),
            Err(err) => {
                log::warn!("Cannot decode record: {err}. Only the header fields will be decoded.");
            }
        };

        root
    }
}
