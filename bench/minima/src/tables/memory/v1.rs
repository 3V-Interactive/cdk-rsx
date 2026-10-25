use cdk_rsx_collections::nyxus::{Box, Map, NyxusData};
use cdk_rsx_collections_minima::{
    BitmapSet, BlockedBloomFilter, FixedVec, FrozenHashMap, FrozenHashSet, FrozenPrefixSums,
    FrozenSortedMap, MinimaHll, SlotArena,
};
#[repr(C)]
#[derive(NyxusData)]
pub struct Data {
    pub(in crate::tables) arena: cdk_rsx_engine_minima::Root,
    pub(in crate::tables) values: FixedVec<u64>,
    pub(in crate::tables) slots: SlotArena<u64>,
    pub(in crate::tables) bitmap: BitmapSet,
    pub(in crate::tables) bloom: Option<Box<BlockedBloomFilter<u64>>>,
    pub(in crate::tables) hll12: MinimaHll<u64, 12>,
    pub(in crate::tables) hll14: MinimaHll<u64, 14>,
    pub(in crate::tables) hll16: MinimaHll<u64, 16>,
    pub(in crate::tables) set: Option<Box<FrozenHashSet<u64>>>,
    pub(in crate::tables) hash: Option<Box<FrozenHashMap<u64, u64>>>,
    pub(in crate::tables) sorted: Option<Box<FrozenSortedMap<u64, u64>>>,
    pub(in crate::tables) prefix: Option<Box<FrozenPrefixSums>>,
    pub(in crate::tables) native: Map<u64, u64>,
}
cdk_rsx_store::module_children! { pub struct Children {
    pub(in crate::tables) baseline: cdk_rsx_store::ChildSlot<crate::tables::baseline::memory::v1::Memory>,
} }
#[cdk_rsx_store::memory(owner = crate::tables, children = Children, dependencies = [
    if cfg!(feature = "reject-contract") { [0xf3; 32] } else { cdk_rsx_engine_minima::MINIMA_POLICY },
    cdk_rsx_collections_minima::COLLECTIONS_POLICY,
    MinimaHll::<u64,8>::CONTRACT,
    cdk_rsx_collections_minima::CountMinSketch::<u64>::CONTRACT,
    cdk_rsx_collections_minima::CuckooFilter::<u64>::CONTRACT,
    MinimaHll::<u64,12>::CONTRACT,
    MinimaHll::<u64,14>::CONTRACT,
    MinimaHll::<u64,16>::CONTRACT,
    BlockedBloomFilter::<u64>::CONTRACT,
    FixedVec::<u64>::CONTRACT,
    SlotArena::<u64>::CONTRACT,
    FrozenHashMap::<u64,u64>::CONTRACT,
    FrozenHashSet::<u64>::CONTRACT,
    FrozenSortedMap::<u64,u64>::CONTRACT,
    cdk_rsx_collections_minima::bitmap_set::BITMAP_SET_POLICY,
    cdk_rsx_collections_minima::prefix_sums::PREFIX_SUMS_POLICY,
])]
pub struct Memory;
