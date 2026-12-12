// Copyright (C) 2026 Intel Corporation
// SPDX-License-Identifier: MIT

use super::field::Field;
use super::{Node, NodeType};
use crate::error::Error;
#[cfg(not(feature = "std"))]
use alloc::{borrow::ToOwned, boxed::Box, string::String, vec::Vec};

const DELIMITER: char = ';';
const ERROR_MARKER_CHECKPOINT: &str = "error_marker_checkpoint";

#[derive(Default, Debug)]
struct DecodeDefinitionEntry {
    pub name: String,
    pub offset: usize,
    pub size: usize,
    pub description: String,
    pub bitfield: bool,
}

struct NodeBlueprint {
    description: String,
    kind: NodeType,
}

impl NodeBlueprint {
    fn apply(self, node: &mut Node) {
        if let (NodeType::Section, _) | (_, NodeType::Field(_)) = (&node.kind, &self.kind) {
            node.description = self.description;
            node.kind = self.kind;
        }
    }
}

impl From<NodeType> for NodeBlueprint {
    fn from(kind: NodeType) -> Self {
        Self {
            kind,
            ..Default::default()
        }
    }
}

impl Default for NodeBlueprint {
    fn default() -> Self {
        Self {
            description: String::default(),
            kind: NodeType::Section,
        }
    }
}

#[derive(Default)]
struct BuildStep {
    location: Vec<String>,
    blueprint: NodeBlueprint,
}

struct NodeTreeBuilder {
    root: Node,
    pending_steps: Vec<BuildStep>,
    current_path: Vec<String>,
}

impl Default for NodeTreeBuilder {
    fn default() -> Self {
        Self {
            root: Node::root(),
            pending_steps: Vec::default(),
            current_path: Vec::default(),
        }
    }
}

impl NodeTreeBuilder {
    fn move_to_root(&mut self) {
        self.current_path.clear();
    }

    fn move_to_parent_node(&mut self) {
        let _ = self.current_path.pop();
    }

    fn move_to_child_node(&mut self, child: &str) {
        self.current_path.push(child.to_owned());
    }

    fn add_node(&mut self, blueprint: NodeBlueprint) {
        if self.reached_checkpoint() {
            self.handle_checkpoint(&blueprint);
        }

        self.pending_steps.push(BuildStep {
            location: self.current_path.clone(),
            blueprint,
        });
    }

    fn reached_checkpoint(&self) -> bool {
        self.current_path
            .last()
            .map(|node| node.starts_with(ERROR_MARKER_CHECKPOINT))
            .unwrap_or(false)
    }

    fn handle_checkpoint(&mut self, blueprint: &NodeBlueprint) {
        if let NodeType::Field(ref field) = blueprint.kind
            && field.value == 0
        {
            self.handle_error();
        }
    }

    fn handle_error(&mut self) {
        while let Some(mut step) = self.pending_steps.pop() {
            let node = self.root.create_hierarchy_from_iter(step.location);
            if let NodeType::Field(ref mut field) = step.blueprint.kind {
                field.reinterpret_as_error_marker();
            }

            step.blueprint.apply(node);

            if let NodeType::Field(ref field) = node.kind
                && field.is_first_error_marker()
            {
                break;
            }
        }

        self.flush();
    }

    fn flush(&mut self) {
        while let Some(step) = self.pending_steps.pop() {
            let node = self.root.create_hierarchy_from_iter(step.location);
            step.blueprint.apply(node);
        }
    }

    fn finalize(mut self) -> Node {
        self.flush();
        self.root
    }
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
        let mut builder = NodeTreeBuilder::default();

        let csv = str::from_utf8(layout)?;
        let mut columns = Vec::new();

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
                        "bitfield" => entry.bitfield = field.parse::<i32>()? != 0,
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
                builder.move_to_root();
                builder.move_to_child_node(top);
                // Top-level is assumed to be the record name
                builder.add_node(NodeType::Record.into());
            }

            for segment in segments {
                if segment.is_empty() {
                    builder.move_to_parent_node();
                } else {
                    builder.move_to_child_node(segment);
                }
            }

            let mut bp = NodeBlueprint {
                description: entry.description,
                ..Default::default()
            };

            if let Some(value) = Self::read_field(buffer, offset * 8 + entry.offset, entry.size) {
                let field = if entry.bitfield {
                    Field::bitfield(value)
                } else {
                    Field::new(value)
                };
                bp.kind = NodeType::Field(Box::new(field));
            }

            builder.add_node(bp);
        }
        Ok(builder.finalize())
    }
}

#[cfg(test)]
mod tests {
    use super::super::error_marker::ErrorMarker;
    use super::super::field::FieldState;
    use super::*;

    const LAYOUT: &str = "name;offset;size;description;bitfield
rec.a;0;8;;0
rec.b;8;8;;0
rec.c;16;8;;0
rec.error_marker_checkpoint0;24;8;;0";

    fn decode(buffer: &[u8], layout: &str) -> Node {
        Node::from_buffer(buffer, layout.as_bytes(), 0).unwrap()
    }

    fn state(root: &Node, path: &str) -> FieldState {
        match &root.get_by_path(path).unwrap().kind {
            NodeType::Field(field) => field.state.clone(),
            kind => panic!("{path} is not a field: {kind:?}"),
        }
    }

    #[test]
    fn no_error_when_checkpoint_is_set() {
        let root = decode(&[0x11, 0x22, 0x03, 0x01], LAYOUT);
        assert_eq!(state(&root, "rec.a"), FieldState::Valid);
        assert_eq!(state(&root, "rec.b"), FieldState::Valid);
        assert_eq!(state(&root, "rec.c"), FieldState::Valid);
        assert_eq!(
            state(&root, "rec.error_marker_checkpoint0"),
            FieldState::Valid
        );
    }

    #[test]
    fn error_marker_in_last_field() {
        let root = decode(&[0x11, 0x22, 0x03, 0x00], LAYOUT);
        assert_eq!(state(&root, "rec.a"), FieldState::Valid);
        assert_eq!(state(&root, "rec.b"), FieldState::Valid);
        assert_eq!(
            state(&root, "rec.c"),
            FieldState::Invalid(ErrorMarker::Timeout)
        );
        // The checkpoint itself is a regular field
        assert_eq!(
            state(&root, "rec.error_marker_checkpoint0"),
            FieldState::Valid
        );
        assert_eq!(
            root.get_value_by_path("rec.error_marker_checkpoint0"),
            Some(0)
        );
    }

    #[test]
    fn skipped_fields_are_walked_back() {
        let root = decode(&[0x11, 0x02, 0x00, 0x00], LAYOUT);
        assert_eq!(state(&root, "rec.a"), FieldState::Valid);
        assert_eq!(
            state(&root, "rec.b"),
            FieldState::Invalid(ErrorMarker::GenericFault)
        );
        assert_eq!(
            state(&root, "rec.c"),
            FieldState::Invalid(ErrorMarker::Skipped)
        );
    }

    #[test]
    fn error_marker_codes() {
        for (marker, expected) in [
            (0x01, ErrorMarker::PreconditionNotMet),
            (0x02, ErrorMarker::GenericFault),
            (0x03, ErrorMarker::Timeout),
            (0x04, ErrorMarker::UnsupportedRequest),
            (0x7f, ErrorMarker::Unknown(0x7f)),
        ] {
            let root = decode(&[0x11, 0x22, marker, 0x00], LAYOUT);
            assert_eq!(state(&root, "rec.c"), FieldState::Invalid(expected));
            assert_eq!(state(&root, "rec.b"), FieldState::Valid);
        }
    }

    #[test]
    fn bitfields_are_not_error_markers() {
        let layout = "name;offset;size;description;bitfield
rec.a;0;8;;0
rec.b;8;8;;0
rec.c;16;4;;1
rec.d;20;4;;1
rec.error_marker_checkpoint0;24;8;;0";

        let root = decode(&[0x11, 0x04, 0x21, 0x00], layout);
        assert_eq!(state(&root, "rec.a"), FieldState::Valid);
        // First non-bitfield field holds the error marker
        assert_eq!(
            state(&root, "rec.b"),
            FieldState::Invalid(ErrorMarker::UnsupportedRequest)
        );
        // Bitfields are invalidated without a specific error marker
        assert_eq!(
            state(&root, "rec.c"),
            FieldState::Invalid(ErrorMarker::NotSpecified)
        );
        assert_eq!(
            state(&root, "rec.d"),
            FieldState::Invalid(ErrorMarker::NotSpecified)
        );
    }

    #[test]
    fn magic_numbers() {
        let layout = "name;offset;size;description;bitfield
rec.a;0;32;;0
rec.b;32;32;;0
rec.c;64;32;;0";
        let mut buffer = Vec::new();
        buffer.extend_from_slice(&0xdeadbeefu32.to_le_bytes());
        buffer.extend_from_slice(&0xbaaaaaadu32.to_le_bytes());
        buffer.extend_from_slice(&0x12345678u32.to_le_bytes());

        let root = decode(&buffer, layout);
        assert_eq!(
            state(&root, "rec.a"),
            FieldState::Invalid(ErrorMarker::NotSpecified)
        );
        assert_eq!(
            state(&root, "rec.b"),
            FieldState::Invalid(ErrorMarker::Timeout)
        );
        assert_eq!(state(&root, "rec.c"), FieldState::Valid);
    }
}
