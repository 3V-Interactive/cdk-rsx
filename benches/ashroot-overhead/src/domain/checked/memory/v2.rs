//! Whole upgrade: static target-ordered transformations with final FK validation.
use super::super::{rows::Data, schema::*};
use crate::{
    api,
    model::{self, Id, Row, VersionedRow},
};
use cdk_rsx_ashroot::backend::Resources;
use cdk_rsx_ashroot::{
    migration::{self, New, Recode, Reindex, Seed, Sink, TableSink},
    *,
};
use cdk_rsx_store::{Detached, Upgrade};
pub const POLICY: [u8; 32] = cdk_rsx_memory_abi::semantic_contract(
    "overhead-checked-v2",
    &[],
    &[
        super::super::schema::POLICY,
        cdk_rsx_source_policy::source_policy!("v2.rs", "../rows_v2.rs", "../../../model_v2.rs"),
    ],
);
declare_table!(
    ReindexRows,
    P12,
    Row,
    cdk_rsx_ashroot::list![Descending<Score0>, Ordered<Country1>, Unique<Name2>]
);
declare_table!(RecodeRows, P13, VersionedRow, FourIndexes);
declare_table!(ConsumeRows, P14, VersionedRow, FourIndexes);
declare_table!(NewRows, P15, Row, cdk_rsx_ashroot::list![]);
declare_table!(SeedRows, P16, Row, cdk_rsx_ashroot::list![]);
declare_table!(
    ChildRows,
    P17,
    Row,
    cdk_rsx_ashroot::list![Foreign<Owner0,ReindexRows,Restrict>]
);
#[cfg(not(feature = "minima"))]
declare_table!(OwnedRows, P18, super::super::rows_v2::OwnedV2, FourIndexes);
pub struct Spec;
impl DatabaseSpec for Spec {
    type Key = Id;
    #[cfg(not(feature = "minima"))]
    type Tables = cdk_rsx_ashroot::list![
        Zero,
        One,
        Four,
        UniqueRows,
        Sparse,
        Parents,
        CascadeRows,
        RestrictRows,
        NullableRows,
        Cycle,
        Composite,
        CustomRows,
        ReindexRows,
        RecodeRows,
        ConsumeRows,
        NewRows,
        SeedRows,
        ChildRows,
        OwnedRows
    ];
    #[cfg(feature = "minima")]
    type Tables = cdk_rsx_ashroot::list![
        Zero,
        One,
        Four,
        UniqueRows,
        Sparse,
        Parents,
        CascadeRows,
        RestrictRows,
        NullableRows,
        Cycle,
        Composite,
        CustomRows,
        ReindexRows,
        RecodeRows,
        ConsumeRows,
        NewRows,
        SeedRows,
        ChildRows
    ];
    const POLICY: [u8; 32] = POLICY;
}
pub type Memory = cdk_rsx_ashroot::Memory<Spec>;
fn recode(row: &Row, sink: &mut Sink<'_, '_, RecodeRows>, fault: u8) -> Result<()> {
    if fault & 4 != 0 && row.name.as_str() == "user-00000000000f4240" {
        return Err(Error::InvalidKey);
    }
    let next = VersionedRow {
        base: *row,
        bonus: row.score.wrapping_mul(2).wrapping_add(row.age),
    };
    #[cfg(feature = "hylix")]
    {
        cdk_rsx_collections::hylix::ownership::scope(|owners| {
            // SAFETY: this newly constructed row is entirely resource-free.
            sink.store(unsafe { owners.__produce(|| next) })
        })
    }
    #[cfg(not(feature = "hylix"))]
    {
        sink.store(next)
    }
}
fn child(row: &Row, sink: &mut Sink<'_, '_, ChildRows>, fault: u8) -> Result<()> {
    let mut next = *row;
    if fault & 1 != 0 {
        next.owner = u64::MAX;
        next.has_owner = true
    }
    #[cfg(feature = "hylix")]
    {
        cdk_rsx_collections::hylix::ownership::scope(|owners| sink.store(next.into_stable(owners)))
    }
    #[cfg(not(feature = "hylix"))]
    {
        sink.store(next)
    }
}
fn consume(row: Row, fault: u8) -> Result<VersionedRow> {
    if fault & 4 != 0 && row.name.as_str() == "user-00000000000f4240" {
        return Err(Error::InvalidKey);
    }
    Ok(VersionedRow {
        base: row,
        bonus: row.score.wrapping_mul(3).wrapping_add(row.country),
    })
}
#[cfg(feature = "hylix")]
fn consume_stable<'s>(
    owners: &'s cdk_rsx_collections::hylix::ownership::Owners,
    row: cdk_rsx_collections::hylix::ownership::Owned<'s, Row>,
    fault: u8,
) -> Result<cdk_rsx_collections::hylix::ownership::Owned<'s, VersionedRow>> {
    // Row owns no edges; consuming its scoped ownership and producing the new
    // resource-free value neither aliases nor loses an owner.
    let next = consume(*row, fault)?;
    drop(row);
    Ok(unsafe { owners.__produce(|| next) })
}
#[cfg(feature = "hylix")]
fn consume_mapper(
    fault: u8,
) -> impl for<'s> FnMut(
    &'s cdk_rsx_collections::hylix::ownership::Owners,
    cdk_rsx_collections::hylix::ownership::Owned<'s, Row>,
) -> Result<cdk_rsx_collections::hylix::ownership::Owned<'s, VersionedRow>> {
    move |owners, row| consume_stable(owners, row, fault)
}
fn seed(sink: &mut TableSink<'_, '_, SeedRows>, config: api::Config) -> Result<()> {
    if config.migration_mode != api::table::MIG_SEED {
        return Ok(());
    }
    for i in 0..config.migration_rows {
        let id = 3_000_000 + u64::from(i);
        let row = Row::from_input(&api::Row::seeded(id))?;
        #[cfg(feature = "hylix")]
        {
            cdk_rsx_collections::hylix::ownership::scope(|owners| {
                sink.store(Id(id), row.into_stable(owners))
            })?;
        }
        #[cfg(not(feature = "hylix"))]
        {
            sink.store(Id(id), row)?;
        }
    }
    Ok(())
}
#[cfg(all(not(feature = "minima"), not(feature = "hylix")))]
fn owned(row: super::super::rows::OwnedV1) -> Result<super::super::rows_v2::OwnedV2> {
    Ok(super::super::rows_v2::OwnedV2 {
        base: row.base,
        body: row.body,
        bonus: 42,
    })
}
#[cfg(feature = "hylix")]
fn owned<'s>(
    owners: &'s cdk_rsx_collections::hylix::ownership::Owners,
    row: cdk_rsx_collections::hylix::ownership::Owned<'s, super::super::rows::OwnedV1>,
) -> Result<cdk_rsx_collections::hylix::ownership::Owned<'s, super::super::rows_v2::OwnedV2>> {
    use super::super::rows::*;
    use super::super::rows_v2::*;
    let OwnedV1Fields { base, body } = OwnedV1::split_owned(row);
    Ok(OwnedV2::from_owned_fields(
        owners,
        OwnedV2Fields {
            base,
            body,
            bonus: owners.plain(42),
        },
    ))
}
pub fn migrate<'s>(
    upgrade: &Upgrade<'s>,
    source: Detached<'s, super::v1::Memory>,
    resources: &Resources,
    config: api::Config,
) -> Detached<'s, Memory> {
    #[cfg(not(any(feature = "minima", feature = "hylix")))]
    let values = migration::NativeValues(|row| consume(row, config.fault));
    #[cfg(feature = "hylix")]
    let values = migration::HylixValues(consume_mapper(config.fault));
    #[cfg(feature = "minima")]
    let values = Recode(|row: &Row, sink: &mut Sink<'_, '_, ConsumeRows>| {
        sink.store(consume(*row, config.fault)?)
    });
    macro_rules! actions{($($extra:expr),*)=>{cdk_rsx_ashroot::mappers!(
        migration::from::<Zero,_>(Reindex),migration::from::<One,_>(Reindex),migration::from::<Four,_>(Reindex),migration::from::<UniqueRows,_>(Reindex),migration::from::<Sparse,_>(Reindex),migration::from::<Parents,_>(Reindex),migration::from::<CascadeRows,_>(Reindex),migration::from::<RestrictRows,_>(Reindex),migration::from::<NullableRows,_>(Reindex),migration::from::<Cycle,_>(Reindex),migration::from::<Composite,_>(Reindex),migration::from::<CustomRows,_>(Reindex),
        migration::from::<super::v1::ReindexRows,_>(Reindex),migration::from::<super::v1::RecodeRows,_>(Recode(|row:&Row,sink:&mut Sink<'_,'_,RecodeRows>|recode(row,sink,config.fault))),migration::from::<super::v1::ConsumeRows,_>(values),New,Seed(|sink:&mut TableSink<'_,'_,SeedRows>|seed(sink,config)),migration::from::<super::v1::ChildRows,_>(Recode(|row:&Row,sink:&mut Sink<'_,'_,ChildRows>|child(row,sink,config.fault))),$($extra),*)};}
    #[cfg(not(any(feature = "minima", feature = "hylix")))]
    let actions = actions!(migration::from::<super::v1::OwnedRows, _>(
        migration::NativeValues(owned)
    ));
    #[cfg(feature = "hylix")]
    let actions = actions!(migration::from::<super::v1::OwnedRows, _>(
        migration::HylixValues(owned)
    ));
    #[cfg(feature = "minima")]
    let actions = actions!();
    migration::migrate::<super::v1::Spec, Spec, _>(
        upgrade,
        source,
        resources,
        actions,
        Limits::unbounded(),
    )
}
