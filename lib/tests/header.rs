// Copyright (C) 2025 Intel Corporation
// SPDX-License-Identifier: MIT

use intel_crashlog::prelude::*;
use std::fs;
use std::path::Path;

const COLLATERAL_TREE_PATH: &str = "tests/collateral";

#[test]
fn decode_header_size() {
    // 0x3e07a108
    let data = vec![0x08, 0xa1, 0x07, 0x3e, 0x2, 0x0, 0x0, 0x0];
    let header = Header::from_slice(&data).unwrap().unwrap();

    assert_eq!(header.size.record_size, 2);

    let record_size_bytes = header.record_size();
    assert_eq!(record_size_bytes, 8);

    let revision = header.revision();
    assert_eq!(revision, 8);

    let product_id = header.product_id();
    assert_eq!(product_id, 0x7A);

    let record_type = header.record_type().unwrap();
    assert_eq!(record_type, "MCA")
}

#[test]
fn decode_header_product() {
    let cm = CollateralManager::file_system_tree(Path::new(COLLATERAL_TREE_PATH)).unwrap();
    let data = vec![0x08, 0xa1, 0x07, 0x3e, 0x2, 0x0, 0x0, 0x0];
    let header = Header::from_slice(&data).unwrap().unwrap();

    let product = header.product(&cm).unwrap();
    assert_eq!(product, "XYZ");

    let variant = header.variant(&cm);
    assert_eq!(variant, Some("all"));

    assert_eq!(
        header.to_string(),
        "MCA - (product_id=0x7a, record_type=0x3e, revision=0x8, ..)"
    )
}

#[test]
fn decode_header_to_node() {
    let data = vec![0x08, 0xa1, 0x07, 0x3e, 0x2, 0x0, 0x0, 0x0];
    let header = Header::from_slice(&data).unwrap().unwrap();

    let node = Node::from(&header);
    assert_eq!(
        node.get_by_path("version.product_id").unwrap().kind,
        NodeType::Field { value: 0x7a }
    );
}

#[test]
fn decode_die_id_header() {
    let cm = CollateralManager::file_system_tree(Path::new(COLLATERAL_TREE_PATH)).unwrap();

    let data = fs::read("tests/samples/dummy_mca_rev2.crashlog").unwrap();
    let header = Header::from_slice(&data).unwrap().unwrap();

    let die_id = header.die_id().unwrap();
    assert_eq!(die_id, 1);

    let die = header.die(&cm).unwrap();
    assert_eq!(die, "io1");
}

#[test]
fn decode_legacy_header_type0_server() {
    let data = fs::read("tests/samples/legacy_type0_server.crashlog").unwrap();
    let header = Header::from_slice(&data).unwrap().unwrap();

    let socket_id = header.socket_id();
    assert_eq!(socket_id, 1);

    let die_id = header.die_id().unwrap();
    assert_eq!(die_id, 10);
}

#[test]
fn decode_legacy_header_type0_gpu() {
    let data = fs::read("tests/samples/legacy_type0_gpu.crashlog").unwrap();
    let header = Header::from_slice(&data).unwrap().unwrap();

    let socket_id = header.socket_id();
    assert_eq!(socket_id, 0);

    let die_id = header.die_id();
    assert_eq!(die_id, None);

    let node = Node::from(&header);
    assert_eq!(
        node.get_by_path("record_collection_completed")
            .unwrap()
            .kind,
        NodeType::Field { value: 1 }
    );
}

#[test]
fn decode_reason_project_specific() {
    let mut cm = CollateralManager::file_system_tree(Path::new(COLLATERAL_TREE_PATH)).unwrap();

    let mut data = Vec::new();

    let version: u32 = (0x3e << 24) | (0x7a << 12) | (2 << 8) | 42;
    data.extend_from_slice(&version.to_le_bytes());
    data.extend_from_slice(&6u32.to_le_bytes()); // record_size (in dwords)
    data.extend_from_slice(&0u64.to_le_bytes()); // timestamp
    data.extend_from_slice(&0u32.to_le_bytes()); // agent_version

    let reason: u32 = (0xa << 17) | (0x1 << 16) | (2 << 12) | 0b10;
    data.extend_from_slice(&reason.to_le_bytes());

    let record = Record {
        header: Header::from_slice(&data).unwrap().unwrap(),
        data,
        ..Default::default()
    };

    let root = record.decode(&mut cm);
    let reason_node = root.get_by_path("mca.hdr.reason").unwrap();
    assert_eq!(
        reason_node.kind,
        NodeType::Field {
            value: reason as u64
        }
    );

    // Generic fields are still decoded
    let os_trigger = reason_node.get("os_trigger").unwrap();
    assert_eq!(os_trigger.kind, NodeType::Field { value: 1 });

    // Project-specific fields are added
    let foo = reason_node.get("foo").unwrap();
    assert_eq!(foo.kind, NodeType::Field { value: 0xa });

    // Project-specific fields override the generic ones
    let manual_trigger = reason_node.get("manual_trigger").unwrap();
    assert_eq!(manual_trigger.kind, NodeType::Field { value: 1 });
}
