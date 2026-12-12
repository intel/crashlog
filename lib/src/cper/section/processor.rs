// Copyright (C) 2026 Intel Corporation
// SPDX-License-Identifier: MIT

//! UEFI 2.10 N.2.4.1. Generic Processor Error Section

#[cfg(not(feature = "std"))]
use alloc::{string::String, vec::Vec};
use serde::Serialize;

/// Size of the Generic Processor Error Section in bytes.
const SECTION_SIZE: usize = 192;

/// Size of the CPU Brand String field in bytes.
const CPU_BRAND_STRING_SIZE: usize = 128;

/// cbindgen:ignore
mod validation_bits {
    pub const PROCESSOR_TYPE: u64 = 1 << 0;
    pub const PROCESSOR_ISA: u64 = 1 << 1;
    pub const ERROR_TYPE: u64 = 1 << 2;
    pub const OPERATION: u64 = 1 << 3;
    pub const FLAGS: u64 = 1 << 4;
    pub const LEVEL: u64 = 1 << 5;
    pub const CPU_VERSION: u64 = 1 << 6;
    pub const CPU_BRAND_STRING: u64 = 1 << 7;
    pub const PROCESSOR_ID: u64 = 1 << 8;
    pub const TARGET_ADDRESS: u64 = 1 << 9;
    pub const REQUESTOR_ID: u64 = 1 << 10;
    pub const RESPONDER_ID: u64 = 1 << 11;
    pub const INSTRUCTION_IP: u64 = 1 << 12;
}

/// Processor Type
///
/// Values that are not defined by the specification are stored in the `Reserved` variant, so the
/// raw value is always preserved.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum ProcessorType {
    /// IA32/X64
    Ia32X64,
    /// IA64
    Ia64,
    /// ARM
    Arm,
    /// Value reserved by the specification
    Reserved(u8),
}

impl From<u8> for ProcessorType {
    fn from(value: u8) -> Self {
        match value {
            0x00 => Self::Ia32X64,
            0x01 => Self::Ia64,
            0x02 => Self::Arm,
            value => Self::Reserved(value),
        }
    }
}

impl From<ProcessorType> for u8 {
    fn from(value: ProcessorType) -> u8 {
        match value {
            ProcessorType::Ia32X64 => 0x00,
            ProcessorType::Ia64 => 0x01,
            ProcessorType::Arm => 0x02,
            ProcessorType::Reserved(value) => value,
        }
    }
}

/// Processor ISA
///
/// Values that are not defined by the specification are stored in the `Reserved` variant, so the
/// raw value is always preserved.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum ProcessorIsa {
    /// IA32
    Ia32,
    /// IA64
    Ia64,
    /// X64
    X64,
    /// ARM A32/T32
    ArmA32T32,
    /// ARM A64
    ArmA64,
    /// Value reserved by the specification
    Reserved(u8),
}

impl From<u8> for ProcessorIsa {
    fn from(value: u8) -> Self {
        match value {
            0x00 => Self::Ia32,
            0x01 => Self::Ia64,
            0x02 => Self::X64,
            0x03 => Self::ArmA32T32,
            0x04 => Self::ArmA64,
            value => Self::Reserved(value),
        }
    }
}

impl From<ProcessorIsa> for u8 {
    fn from(value: ProcessorIsa) -> u8 {
        match value {
            ProcessorIsa::Ia32 => 0x00,
            ProcessorIsa::Ia64 => 0x01,
            ProcessorIsa::X64 => 0x02,
            ProcessorIsa::ArmA32T32 => 0x03,
            ProcessorIsa::ArmA64 => 0x04,
            ProcessorIsa::Reserved(value) => value,
        }
    }
}

/// Processor Error Type
///
/// Values that are not defined by the specification are stored in the `Reserved` variant, so the
/// raw value is always preserved.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum ProcessorErrorType {
    /// Unknown
    Unknown,
    /// Cache Error
    Cache,
    /// TLB Error
    Tlb,
    /// Bus Error
    Bus,
    /// Micro-Architectural Error
    MicroArchitectural,
    /// Value reserved by the specification
    Reserved(u8),
}

impl From<u8> for ProcessorErrorType {
    fn from(value: u8) -> Self {
        match value {
            0x00 => Self::Unknown,
            0x01 => Self::Cache,
            0x02 => Self::Tlb,
            0x04 => Self::Bus,
            0x08 => Self::MicroArchitectural,
            value => Self::Reserved(value),
        }
    }
}

impl From<ProcessorErrorType> for u8 {
    fn from(value: ProcessorErrorType) -> u8 {
        match value {
            ProcessorErrorType::Unknown => 0x00,
            ProcessorErrorType::Cache => 0x01,
            ProcessorErrorType::Tlb => 0x02,
            ProcessorErrorType::Bus => 0x04,
            ProcessorErrorType::MicroArchitectural => 0x08,
            ProcessorErrorType::Reserved(value) => value,
        }
    }
}

/// Type of operation that caused the error
///
/// Values that are not defined by the specification are stored in the `Reserved` variant, so the
/// raw value is always preserved.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum ProcessorOperation {
    /// Unknown or generic
    Generic,
    /// Data Read
    DataRead,
    /// Data Write
    DataWrite,
    /// Instruction Execution
    InstructionExecution,
    /// Value reserved by the specification
    Reserved(u8),
}

impl From<u8> for ProcessorOperation {
    fn from(value: u8) -> Self {
        match value {
            0x00 => Self::Generic,
            0x01 => Self::DataRead,
            0x02 => Self::DataWrite,
            0x03 => Self::InstructionExecution,
            value => Self::Reserved(value),
        }
    }
}

impl From<ProcessorOperation> for u8 {
    fn from(value: ProcessorOperation) -> u8 {
        match value {
            ProcessorOperation::Generic => 0x00,
            ProcessorOperation::DataRead => 0x01,
            ProcessorOperation::DataWrite => 0x02,
            ProcessorOperation::InstructionExecution => 0x03,
            ProcessorOperation::Reserved(value) => value,
        }
    }
}

/// UEFI 2.10 N.2.4.1. Generic Processor Error Section
///
/// The fields controlled by the Validation Bits are set to [None] when they are not valid.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct GenericProcessorError {
    /// Processor Type
    pub processor_type: Option<ProcessorType>,
    /// Processor ISA
    pub processor_isa: Option<ProcessorIsa>,
    /// Processor Error Type
    pub error_type: Option<ProcessorErrorType>,
    /// Operation that caused the error
    pub operation: Option<ProcessorOperation>,
    /// Flags (bit 0: restartable, bit 1: precise IP, bit 2: overflow, bit 3: corrected)
    pub flags: Option<u8>,
    /// Level of the structure where the error occurred
    pub level: Option<u8>,
    /// CPU Version Info (output of CPUID EAX=1 on IA32/X64)
    pub cpu_version: Option<u64>,
    /// Processor brand string, truncated at the first null character
    pub cpu_brand_string: Option<String>,
    /// Processor ID (APIC ID on IA32/X64)
    pub processor_id: Option<u64>,
    /// Target Address associated with the error
    pub target_address: Option<u64>,
    /// Requestor Identifier
    pub requestor_id: Option<u64>,
    /// Responder Identifier
    pub responder_id: Option<u64>,
    /// Instruction Pointer when the error occurred
    pub instruction_ip: Option<u64>,
}

impl GenericProcessorError {
    /// Parses the section from a slice.
    pub fn from_slice(s: &[u8]) -> Option<Self> {
        use validation_bits::*;

        if s.len() < SECTION_SIZE {
            return None;
        }

        let validation_bits = u64::from_le_bytes(s.get(0..8)?.try_into().ok()?);
        let is_valid = |bit: u64| validation_bits & bit != 0;

        Some(Self {
            processor_type: is_valid(PROCESSOR_TYPE).then(|| ProcessorType::from(s[8])),
            processor_isa: is_valid(PROCESSOR_ISA).then(|| ProcessorIsa::from(s[9])),
            error_type: is_valid(ERROR_TYPE).then(|| ProcessorErrorType::from(s[10])),
            operation: is_valid(OPERATION).then(|| ProcessorOperation::from(s[11])),
            flags: is_valid(FLAGS).then_some(s[12]),
            level: is_valid(LEVEL).then_some(s[13]),
            cpu_version: if is_valid(CPU_VERSION) {
                Some(u64::from_le_bytes(s.get(16..24)?.try_into().ok()?))
            } else {
                None
            },
            cpu_brand_string: is_valid(CPU_BRAND_STRING).then(|| {
                let brand_string = &s[24..24 + CPU_BRAND_STRING_SIZE];
                let len = brand_string
                    .iter()
                    .position(|&c| c == 0)
                    .unwrap_or(brand_string.len());
                String::from_utf8_lossy(&brand_string[..len]).into_owned()
            }),
            processor_id: if is_valid(PROCESSOR_ID) {
                Some(u64::from_le_bytes(s.get(152..160)?.try_into().ok()?))
            } else {
                None
            },
            target_address: if is_valid(TARGET_ADDRESS) {
                Some(u64::from_le_bytes(s.get(160..168)?.try_into().ok()?))
            } else {
                None
            },
            requestor_id: if is_valid(REQUESTOR_ID) {
                Some(u64::from_le_bytes(s.get(168..176)?.try_into().ok()?))
            } else {
                None
            },
            responder_id: if is_valid(RESPONDER_ID) {
                Some(u64::from_le_bytes(s.get(176..184)?.try_into().ok()?))
            } else {
                None
            },
            instruction_ip: if is_valid(INSTRUCTION_IP) {
                Some(u64::from_le_bytes(s.get(184..192)?.try_into().ok()?))
            } else {
                None
            },
        })
    }

    /// Returns the Validation Bits matching the fields that are set.
    pub fn validation_bits(&self) -> u64 {
        use validation_bits::*;

        [
            (PROCESSOR_TYPE, self.processor_type.is_some()),
            (PROCESSOR_ISA, self.processor_isa.is_some()),
            (ERROR_TYPE, self.error_type.is_some()),
            (OPERATION, self.operation.is_some()),
            (FLAGS, self.flags.is_some()),
            (LEVEL, self.level.is_some()),
            (CPU_VERSION, self.cpu_version.is_some()),
            (CPU_BRAND_STRING, self.cpu_brand_string.is_some()),
            (PROCESSOR_ID, self.processor_id.is_some()),
            (TARGET_ADDRESS, self.target_address.is_some()),
            (REQUESTOR_ID, self.requestor_id.is_some()),
            (RESPONDER_ID, self.responder_id.is_some()),
            (INSTRUCTION_IP, self.instruction_ip.is_some()),
        ]
        .into_iter()
        .filter(|(_, is_set)| *is_set)
        .fold(0, |bits, (bit, _)| bits | bit)
    }

    /// Converts the section into a byte vector. The fields that are not set are filled with
    /// zeros.
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut bytes = Vec::with_capacity(SECTION_SIZE);
        bytes.extend_from_slice(&self.validation_bits().to_le_bytes());
        bytes.extend_from_slice(&[
            self.processor_type.map(u8::from).unwrap_or(0),
            self.processor_isa.map(u8::from).unwrap_or(0),
            self.error_type.map(u8::from).unwrap_or(0),
            self.operation.map(u8::from).unwrap_or(0),
            self.flags.unwrap_or(0),
            self.level.unwrap_or(0),
        ]);
        bytes.extend_from_slice(&[0; 2]); // Reserved
        bytes.extend_from_slice(&self.cpu_version.unwrap_or(0).to_le_bytes());

        let mut brand = [0; CPU_BRAND_STRING_SIZE];
        if let Some(ref brand_string) = self.cpu_brand_string {
            let len = brand_string.len().min(CPU_BRAND_STRING_SIZE);
            brand[..len].copy_from_slice(&brand_string.as_bytes()[..len]);
        }
        bytes.extend_from_slice(&brand);

        for field in [
            self.processor_id,
            self.target_address,
            self.requestor_id,
            self.responder_id,
            self.instruction_ip,
        ] {
            bytes.extend_from_slice(&field.unwrap_or(0).to_le_bytes());
        }
        bytes
    }

    /// Returns the size of the section in bytes.
    pub fn len(&self) -> usize {
        SECTION_SIZE
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const BRAND: &str = "Dummy";

    /// Builds a raw Generic Processor Error Section, following UEFI 2.10 N.2.4.1.
    fn raw_section(validation_bits: u64) -> Vec<u8> {
        let mut s = Vec::new();
        s.extend_from_slice(&validation_bits.to_le_bytes()); // 0: validation bits
        s.extend_from_slice(&[0x00, 0x02, 0x01, 0x02, 0x09, 0x03]); // 8: type, ISA, ..., level
        s.extend_from_slice(&[0; 2]); // 14: reserved
        s.extend_from_slice(&0x000806f8u64.to_le_bytes()); // 16: CPU version
        let mut brand = [0u8; 128];
        brand[..BRAND.len()].copy_from_slice(BRAND.as_bytes());
        s.extend_from_slice(&brand); // 24: CPU brand string
        s.extend_from_slice(&0x42u64.to_le_bytes()); // 152: processor ID
        s.extend_from_slice(&0xdead_0000u64.to_le_bytes()); // 160: target address
        s.extend_from_slice(&0x1111u64.to_le_bytes()); // 168: requestor ID
        s.extend_from_slice(&0x2222u64.to_le_bytes()); // 176: responder ID
        s.extend_from_slice(&0xffff_f800_1234_5678u64.to_le_bytes()); // 184: instruction IP
        assert_eq!(s.len(), SECTION_SIZE);
        s
    }

    #[test]
    fn from_slice() {
        let section = GenericProcessorError::from_slice(&raw_section(0x1fff)).unwrap();

        assert_eq!(
            section,
            GenericProcessorError {
                processor_type: Some(ProcessorType::Ia32X64),
                processor_isa: Some(ProcessorIsa::X64),
                error_type: Some(ProcessorErrorType::Cache),
                operation: Some(ProcessorOperation::DataWrite),
                flags: Some(0x9),
                level: Some(3),
                cpu_version: Some(0x000806f8),
                cpu_brand_string: Some(BRAND.into()),
                processor_id: Some(0x42),
                target_address: Some(0xdead_0000),
                requestor_id: Some(0x1111),
                responder_id: Some(0x2222),
                instruction_ip: Some(0xffff_f800_1234_5678),
            }
        );
        assert_eq!(section.validation_bits(), 0x1fff);
    }

    #[test]
    fn to_bytes_round_trip() {
        let raw = raw_section(0x1fff);
        let section = GenericProcessorError::from_slice(&raw).unwrap();
        assert_eq!(section.to_bytes(), raw);
        assert_eq!(section.len(), SECTION_SIZE);
    }

    #[test]
    fn validation_bits() {
        // Reserved validation bits are ignored
        let raw = raw_section(
            validation_bits::PROCESSOR_ID | validation_bits::INSTRUCTION_IP | (1 << 63),
        );
        let section = GenericProcessorError::from_slice(&raw).unwrap();

        assert_eq!(
            section,
            GenericProcessorError {
                processor_id: Some(0x42),
                instruction_ip: Some(0xffff_f800_1234_5678),
                ..GenericProcessorError::default()
            }
        );
        assert_eq!(
            section.validation_bits(),
            validation_bits::PROCESSOR_ID | validation_bits::INSTRUCTION_IP
        );
    }
}
