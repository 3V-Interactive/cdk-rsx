use ic_stable_structures::memory_manager::{MemoryId, MemoryManager, VirtualMemory};
type Backing = VirtualMemory<ic_stable_structures::DefaultMemoryImpl>;
thread_local! {
    static MANAGER: MemoryManager<ic_stable_structures::DefaultMemoryImpl> =
        MemoryManager::init(ic_stable_structures::DefaultMemoryImpl::default());
}
fn memory() -> Backing {
    MANAGER.with(|m| m.get(MemoryId::new(0)))
}
include!("../../common/endpoints.rs");
