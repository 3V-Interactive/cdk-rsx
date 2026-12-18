use cdk_rsx_collections::nyxus::NyxusData;
use cdk_rsx_takt::{PayloadContract, PayloadSize};

pub type Receipt = cdk_rsx_collections::nyxus::Vec<u8>;

#[repr(C, u8)]
#[derive(Clone, NyxusData, cdk_rsx_memory_abi::Tagged, cdk_rsx_takt::Progress)]
pub enum Progress {
    Value(u64) = 0,
    Receipt(Receipt) = 1,
}

impl Progress {
    pub fn value(&self) -> u64 {
        match self {
            Self::Value(value) => *value,
            Self::Receipt(_) => panic!("a receipt cannot be the workflow input"),
        }
    }
}

impl std::fmt::Debug for Progress {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Value(value) => std::fmt::Debug::fmt(value, f),
            Self::Receipt(bytes) => write!(f, "receipt of {} bytes", bytes.len()),
        }
    }
}

impl PayloadSize for Progress {
    fn payload_bytes(&self) -> usize {
        match self {
            Self::Value(value) => value.payload_bytes(),
            Self::Receipt(bytes) => 16usize.saturating_add(bytes.len()),
        }
    }
}

unsafe impl PayloadContract for Progress {
    const CONTRACT: [u8; 32] =
        cdk_rsx_memory_abi::semantic_source("pending-local/progress/v1", &[include_str!("v1.rs")]);
}

pub type Error = u32;
pub type Memory = cdk_rsx_takt::memory::v1::Workflow<Progress, Error>;
