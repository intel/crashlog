// Copyright (C) 2026 Intel Corporation
// SPDX-License-Identifier: MIT

use super::Analyzer;
use super::mca::Bank;
use super::tag::Tag;
use crate::node::Node;
#[cfg(not(feature = "std"))]
use alloc::{borrow::ToOwned, fmt, string::String};
#[cfg(feature = "std")]
use std::fmt;

#[non_exhaustive]
#[derive(Clone, PartialEq, Eq)]
pub enum CrashLogReason {
    Raw(u32),
    Custom(String),
    ManualTrigger,
    ExternalTrigger,
    OsTrigger,
    Error,
    InternalError,
    UncorrectableMachineCheck,
}

impl fmt::Display for CrashLogReason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Raw(value) => write!(f, "{value:X}H"),
            Self::Custom(reason) => write!(f, "{reason}"),
            Self::ManualTrigger => write!(f, "MANUAL_TRIGGER"),
            Self::ExternalTrigger => write!(f, "EXTERNAL_TRIGGER"),
            Self::OsTrigger => write!(f, "OS_TRIGGER"),
            Self::InternalError => write!(f, "IERR"),
            Self::Error => write!(f, "ERROR"),
            Self::UncorrectableMachineCheck => write!(f, "UMC"),
        }
    }
}

impl Analyzer<'_> {
    pub(super) fn analyze_reason(&mut self, node: &Node) {
        let Some(reason_node) = node.get_by_path("hdr.reason") else {
            return;
        };

        for field in reason_node.children() {
            let Some(value) = field.value() else {
                continue;
            };

            if value == 0 {
                continue;
            }

            let (priority, reason) = match field.name.as_str() {
                "manual_trigger" => (10, CrashLogReason::ManualTrigger),
                "os_trigger" => (10, CrashLogReason::OsTrigger),
                "external_trigger" => (0, CrashLogReason::ExternalTrigger),
                "ierr" => (4, CrashLogReason::InternalError),
                "umc" | "umcf" => (4, CrashLogReason::UncorrectableMachineCheck),
                "error" => (1, CrashLogReason::Error),
                "pcode_mca" | "dcode_mca" => {
                    self.triage_mca_bank(&Bank::from_pcode_mca(value as u16));
                    continue;
                }
                reason => (1, CrashLogReason::Custom(reason.to_owned().to_uppercase())),
            };

            self.tag_with_priority(
                priority,
                Tag::CrashLogReason {
                    record: node.name.to_uppercase(),
                    reason,
                },
            );
        }

        if reason_node.children().next().is_none()
            && let Some(value) = reason_node.value()
        {
            self.tag(Tag::CrashLogReason {
                record: node.name.to_uppercase(),
                reason: CrashLogReason::Raw(value as u32),
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crashlog_reason_raw() {
        let mut root = Node::root();
        root.add(Node::record("punit"));
        let hdr = root.create_hierarchy("punit.hdr");
        hdr.add(Node::field("reason", 0x42));

        let tags = Analyzer::default().with_input(&root).analyze().tags;

        assert!(
            tags.iter()
                .any(|t| t.to_string() == "CRASHLOG_REASON.PUNIT.42H")
        );
    }

    #[test]
    fn crashlog_reason_manual_trigger() {
        let mut root = Node::root();
        root.add(Node::record("punit"));
        let hdr = root.create_hierarchy("punit.hdr.reason");
        hdr.add(Node::field("manual_trigger", 1));

        let tags = Analyzer::default().with_input(&root).analyze().tags;

        assert!(
            tags.iter()
                .any(|t| t.to_string() == "CRASHLOG_REASON.PUNIT.MANUAL_TRIGGER")
        );
    }

    #[test]
    fn crashlog_reason_pcode_mca() {
        let mut root = Node::root();
        root.add(Node::record("punit"));
        let reason = root.create_hierarchy("punit.hdr.reason");
        reason.add(Node::field("pcode_mca", 0x1234));

        let tags = Analyzer::default().with_input(&root).analyze().tags;

        assert!(
            tags.iter()
                .any(|t| t.to_string() == "MCA.BANK4.INTERNAL_UNCLASSIFIED_002H.MSCOD_1234H")
        );
    }
}
