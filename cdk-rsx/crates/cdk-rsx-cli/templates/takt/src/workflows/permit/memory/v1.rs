use cdk_rsx_engine_nyxus::NyxusData;
use cdk_rsx_memory_abi::{Tagged, semantic_source};
use cdk_rsx_takt::{
    PayloadSize, Progress,
    memory::v1::{PayloadContract, Workflow},
};

#[repr(C)]
#[derive(Clone, Copy, NyxusData)]
pub struct Application {
    pub expected_guests: u16,
    pub hours: u8,
    pub plan_submitted: bool,
}

#[repr(C)]
#[derive(Clone, Copy, NyxusData)]
pub struct Decision {
    pub requires_staffing: bool,
    pub requires_plan: bool,
}

#[repr(C, u8)]
#[derive(Clone, Copy, NyxusData, Tagged, Progress)]
pub enum Progress {
    Application(Application) = 0,
    Decision(Decision) = 1,
}

impl PayloadSize for Progress {
    fn payload_bytes(&self) -> usize {
        // Both cases contain only inline values.
        size_of::<Self>()
    }
}

// SAFETY: this file owns every retained application payload and its field meaning.
unsafe impl PayloadContract for Progress {
    const CONTRACT: [u8; 32] = semantic_source("venue/permit/v1", &[include_str!("v1.rs")]);
}

pub type Error = u32;
pub type Memory = Workflow<Progress, Error>;
