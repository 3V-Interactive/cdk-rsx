use cdk_rsx_collections::nyxus::{Box, NyxusData};
use cdk_rsx_collections_minima::{
    BlockedBloomFilter, BlockedCountingBloom, CountMinSketch, CuckooFilter, FrozenBinaryFuse,
    FrozenHashSet,
};
#[repr(C)]
#[derive(NyxusData)]
pub struct Data {
    pub(in crate::sketches) frequency: CountMinSketch<u64>,
    pub(in crate::sketches) source: CountMinSketch<u64>,
    pub(in crate::sketches) counting: BlockedCountingBloom<u64>,
    pub(in crate::sketches) cuckoo: CuckooFilter<u64>,
    pub(in crate::sketches) fuse: Option<Box<FrozenBinaryFuse<u64>>>,
    pub(in crate::sketches) exact: Option<Box<FrozenHashSet<u64>>>,
    pub(in crate::sketches) bloom: Option<Box<BlockedBloomFilter<u64>>>,
    pub(in crate::sketches) bloom_tight: Option<Box<BlockedBloomFilter<u64>>>,
    pub(in crate::sketches) seeded: u64,
    pub(in crate::sketches) counting_end: u64,
    pub(in crate::sketches) cuckoo_end: u64,
}
#[cdk_rsx_store::memory(owner = crate::sketches, dependencies = [
    cdk_rsx_engine_minima::MINIMA_POLICY,
    cdk_rsx_collections_minima::COLLECTIONS_POLICY,
    CountMinSketch::<u64>::CONTRACT, BlockedCountingBloom::<u64>::CONTRACT,
    CuckooFilter::<u64>::CONTRACT, FrozenBinaryFuse::<u64>::CONTRACT,
    FrozenHashSet::<u64>::CONTRACT, BlockedBloomFilter::<u64>::CONTRACT,
])]
pub struct Memory;
