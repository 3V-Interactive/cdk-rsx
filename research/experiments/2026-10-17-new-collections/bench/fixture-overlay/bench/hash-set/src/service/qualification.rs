//! Test-only IC rollback and boundary probes; ordinary benchmark artifacts omit
//! this module. Raw query mutation deliberately bypasses the normal query guard.
use super::{BenchView, Mem};
use cdk_rsx_store::binding::MutAccess;
use cdk_rsx_store::{Result, StoreWrite};
use map_bench_protocol::api::{Output, checksum_step};

fn mutate(tx: &mut impl StoreWrite, saved: &Mem::Memory, seed: u64) -> Result<Output> {
    let base = (1u64 << 60).wrapping_add(seed.wrapping_mul(64));
    let mut output = Output::default();
    for key in base..base + 32 {
        saved.data.insert(tx, key)?;
        assert!(saved.data.contains(tx, &key)?);
        output.values.push(Some(key));
        output.visited += 1;
        output.checksum = checksum_step(output.checksum, key);
    }
    Ok(output)
}
impl<A: MutAccess> BenchView<'_, A>
where
    A::Reader: Sized,
    A::Writer: Sized,
{
    pub fn qualification_mutate(&self, seed: u64) -> Result<Output> {
        let saved = self.memory.get()?;
        self.memory.create(|tx| mutate(tx, &saved, seed))
    }
    pub fn qualification_boundaries(&self) -> Result<Vec<u64>> {
        self.memory.create(boundaries)
    }
}
#[cdk_rsx::update]
fn qualification_mutate(seed: u64) -> Output {
    crate::root::with(|app| app.qualification_mutate(seed))
}
#[cdk_rsx::update]
fn qualification_boundaries() -> Vec<u64> {
    crate::root::with(|app| app.qualification_boundaries())
}
fn mutate_raw<M: cdk_rsx_store::Memory>(
    store: &mut cdk_rsx_store::Store<M>,
    seed: u64,
) -> Result<Output> {
    let root = cdk_rsx_store::module::Module::<crate::root::memory::current::Memory>::open(store)?;
    root.update(store, |tx, saved| {
        saved
            .bench
            .inner
            .update(tx, |tx, saved| mutate(tx, saved, seed))
    })
}
#[cdk_rsx::query]
fn qualification_query_discard(seed: u64) -> Output {
    // Negative fixture: the SDK owns checkout/discard, but ordinary application
    // code must use root::read and cannot acquire a mutable query capability.
    cdk_rsx::with_store(|store| cdk_rsx::checked(mutate_raw(store, seed)))
}
#[cdk_rsx::update]
fn qualification_trap(seed: u64) {
    cdk_rsx::with_store(|store| {
        let _ = cdk_rsx::checked(mutate_raw(store, seed));
        cdk_rsx::api::trap("intentional collection qualification trap")
    });
}

#[derive(Clone, Copy, PartialEq, Eq, cdk_rsx_store::Persistent)]
struct CollisionKey {
    value: u64,
}
impl cdk_rsx_collections::hashing::StableHash for CollisionKey {
    const HASH_SCHEMA: u64 = 0x5155_414c_434f_4c31;
    fn stable_hash(&self) -> Result<u64> {
        Ok(7)
    }
}
fn boundaries(tx: &mut impl StoreWrite) -> Result<Vec<u64>> {
    let data = cdk_rsx_collections::HashSet::<CollisionKey>::new(tx)?;
    for value in 0..64 {
        assert!(data.insert(tx, CollisionKey { value })?);
    }
    for value in 0..64 {
        assert!(data.contains(tx, &CollisionKey { value })?);
    }
    for value in (0..64).step_by(2) {
        assert!(data.remove(tx, &CollisionKey { value })?);
    }
    for value in 0..64 {
        assert_eq!(data.contains(tx, &CollisionKey { value })?, value % 2 == 1);
    }
    assert_eq!(data.len(tx)?, 32);
    let mut cursor = data.cursor(tx)?;
    let mut seen = 0;
    while let Some(key) = cursor.next(tx)? {
        assert_eq!(key.value % 2, 1);
        seen += 1;
    }
    assert_eq!(seen, 32);
    data.dispose(tx)?;
    Ok(vec![64, 32, seen])
}
