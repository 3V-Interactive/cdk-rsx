//! Complete persisted contract for the bounded tracing lifecycle experiment.
use cdk_rsx_store::{MemoryContract, Persistent, Result, Storage, StoreWrite, module::ModuleRef};
use tracing_arena_experiment::durable::ArenaHandle;
#[derive(Persistent, MemoryContract)]
pub(in crate::lab) struct State {
    pub heap: ArenaHandle,
    // Weak diagnostic local words: head, second/dead, shared/target, replacement.
    // They never pin objects and are interpreted only under this same heap.
    pub captured: [u64; 4],
    pub scenario: u8,
    pub marker: u64,
}
#[derive(Clone, Copy, Persistent)]
#[persistent(transparent)]
pub struct MemoryHandle {
    pub(in crate::lab) inner: ModuleRef<State>,
}
pub fn new(w: &mut impl StoreWrite) -> Result<MemoryHandle> {
    Ok(MemoryHandle {
        inner: ModuleRef::new_in(w, Storage::Retained, |w| {
            Ok(State {
                heap: ArenaHandle::new(w)?,
                captured: [0; 4],
                scenario: 0,
                marker: 0,
            })
        })?,
    })
}
