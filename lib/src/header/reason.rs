// Copyright (C) 2026 Intel Corporation
// SPDX-License-Identifier: MIT

use super::Header;
#[cfg(feature = "collateral_manager")]
use crate::collateral::{CollateralManager, CollateralTree};
use crate::error::Error;
use crate::node::Node;

#[non_exhaustive]
#[derive(Clone, Copy, Debug)]
pub enum ReasonType {
    Type0,
    #[non_exhaustive]
    Type1 {
        cold_warm_reset: bool,
        global_reset: bool,
        error: bool,
        manual_trigger: bool,
        external_trigger: bool,
    },
    #[non_exhaustive]
    Type2 {
        manual_trigger: bool,
        os_trigger: bool,
        ierr: bool,
        umc: bool,
    },
}

impl ReasonType {
    fn from_u32(value: u32) -> Self {
        let reason_type = (value >> 12) & 0xF;
        match reason_type {
            1 => Self::Type1 {
                cold_warm_reset: (value & 1) != 0,
                global_reset: ((value >> 1) & 1) != 0,
                error: ((value >> 2) & 1) != 0,
                manual_trigger: ((value >> 3) & 1) != 0,
                external_trigger: ((value >> 4) & 1) != 0,
            },
            2 => Self::Type2 {
                manual_trigger: (value & 1) != 0,
                os_trigger: ((value >> 1) & 1) != 0,
                ierr: ((value >> 2) & 1) != 0,
                umc: ((value >> 3) & 1) != 0,
            },
            _ => Self::Type0,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Reason {
    value: u32,
    reason_type: ReasonType,
}

impl Reason {
    pub fn from_slice(slice: &[u8]) -> Option<Self> {
        let value = u32::from_le_bytes(slice.get(0..4)?.try_into().ok()?);
        Some(Self::from_u32(value))
    }

    pub fn from_u32(value: u32) -> Self {
        Self {
            value,
            reason_type: ReasonType::from_u32(value),
        }
    }
}

impl From<&Reason> for Node {
    fn from(reason: &Reason) -> Self {
        let mut node = Node::field("reason", reason.value as u64);
        match reason.reason_type {
            ReasonType::Type0 => (),
            ReasonType::Type1 {
                cold_warm_reset,
                global_reset,
                error,
                manual_trigger,
                external_trigger,
            } => {
                node.add(Node::field("cold_warm_reset", cold_warm_reset as u64));
                node.add(Node::field("global_reset", global_reset as u64));
                node.add(Node::field("error", error as u64));
                node.add(Node::field("manual_trigger", manual_trigger as u64));
                node.add(Node::field("external_trigger", external_trigger as u64));
            }
            ReasonType::Type2 {
                manual_trigger,
                os_trigger,
                ierr,
                umc,
            } => {
                node.add(Node::field("manual_trigger", manual_trigger as u64));
                node.add(Node::field("os_trigger", os_trigger as u64));
                node.add(Node::field("ierr", ierr as u64));
                node.add(Node::field("umc", umc as u64));
            }
        };
        node
    }
}

impl Header {
    #[cfg(feature = "collateral_manager")]
    pub(super) fn decode_project_specific_reason<T: CollateralTree>(
        &self,
        cm: &mut CollateralManager<T>,
        hdr: &mut Node,
    ) -> Result<(), Error> {
        if let Some(reason) = hdr.get_mut("reason") {
            let Some(reason_value) = reason.value() else {
                return Ok(());
            };

            let paths = self.decode_definitions_paths(cm)?;

            for mut path in paths {
                path.push("reason.csv");
                let Ok(layout) = cm.get_item_with_header(self, path) else {
                    continue;
                };

                let project_specific_fields =
                    Node::from_buffer(&reason_value.to_le_bytes(), layout, 0)?;

                reason.merge_override(project_specific_fields);
            }
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::node::NodeType;

    #[test]
    fn decode_reason_type0() {
        let reason = Node::from(&Reason::from_u32(0x42));
        assert_eq!(reason.kind, NodeType::Field { value: 0x42 });
    }

    #[test]
    fn decode_reason_type1() {
        let reason = Node::from(&Reason::from_u32((1 << 12) | 0b1000));
        let manual_trigger = reason.get("manual_trigger").unwrap();
        assert_eq!(manual_trigger.kind, NodeType::Field { value: 1 });
    }

    #[test]
    fn decode_reason_type2() {
        let reason = Node::from(&Reason::from_u32((2 << 12) | 1));
        let manual_trigger = reason.get("manual_trigger").unwrap();
        assert_eq!(manual_trigger.kind, NodeType::Field { value: 1 });
    }
}
