//! Closed admission runs after fresh static replay and before any retained pointer.
use cdk_rsx_memory_abi::{Physical, catalog_digest, physical, physical_type};
use cdk_rsx_store::{ModuleMemory, PhysicalModule};
const DIRECTORY: Physical = physical::<cdk_rsx_store::PhysicalDirectory>();
const HEAP: Physical = physical_type(cdk_rsx_engine_nyxus::allocator_layout_types()[0]);
const SLAB: Physical = physical_type(cdk_rsx_engine_nyxus::allocator_layout_types()[1]);
const PAGE: Physical = physical_type(cdk_rsx_engine_nyxus::allocator_layout_types()[2]);
const FREE: Physical = physical_type(cdk_rsx_engine_nyxus::allocator_layout_types()[3]);
const RR: Physical = physical::<PhysicalModule<cdk_rsx_reactor::memory::RuntimeMemory>>();
const REACTOR: Physical = physical::<PhysicalModule<cdk_rsx_reactor::memory::ReactorMemory>>();
const TR: Physical = physical::<PhysicalModule<cdk_rsx_takt::memory::v1::RuntimeMemory>>();
const WORKFLOW: Physical =
    physical::<PhysicalModule<cdk_rsx_takt::memory::v1::Workflow<u64, u32>>>();

fn target() -> [u8; 32] {
    catalog_digest(
        &[
            &DIRECTORY,
            &HEAP,
            &SLAB,
            &PAGE,
            &FREE,
            &crate::root::memory::current::ABI,
            &crate::memory::current::ABI,
            &RR,
            &REACTOR,
            &TR,
            &WORKFLOW,
        ],
        &[
            crate::root::memory::current::Memory::CONTRACT,
            crate::memory::current::Memory::CONTRACT,
            cdk_rsx_reactor::memory::RuntimeMemory::CONTRACT,
            cdk_rsx_reactor::memory::ReactorMemory::CONTRACT,
            cdk_rsx_takt::memory::v1::RuntimeMemory::CONTRACT,
            <cdk_rsx_takt::memory::v1::Workflow<u64, u32>>::CONTRACT,
        ],
        &[
            cdk_rsx_engine_nyxus::ALLOCATOR_POLICY,
            cdk_rsx_collections::COLLECTIONS_POLICY,
            cdk_rsx_store::MODULE_POLICY,
        ],
    )
}
thread_local! { static ADMITTED:std::cell::Cell<bool>=const{std::cell::Cell::new(false)}; }
#[unsafe(export_name = "__cdk_rsx_memory_abi_admit")]
pub extern "C" fn admit(upgrade: i32) -> i32 {
    let accepted = upgrade == 0 || unsafe { cdk_rsx_memory_abi::read_saved_digest() } == target();
    ADMITTED.set(accepted);
    i32::from(accepted)
}
pub fn publish() {
    assert!(ADMITTED.get());
    unsafe { cdk_rsx_memory_abi::write_saved_digest(target()) };
}
