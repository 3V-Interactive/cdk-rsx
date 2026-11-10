use super::*;
pub const POLICY: [u8; 32] = cdk_rsx_memory_abi::semantic_contract(
    "overhead-reference-v1",
    &[],
    &[
        tables::COMMON_POLICY,
        cdk_rsx_source_policy::source_policy!("v1.rs", "mod.rs"),
    ],
);
#[cfg(not(feature = "minima"))]
pub(super) type Owned = owning::OwnedRow;
declare_world! {
    zero:tables::Zero=>Row=>tables::ZeroState<Row> =>tables::ZeroIndexes,one:tables::One=>Row=>tables::OneState<Row> =>tables::OneIndexes,four:tables::Four=>Row=>tables::FourState<Row> =>tables::FourIndexes,
    unique:tables::UniqueName=>Row=>tables::UniqueNameState<Row> =>tables::UniqueNameIndexes,sparse:tables::Sparse=>Row=>tables::SparseState<Row> =>tables::SparseIndexes,parents:tables::Parents=>Row=>tables::ParentsState<Row> =>tables::ParentsIndexes,
    cascade:tables::Cascade=>Row=>tables::CascadeState<Row> =>tables::CascadeIndexes,restrict:tables::Restrict=>Row=>tables::RestrictState<Row> =>tables::RestrictIndexes,nullable:tables::Nullable=>Row=>tables::NullableState<Row> =>tables::NullableIndexes,
    cycle:tables::Cycle=>Row=>tables::CycleState<Row> =>tables::CycleIndexes,composite:tables::Composite=>Row=>tables::CompositeState<Row> =>tables::CompositeIndexes,custom:tables::Custom=>Row=>tables::CustomState<Row> =>tables::CustomIndexes,
    m20:tables::Migrate20=>Row=>tables::Migrate20State<Row> =>tables::Migrate20Indexes,m21:tables::Migrate21=>Row=>tables::Migrate21State<Row> =>tables::Migrate21Indexes,m22:tables::Migrate22=>Row=>tables::Migrate22State<Row> =>tables::Migrate22Indexes,
    m23:tables::Migrate23=>Row=>tables::Migrate23State<Row> =>tables::Migrate23Indexes,m24:tables::Migrate24=>Row=>tables::Migrate24State<Row> =>tables::Migrate24Indexes;
    owned:tables::Owned=>Owned=>tables::OwnedState<Owned> =>tables::OwnedIndexes,
}
