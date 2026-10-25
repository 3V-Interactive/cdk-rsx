use cdk_rsx_collections::nyxus::NyxusData;
use cdk_rsx_collections_minima::*;
#[repr(C)]
#[derive(NyxusData)]
pub struct Data {
    pub(in crate::lab) root: Root,
    pub(in crate::lab) marker: FixedVec<u64>,
    pub(in crate::lab) calls: u64,
    pub(in crate::lab) last_checksum: u64,
}
#[cdk_rsx_store::memory(owner=crate::lab, dependencies=[
    MINIMA_POLICY,COLLECTIONS_POLICY,
    FixedVec::<u64>::CONTRACT,SlotArena::<u64>::CONTRACT,
    bitmap_set::BITMAP_SET_POLICY,FrozenHashMap::<u64,u64>::CONTRACT,
    FrozenHashSet::<u64>::CONTRACT,FrozenSortedMap::<u64,u64>::CONTRACT,
    prefix_sums::PREFIX_SUMS_POLICY,BlockedBloomFilter::<u64>::CONTRACT,
    MinimaHll::<u64,12>::CONTRACT,CountMinSketch::<u64>::CONTRACT,
    BlockedCountingBloom::<u64>::CONTRACT,CuckooFilter::<u64>::CONTRACT,
    FrozenBinaryFuse::<u64>::CONTRACT,FrozenRibbon::<u64,8>::CONTRACT,
    RatelessEncoder::CONTRACT,RatelessDecoder::CONTRACT,MementoFilter::CONTRACT,
    SetSketch::<u64,128>::CONTRACT,BreadcrumbFilter::<u64>::CONTRACT,
    QSketch::<u64,128,crate::lab::UnitWeight>::CONTRACT,
    OmniSketch::<u64,u64,1,2,8,32>::CONTRACT,DDSketch::<2048>::CONTRACT,
    ExaLogLog::<u64,8>::CONTRACT,FrozenZor::<u64>::CONTRACT,
    AerisFilter::CONTRACT,ExternalGraphSketch::CONTRACT,FrozenPhobic::<u64>::CONTRACT,
    crate::lab::MEMENTO.contract(),crate::lab::AERIS.contract(),
    crate::lab::AERIS_PROBE.contract(),crate::lab::BREADCRUMB.contract(),
    crate::lab::LAB_POLICY,
])]
pub struct Memory;
