#![feature(arbitrary_self_types_pointers)]
#![allow(dead_code, unused_variables)]
use cdk_rsx_takt::{self as flow, Definition};
mod generated {
    include!("../fixtures/contract.rs");
}
mod memory {
    use cdk_rsx_collections::nyxus::NyxusData;
    pub type Request = u64;
    pub type Result = u64;
    #[repr(C, u8)]
    #[derive(Clone, NyxusData, cdk_rsx_memory_abi::Tagged)]
    #[derive(cdk_rsx_takt::Progress)]
pub enum Progress {
        Request(u64) = 0,
        Result(u64) = 1,
    }
    #[repr(u8)]
    #[derive(Clone, NyxusData, cdk_rsx_memory_abi::Tagged)]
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
    pub type Memory = flow::memory::v1::Workflow<Progress, Error>;
    use super::flow;
}
mod rules {
    use super::flow;
    #[allow(non_upper_case_globals)]
    pub const contract: flow::ParticipantContract = flow::ParticipantContract {
        id: "fixture.read",
        safety: flow::Safety::ReadOnly,
        evidence: flow::Evidence::ReadOnly,
    };
}
mod operations {
    use super::*;
    pub struct Operations;
    impl generated::Bindings for Operations {
        type OperationSend<'a> = Self;
        fn send(&self) -> Self {
            Self
        }
    }
    impl flow::RemoteOperation<memory::Progress, memory::Error> for Operations {
        const SAFETY: flow::Safety = flow::Safety::Idempotent;
        type Input = u64;
        type Output = u64;
        fn input(&self) -> flow::Port<memory::Progress, u64> {
            generated::ports::request()
        }
        fn output(&self) -> flow::Port<memory::Progress, u64> {
            generated::ports::result()
        }
        fn prepare(
            &self,
            _: &flow::Context,
            _: &u64,
        ) -> flow::RemotePreparation<u64, memory::Error> {
            flow::RemotePreparation::Reply(flow::Reply::Unknown)
        }
        fn reply(&self, _: &u64, _: &[u8], _: &flow::Context) -> flow::Reply<u64, memory::Error> {
            flow::Reply::Unknown
        }
    }
}
fn main() {
    let definition = generated::Workflow::new(operations::Operations);
    let context = flow::Context {
        key: flow::Key::default(),
        attempt: 0,
        now: 0,
        call_timeout_millis: 1000,
        next_event: None,
    };
    let _ = definition.step(0, &memory::Progress::Request(0), &context);
}
