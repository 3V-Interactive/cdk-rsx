pub mod v1;
use cdk_rsx_collections_minima::{BlockedCountingBloom, CountMinSketch, CuckooFilter, Storage};
use cdk_rsx_store::{Detached, Result, Scope};
pub use v1 as current;
pub(crate) fn new<'s>(
    scope: &Scope<'s>,
    storage: &mut dyn Storage,
) -> Result<Detached<'s, current::Memory>> {
    let data = current::Data {
        frequency: CountMinSketch::new(storage, 0).expect("frequency owner"),
        source: CountMinSketch::new(storage, 0).expect("source frequency owner"),
        counting: BlockedCountingBloom::new(storage, 4096, 0).expect("counting owner"),
        cuckoo: CuckooFilter::new(storage, 32768, 0).expect("cuckoo owner"),
        fuse: None,
        exact: None,
        bloom: None,
        bloom_tight: None,
        seeded: 0,
        counting_end: 0,
        cuckoo_end: 0,
    };
    scope.create(&current::KEY, data)
}
