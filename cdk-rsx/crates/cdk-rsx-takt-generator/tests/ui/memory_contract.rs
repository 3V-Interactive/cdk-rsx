#![feature(arbitrary_self_types_pointers)]
#![allow(dead_code, unused_variables)]
include!("../fixtures/domain.rs");
fixture_memory!(@with_memory u64; cdk_rsx_takt::memory::v1::Workflow<u64,u32>;);
mod generated {
    include!("../fixtures/controls.rs");
}
fn main() {}
