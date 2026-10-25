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
        saved.data.put(tx, &key.to_be_bytes(), key)?;
        assert_eq!(saved.data.get(tx, &key.to_be_bytes())?, Some(key));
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

fn boundaries(tx: &mut impl StoreWrite) -> Result<Vec<u64>> {
    use std::ops::Bound;
    let data = cdk_rsx_collections::RadixMap::<u64, 4096>::new(tx)?;
    // Longest first keeps setup shallow while producing the worst uncompressed
    // terminal-prefix ladder: every byte prefix is itself a stored key.
    let mut key = vec![b'a'; 4096];
    for length in (0..=4096).rev() {
        key.truncate(length);
        data.put(tx, &key, length as u64)?;
    }
    assert_eq!(data.len(tx)?, 4097);
    let longest = vec![b'a'; 4096];
    assert_eq!(data.longest_prefix(tx, &longest)?.unwrap().1, 4096);
    let mut cursor = data.cursor(tx, Bound::Unbounded, Bound::Unbounded)?;
    let mut count = 0;
    while let Some((key, value)) = cursor.next(tx)? {
        assert_eq!(key.len() as u64, value);
        assert_eq!(value, count);
        count += 1;
    }
    assert_eq!(count, 4097);
    assert!(data.remove(tx, &longest)?);
    assert_eq!(data.longest_prefix(tx, &longest)?.unwrap().1, 4095);
    assert_eq!(data.len(tx)?, 4096);
    data.dispose(tx)?;
    Ok(vec![4097, 4096, 4095, 4096])
}
