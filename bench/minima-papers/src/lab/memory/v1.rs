use cdk_rsx_collections::nyxus::{Box, NyxusData};
use cdk_rsx_collections_minima::{
    DDSketch, ExternalGraphSketch, FrozenPhobic, FrozenRibbon, MementoConfig, MementoFilter,
    QSketch, RatelessDecoder, RatelessEncoder, Root, SetSketch,
};
use cdk_rsx_collections_minima::{
    aeris::{AerisConfig, AerisFilter},
    breadcrumb::{BreadcrumbConfig, BreadcrumbFilter},
    exaloglog::ExaLogLog,
    omni_sketch::OmniSketch,
    zor::FrozenZor,
};

pub(in crate::lab) const MEMENTO: MementoConfig = MementoConfig {
    quotient_bits: 12,
    fingerprint_bits: 16,
    max_range_len: 16,
    max_keys: 4096,
    max_shift_slots: 4096,
    seed: 71,
};
pub(in crate::lab) const BREADCRUMB: BreadcrumbConfig = BreadcrumbConfig {
    primary_buckets: 256,
    seed: 83,
};

pub(in crate::lab) const AERIS: AerisConfig = AerisConfig {
    quotient_bits: 12,
    remainder_bits: 8,
    max_range_len: 16,
    max_keys: 4096,
    max_shift_slots: 4096,
    max_fingerprint_bits: 128,
    seed: 99,
};
pub(in crate::lab) const AERIS_PROBE: AerisConfig = AerisConfig {
    quotient_bits: 8,
    remainder_bits: 2,
    max_range_len: 16,
    max_keys: 2048,
    max_shift_slots: 256,
    max_fingerprint_bits: 128,
    seed: 99,
};
pub struct FixedWeight;
impl cdk_rsx_collections_minima::ImmutableWeight<u64> for FixedWeight {
    const CONTRACT: [u8; 32] = cdk_rsx_engine_minima::contract(
        "PaperLabFixedWeight/key-mod7-plus1/v1",
        &[include_str!("v1.rs")],
        &[],
    );
    fn weight(key: &u64) -> f64 {
        (key % 7 + 1) as f64
    }
}

#[repr(C)]
#[derive(NyxusData, Default)]
pub(in crate::lab) struct SavedSymbol {
    pub version: u64,
    pub seed: u64,
    pub index: u32,
    pub source_items: u32,
    pub xor: u64,
    pub checksum: u64,
    pub count: i64,
}
#[repr(C)]
#[derive(NyxusData)]
pub struct Data {
    pub(in crate::lab) root: Root,
    pub(in crate::lab) ribbon: Option<Box<FrozenRibbon<u64, 8>>>,
    pub(in crate::lab) phobic: Option<Box<FrozenPhobic<u64>>>,
    pub(in crate::lab) zor: Option<Box<FrozenZor<u64>>>,
    pub(in crate::lab) memento: MementoFilter,
    pub(in crate::lab) breadcrumb: BreadcrumbFilter<u64>,
    pub(in crate::lab) set: SetSketch<u64>,
    pub(in crate::lab) set_other: SetSketch<u64>,
    pub(in crate::lab) qsketch: QSketch<u64, 1024, FixedWeight>,
    pub(in crate::lab) dd: DDSketch,
    pub(in crate::lab) omni: OmniSketch<u64, u64, 3, 3, 8, 64>,
    pub(in crate::lab) aeris: AerisFilter,
    pub(in crate::lab) aeris_probe: AerisFilter,
    pub(in crate::lab) probe_keys: [u64; 2],
    pub(in crate::lab) probe_query: u64,
    pub(in crate::lab) probe_ready: bool,
    pub(in crate::lab) probe_refined: bool,
    pub(in crate::lab) exa: ExaLogLog<u64, 8>,
    pub(in crate::lab) graph: ExternalGraphSketch,
    pub(in crate::lab) source: Option<Box<RatelessEncoder>>,
    pub(in crate::lab) target: Option<Box<RatelessEncoder>>,
    pub(in crate::lab) decoder: Option<Box<RatelessDecoder>>,
    pub(in crate::lab) saved_source: SavedSymbol,
    pub(in crate::lab) source_ready: bool,
    pub(in crate::lab) seeded: u32,
    pub(in crate::lab) frozen: bool,
    pub(in crate::lab) extra_live: bool,
    pub(in crate::lab) static_epoch: u64,
}
#[cdk_rsx_store::memory(owner = crate::lab, dependencies = [
    cdk_rsx_engine_minima::MINIMA_POLICY,
    cdk_rsx_collections_minima::COLLECTIONS_POLICY,
    FrozenRibbon::<u64,8>::CONTRACT, FrozenPhobic::<u64>::CONTRACT, FrozenZor::<u64>::CONTRACT,
    MementoFilter::CONTRACT, MEMENTO.contract(), BreadcrumbFilter::<u64>::CONTRACT, BREADCRUMB.contract(),
    SetSketch::<u64>::CONTRACT, QSketch::<u64,1024,FixedWeight>::CONTRACT,
    DDSketch::<2048>::CONTRACT, ExaLogLog::<u64,8>::CONTRACT,
    RatelessEncoder::CONTRACT, RatelessDecoder::CONTRACT, ExternalGraphSketch::CONTRACT,
    cdk_rsx_collections_minima::ribbon::RIBBON_POLICY, cdk_rsx_collections_minima::phobic::PHOBIC_POLICY,
    cdk_rsx_collections_minima::zor::ZOR_POLICY, cdk_rsx_collections_minima::memento::MEMENTO_POLICY,
    cdk_rsx_collections_minima::breadcrumb::BREADCRUMB_POLICY,
    cdk_rsx_collections_minima::rateless_iblt::RATELESS_IBLT_POLICY,
    cdk_rsx_collections_minima::graph_sketch::GRAPH_SKETCH_POLICY,
    OmniSketch::<u64,u64,3,3,8,64>::CONTRACT,
    AerisFilter::CONTRACT,AERIS.contract(),AERIS_PROBE.contract(),
    cdk_rsx_collections_minima::aeris::AERIS_POLICY,
    crate::lab::LAB_POLICY,
])]
pub struct Memory;
