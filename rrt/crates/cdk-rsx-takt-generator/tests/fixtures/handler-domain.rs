mod memory {
    use cdk_rsx_collections::nyxus::NyxusData;
    pub type Request = u64;
    pub type Result = u64;
    #[repr(C, u8)]
    #[derive(Clone, Debug, PartialEq, Eq, NyxusData, cdk_rsx_memory_abi::Tagged)]
    #[derive(cdk_rsx_takt::Progress)]
pub enum Progress {
        Request(Request) = 0,
        Result(Result) = 1,
    }
    #[repr(u8)]
    #[derive(Clone, Debug, PartialEq, Eq, NyxusData, cdk_rsx_memory_abi::Tagged)]
    pub enum Error {
        Rejected = 0,
    }

    impl cdk_rsx_common::PayloadSize for Progress {
        fn payload_bytes(&self) -> usize {
            16 + match self {
                Self::Request(v) | Self::Result(v) => *v as usize * 0 + 8,
            }
        }
    }
    impl cdk_rsx_common::PayloadSize for Error {
        fn payload_bytes(&self) -> usize {
            16
        }
    }
    unsafe impl cdk_rsx_takt::memory::PayloadContract for Progress {
        const CONTRACT: [u8; 32] = cdk_rsx_memory_abi::semantic_source(
            concat!("generator-test/", module_path!(), "/Progress"),
            &[],
        );
    }
    unsafe impl cdk_rsx_takt::memory::PayloadContract for Error {
        const CONTRACT: [u8; 32] = cdk_rsx_memory_abi::semantic_source(
            concat!("generator-test/", module_path!(), "/Error"),
            &[],
        );
    }
    pub type Memory = cdk_rsx_takt::memory::v1::Workflow<Progress, Error>;
}
mod rules {
    use cdk_rsx_takt as flow;
    #[allow(non_upper_case_globals)]
    pub const contract: flow::ParticipantContract = flow::ParticipantContract {
        id: "fixture.read",
        safety: flow::Safety::ReadOnly,
        evidence: flow::Evidence::ReadOnly,
    };
    pub fn all(_: &super::memory::Error) -> bool {
        true
    }
}
mod operations { pub(super) use super::Operations; }
mod generated {
    include!("handler.rs");
}
