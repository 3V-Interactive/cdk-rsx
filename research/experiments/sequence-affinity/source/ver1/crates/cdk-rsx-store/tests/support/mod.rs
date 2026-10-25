//! Test host only: simulate the IC's whole-execution snapshot and trap boundary.
#![allow(dead_code)]
use cdk_rsx_store::{Error, HybridMemory, Memory, OwnerId, Result, Store, VecMemory};

pub trait SnapshotMemory: Memory {
    type Snapshot;
    fn checkpoint(&self) -> Self::Snapshot;
    fn restore(&self, saved: Self::Snapshot) -> Self;
}
impl SnapshotMemory for VecMemory {
    type Snapshot = Self;
    fn checkpoint(&self) -> Self {
        self.clone()
    }
    fn restore(&self, saved: Self) -> Self {
        saved
    }
}
impl<R: SnapshotMemory, S: SnapshotMemory> SnapshotMemory for HybridMemory<R, S> {
    type Snapshot = (R::Snapshot, S::Snapshot);
    fn checkpoint(&self) -> Self::Snapshot {
        (self.retained().checkpoint(), self.stable().checkpoint())
    }
    fn restore(&self, saved: Self::Snapshot) -> Self {
        Self::new(
            self.retained().restore(saved.0),
            self.stable().restore(saved.1),
        )
    }
}
/// Ordinary Err replies commit. Only a trap/panic restores the host snapshot.
pub fn call<M: SnapshotMemory, T>(
    store: &mut Store<M>,
    body: impl FnOnce(&mut Store<M>) -> Result<T>,
) -> Result<T> {
    let saved = store.memory().checkpoint();
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| body(store))) {
        Ok(result) => result,
        Err(payload) => {
            let restored = store.memory().restore(saved);
            *store = Store::open(restored).expect("valid pre-message image");
            match payload.downcast::<Error>() {
                Ok(error) => Err(*error),
                Err(payload) => std::panic::resume_unwind(payload),
            }
        }
    }
}
/// Convenience for tests whose simulated message consists of one write scope.
pub fn write<M: SnapshotMemory, T>(
    store: &mut Store<M>,
    owner: OwnerId,
    body: impl FnOnce(&mut cdk_rsx_store::storage::Write<'_, M>) -> Result<T>,
) -> Result<T> {
    call(store, |store| store.write(owner, body))
}
