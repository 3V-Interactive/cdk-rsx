// Handwritten memory remains authoritative while JSON selects stage names.
macro_rules! reused_memory {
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

pub mod rules {}
pub mod operations {
    pub struct Operations;

    impl crate::generated::Bindings for Operations {
        fn run(
            &self,
            _context: &cdk_rsx_takt::Context,
            value: &u64,
        ) -> cdk_rsx_takt::Known<crate::memory::ResultType, u32> {
            cdk_rsx_takt::Known::Ok((*value + 1) as crate::memory::ResultType)
        }
    }
}

mod generated {
    include!("reused.rs");
}
