use cdk_rsx_store::{ChildSlot, MemoryKey, ModuleMemory};
pub struct Memory;
cdk_rsx_store::module_children! {
    pub struct Children {
        pub(crate) observer: ChildSlot<crate::memory::v1::Memory>,
        pub(crate) reactor_runtime: ChildSlot<cdk_rsx_reactor::memory::RuntimeMemory>,
        pub(crate) reactor: ChildSlot<cdk_rsx_reactor::memory::ReactorMemory>,
        pub(crate) takt_runtime: ChildSlot<cdk_rsx_takt::memory::v1::RuntimeMemory>,
        pub(crate) workflow: ChildSlot<cdk_rsx_takt::memory::v1::Workflow<u64,u32>>,
    }
}
pub(crate) const KEY: MemoryKey<Memory> = unsafe { MemoryKey::new() };
pub const ABI: cdk_rsx_memory_abi::Physical =
    cdk_rsx_memory_abi::physical::<cdk_rsx_store::PhysicalModule<Memory>>();
unsafe impl ModuleMemory for Memory {
    type Data = ();
    type Children = Children;
    const CONTRACT: [u8; 32] = cdk_rsx_memory_abi::semantic_contract(
        "pending-local/root/v1",
        &[include_str!("v1.rs")],
        &[
            crate::memory::v1::Memory::CONTRACT,
            cdk_rsx_reactor::memory::RuntimeMemory::CONTRACT,
            cdk_rsx_reactor::memory::ReactorMemory::CONTRACT,
            cdk_rsx_takt::memory::v1::RuntimeMemory::CONTRACT,
            <cdk_rsx_takt::memory::v1::Workflow<u64, u32>>::CONTRACT,
            crate::flow::CONTRACT,
        ],
    );
    fn physical_contract() -> [u8; 32] {
        ABI.digest()
    }
}
