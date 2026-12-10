// Copyright (C) 2026 Intel Corporation
// SPDX-License-Identifier: MIT

use super::{Node, NodeType};
use crate::error::Error;
#[cfg(not(feature = "std"))]
use alloc::{borrow::ToOwned, string::String, vec::Vec};

const DELIMITER: char = ';';

#[derive(Default, Debug)]
struct DecodeDefinitionEntry {
    pub name: String,
    pub offset: usize,
    pub size: usize,
    pub description: String,
}

impl Node {
    fn read_field(buffer: &[u8], offset: usize, size: usize) -> Option<u64> {
        if size > 64 {
            // Large fields don't need to be decoded.
            return None;
        }

        let mut value = 0;
        let mut bit = 0;

        while bit < size {
            let chunk_size = 8;
            let chunk = (offset + bit) / chunk_size;
            if chunk >= buffer.len() {
                return None;
            }

            let bit_offset = (offset + bit) % chunk_size;
            let mask = (1 << (size - bit).min(chunk_size)) - 1;
            value |= ((buffer[chunk] as u64 >> bit_offset) & mask) << bit;
            bit += chunk_size - bit_offset;
        }

        Some(value)
    }

    pub(crate) fn from_buffer(buffer: &[u8], layout: &[u8], offset: usize) -> Result<Node, Error> {
        let mut root = Node::root();

        let csv = str::from_utf8(layout)?;
        let mut columns = Vec::new();
        let mut current_path = Vec::new();

        for (i, line) in csv.lines().enumerate() {
            if i == 0 {
                columns = line.split(DELIMITER).collect();
                log::debug!("CSV columns: {columns:?}");
                continue;
            }

            let mut entry = DecodeDefinitionEntry::default();

            for (i, field) in line.split(DELIMITER).enumerate() {
                if let Some(column) = columns.get(i) {
                    match *column {
                        "name" => entry.name = field.into(),
                        "offset" => entry.offset = field.parse()?,
                        "size" => entry.size = field.parse()?,
                        "description" => entry.description = field.into(),
                        _ => (),
                    }
                }
            }

            if entry.name.is_empty() {
                continue;
            }

            let mut segments = entry.name.split(".");
            let Some(top) = segments.next() else {
                continue;
            };

            if !top.is_empty() {
                // Absolute path
                current_path.clear();
                current_path.push(top.to_owned());

                if root.get(top).is_none() {
                    // Top-level is assumed to be the record name
                    root.add(Node::record(top));
                }
            }

            for segment in segments {
                if segment.is_empty() {
                    let _ = current_path.pop();
                } else {
                    current_path.push(segment.to_owned());
                }
            }

            let node = root.create_hierarchy_from_iter(&current_path);
            node.description = entry.description;
            if let Some(value) = Self::read_field(buffer, offset * 8 + entry.offset, entry.size) {
                node.kind = NodeType::Field { value }
            }
        }
        Ok(root)
    }
}
