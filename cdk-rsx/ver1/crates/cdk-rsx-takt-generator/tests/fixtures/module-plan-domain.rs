// Only the module planner's request/action type varies between the UI cases.
// Stored stages, endpoint types, outputs and reducer errors stay identical.
macro_rules! module_plan_memory {
    ($planned:ty) => {
        pub type Planned = $planned;
        pub mod memory {
            use cdk_rsx_common::PayloadSize;

            pub type Error = u32;
            #[repr(C, u8)]
            #[derive(
                Clone,
                Debug,
                PartialEq,
                Eq,
                cdk_rsx_collections::nyxus::NyxusData,
                cdk_rsx_memory_abi::Tagged,
                cdk_rsx_takt::Progress,
            )]
            pub enum Progress {
                Request(u64) = 0,
                Result(u64) = 1,
            }
            impl PayloadSize for Progress {
                fn payload_bytes(&self) -> usize {
                    16 + match self {
                        Self::Request(value) | Self::Result(value) => value.payload_bytes(),
                    }
                }
            }
            unsafe impl cdk_rsx_takt::memory::PayloadContract for Progress {
                const CONTRACT: [u8; 32] = cdk_rsx_memory_abi::semantic_source(
                    concat!("generator-test/", module_path!(), "/Progress"),
                    &[],
                );
            }
            pub type Memory = cdk_rsx_takt::memory::v1::Workflow<Progress, Error>;
        }
    };
}

pub mod interface {
    use cdk_rsx_takt as flow;
    pub type Arguments = u64;
    pub type Response = u64;
    pub type Action = u64;
    pub struct Service;
    impl Service {
        pub const read: flow::Endpoint<Arguments, Response> =
            flow::Endpoint::new("read", flow::MethodKind::Update);
    }
}
pub mod rules {
    use cdk_rsx_takt as flow;

    pub const contract: flow::ParticipantContract = flow::ParticipantContract {
        id: "fixture.module-plan.read",
        safety: flow::Safety::ReadOnly,
        evidence: flow::Evidence::ReadOnly,
    };
    pub fn request(value: &u64) -> flow::RemotePlan<crate::Planned, u64, u32> {
        flow::RemotePlan::Call {
            canister: flow::Principal::management_canister(),
            args: *value as crate::Planned,
        }
    }
    pub fn reply(value: &u64, response: u64) -> flow::Reply<u64, u32> {
        flow::Reply::Ok(*value + response)
    }
    pub fn plan(_: &flow::Context, value: &u64) -> flow::DispatchPlan<crate::Planned, u64, u32> {
        let output = *value;
        flow::DispatchPlan::Dispatch {
            action: *value as crate::Planned,
            on_success: Box::new(move |block| output + block),
        }
    }
    // Deliberately generic: the submit function cannot accidentally enforce
    // the graph's declared ActionType on behalf of the generator.
    pub fn submit<A>(_: A) -> cdk_rsx_common::Result<Result<u64, bool>> {
        Ok(Ok(100))
    }
    pub fn dispatch_error(_: bool) -> u32 {
        1
    }
}
pub mod operations {
    pub struct Operations;
}
fn context() -> cdk_rsx_takt::Context {
    cdk_rsx_takt::Context {
        key: cdk_rsx_takt::Key::default(),
        attempt: 0,
        now: 0,
        call_timeout_millis: 1000,
        next_event: None,
    }
}
