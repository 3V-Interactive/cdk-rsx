use cdk_rsx_collections::nyxus::NyxusData;
use cdk_rsx_takt::{PayloadContract, PayloadSize};

#[repr(C, u8)]
#[derive(Clone, NyxusData, cdk_rsx_memory_abi::Tagged, cdk_rsx_takt::Progress)]
pub enum Progress {
    Value(u64) = 0,
}

impl Progress {
    pub fn value(&self) -> u64 {
        let Self::Value(value) = self;
        *value
    }
}

impl std::fmt::Debug for Progress {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Debug::fmt(&self.value(), f)
    }
}

impl PayloadSize for Progress {
    fn payload_bytes(&self) -> usize {
        self.value().payload_bytes()
    }
}

unsafe impl PayloadContract for Progress {
    const CONTRACT: [u8; 32] = cdk_rsx_memory_abi::semantic_source(
        "pending-local/progress/v1",
        &[include_str!("v1.rs")],
    );
}

pub type Error = u32;
pub type Memory = cdk_rsx_takt::memory::v1::Workflow<Progress, Error>;
