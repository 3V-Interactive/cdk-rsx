//! Specialized fixed-width collections over Minima's block authority.
pub use cdk_rsx_engine_minima::*;
/// Exact compile-time package and policy-implementation source closure.
pub const COLLECTIONS_POLICY: [u8; 32] = cdk_rsx_source_policy::package_source_policy!();

pub mod bitmap_set;
pub mod frozen_hash;
pub mod frozen_sorted;
pub mod prefix_sums;
pub use bitmap_set::BitmapSet;
pub use frozen_hash::{FrozenHashMap, FrozenHashSet, HashBuildConfig, HashBuildStats};
pub use frozen_sorted::{FrozenSortedMap, SortedBuildConfig};
pub use prefix_sums::FrozenPrefixSums;

mod indexed;
pub use indexed::FixedVec;
mod slot_arena;
pub use slot_arena::{SlotArena, SlotId};

mod hash;

pub mod bloom_filter;
pub use bloom_filter::{BlockedBloomFilter, BloomProbe};

pub mod hll;
pub use hll::{HllBatchStats, HllEstimate, HllEstimateStatus, HllMergeStats, MinimaHll};

pub mod count_min;
pub use count_min::{
    CountMinBatchEntry, CountMinBatchStats, CountMinMergeStats, CountMinQueryEntry, CountMinSketch,
};
pub mod counting_bloom;
pub use counting_bloom::{
    BlockedCountingBloom, CountingBloomBatchScratch, CountingBloomBatchStats,
};
pub mod cuckoo_filter;
pub use cuckoo_filter::{CuckooFilter, CuckooInsert};

pub mod binary_fuse;
pub use binary_fuse::{
    BinaryFuseBuildConfig, BinaryFuseBuildError, BinaryFuseBuildStats, BinaryFuseQueryStats,
    FrozenBinaryFuse,
};

pub mod ribbon;
pub use ribbon::{FrozenRibbon, RibbonBuildConfig, RibbonBuildError, RibbonBuildStats};

pub mod ddsketch;
pub use ddsketch::{DDSketch, DDSketchConfig};

pub mod rateless_iblt;
pub use rateless_iblt::{
    CodedSymbol, DecodeConfig, DecodeProgress, DecodeStatus, EncodeProgress, RatelessDecoder,
    RatelessEncoder, RatelessSymbol,
};

pub mod set_sketch;
pub use set_sketch::{
    SetSketch, SetSketchEstimate, SetSketchJointEstimate, SetSketchStatus, SetSketchUpdate,
};

pub mod memento;
pub use memento::{MementoConfig, MementoFilter, MementoInsert};

pub mod qsketch;
pub use qsketch::{
    ImmutableWeight, QSketch, QSketchEstimate, QSketchStatus, QSketchUpdate, UnitWeight,
};

pub mod graph_sketch;
pub use graph_sketch::{CutSample, CutScratch, EdgeChange, EdgeUpdate, ExternalGraphSketch};

pub mod phobic;
pub use phobic::{FrozenPhobic, PhobicBuildConfig, PhobicBuildError, PhobicBuildStats};

pub mod breadcrumb;
pub use breadcrumb::{BreadcrumbConfig, BreadcrumbFilter, BreadcrumbFingerprint, BreadcrumbInsert};

pub mod exaloglog;
pub use exaloglog::{ExaLogLog, ExaLogLogEstimate, ExaLogLogMerge, ExaLogLogStatus};

pub mod zor;
pub use zor::{FrozenZor, ZorBuildConfig, ZorBuildError, ZorBuildStats};

pub mod omni_sketch;
pub use omni_sketch::{OmniEstimate, OmniPredicate, OmniSketch};

pub mod aeris;
pub use aeris::{AerisConfig, AerisFilter, AerisFingerprint, AerisInsert, AerisRefinement};

/// Exact graph layouts and shared relationship algorithms.
pub mod graph;
