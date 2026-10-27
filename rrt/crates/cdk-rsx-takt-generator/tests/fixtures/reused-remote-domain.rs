// Both handler calls return u64. Only the second declared Output stage varies.
macro_rules! reused_remote_memory {
    ($result:ty) => {
        pub mod memory {
            use cdk_rsx_collections::nyxus::NyxusData;
            use cdk_rsx_common::PayloadSize;

            pub type ResultType = $result;
            pub type Error = u32;

            #[repr(C, u8)]
            #[derive(
                Clone,
                Debug,
                PartialEq,
                Eq,
                NyxusData,
                cdk_rsx_memory_abi::Tagged,
                cdk_rsx_takt::Progress,
            )]
            pub enum Progress {
                Request(u64) = 0,
                Result(ResultType) = 1,
            }

            impl PayloadSize for Progress {
                fn payload_bytes(&self) -> usize {
                    16 + match self {
                        Self::Request(value) => value.payload_bytes(),
                        Self::Result(value) => value.payload_bytes(),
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

pub mod rules {
    use cdk_rsx_takt as flow;

    #[allow(non_upper_case_globals)]
    pub const contract: flow::ParticipantContract = flow::ParticipantContract {
        id: "fixture.reused_remote.read",
        safety: flow::Safety::ReadOnly,
        evidence: flow::Evidence::ReadOnly,
    };
}
pub mod operations {
    pub struct Operations;

    impl crate::generated::Bindings for Operations {
        fn send(
            &self,
            _context: cdk_rsx_takt::Context,
            value: u64,
        ) -> impl std::future::Future<Output = cdk_rsx_takt::Reply<u64, u32>> + 'static {
            async move { cdk_rsx_takt::Reply::Resolved(cdk_rsx_takt::Known::Ok(value + 1)) }
        }
    }
}

mod generated {
    include!("reused-remote.rs");
}
