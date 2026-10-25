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
        saved.data.put(tx, key, key)?;
        assert_eq!(saved.data.get(tx, &key)?, Some(key));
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
    use cdk_rsx_collections::{HashMap, blob::BlobBuilder};
    use cdk_rsx_store::codec::BoundedBytes;
    // Growth exceeds the shared private-slot ceiling. The exact payload must
    // survive growing and shrinking regardless of allocation reuse policy.
    let payloads = HashMap::<u64, BoundedBytes<4080>>::new(tx)?;
    payloads.put(tx, 1, BoundedBytes::try_from(vec![7; 32])?)?;
    payloads.put(tx, 1, BoundedBytes::try_from(vec![11; 4080])?)?;
    assert_eq!(payloads.get(tx, &1)?.unwrap().as_ref(), &[11; 4080]);
    payloads.put(tx, 1, BoundedBytes::try_from(vec![3; 17])?)?;
    assert_eq!(payloads.get(tx, &1)?.unwrap().as_ref(), &[3; 17]);
    let blobs = HashMap::<u64, cdk_rsx_collections::blob::Blob>::new(tx)?;
    let builder = BlobBuilder::create(tx, 64)?;
    builder.append(tx, &[19; 64])?;
    builder.append(tx, &[19; 64])?;
    let blob = builder.finish(tx)?;
    blobs.put(tx, 1, blob)?;
    blobs.put(tx, 2, blob)?;
    assert!(blobs.remove(tx, &1)?);
    let survivor = blobs.get(tx, &2)?.unwrap();
    assert_eq!(survivor.len(tx)?, 128);
    let mut bytes = [0; 128];
    assert_eq!(survivor.read_range(tx, 0, &mut bytes)?, 128);
    assert_eq!(bytes, [19; 128]);
    assert!(blobs.remove(tx, &2)?);
    blobs.dispose(tx)?;
    payloads.dispose(tx)?;
    Ok(vec![4080, 17, 128, 1])
}
