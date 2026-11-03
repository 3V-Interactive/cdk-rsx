use super::*;
pub const POLICY: [u8; 32] = cdk_rsx_memory_abi::semantic_contract(
    "overhead-reference-v2",
    &[],
    &[
        tables::COMMON_POLICY,
        cdk_rsx_source_policy::source_policy!(
            "v2.rs",
            "mod.rs",
            "../owning_v2.rs",
            "../value_v2.rs",
            "../../../model_v2.rs"
        ),
    ],
);
#[cfg(not(feature = "minima"))]
type Owned = owning::OwnedRowV2;
declare_world! {
    zero:tables::Zero=>Row=>tables::ZeroState<Row> =>tables::ZeroIndexes,one:tables::One=>Row=>tables::OneState<Row> =>tables::OneIndexes,four:tables::Four=>Row=>tables::FourState<Row> =>tables::FourIndexes,
    unique:tables::UniqueName=>Row=>tables::UniqueNameState<Row> =>tables::UniqueNameIndexes,sparse:tables::Sparse=>Row=>tables::SparseState<Row> =>tables::SparseIndexes,parents:tables::Parents=>Row=>tables::ParentsState<Row> =>tables::ParentsIndexes,
    cascade:tables::Cascade=>Row=>tables::CascadeState<Row> =>tables::CascadeIndexes,restrict:tables::Restrict=>Row=>tables::RestrictState<Row> =>tables::RestrictIndexes,nullable:tables::Nullable=>Row=>tables::NullableState<Row> =>tables::NullableIndexes,
    cycle:tables::Cycle=>Row=>tables::CycleState<Row> =>tables::CycleIndexes,composite:tables::Composite=>Row=>tables::CompositeState<Row> =>tables::CompositeIndexes,custom:tables::Custom=>Row=>tables::CustomState<Row> =>tables::CustomIndexes,
    m20:tables::Migrate20New=>Row=>tables::Migrate20NewState<Row> =>tables::Migrate20NewIndexes,m21:tables::Migrate21=>VersionedRow=>tables::Migrate21State<VersionedRow> =>tables::Migrate21Indexes,m22:tables::Migrate22=>VersionedRow=>tables::Migrate22State<VersionedRow> =>tables::Migrate22Indexes,
    m25:tables::Migrate25=>Row=>tables::Migrate25State<Row> =>tables::Migrate25Indexes,m26:tables::Migrate26=>Row=>tables::Migrate26State<Row> =>tables::Migrate26Indexes,m24:tables::Migrate24=>Row=>tables::Migrate24State<Row> =>tables::Migrate24Indexes;
    owned:tables::Owned=>Owned=>tables::OwnedState<Owned> =>tables::OwnedIndexes,
}

use super::super::{
    storage::{self},
    tables::IndexState,
};
use crate::{
    api,
    model::{self, Id},
};
use cdk_rsx_store::{Detached, Upgrade};

fn refuse_fault(row: &Row, fault: u8) -> Result<()> {
    if fault & 4 != 0 && row.name.as_str() == "user-00000000000f4240" {
        return Err(Error::InvalidKey);
    }
    Ok(())
}
fn version(row: Row, fault: u8, mult: u64) -> Result<VersionedRow> {
    refuse_fault(&row, fault)?;
    Ok(VersionedRow {
        bonus: row.score.wrapping_mul(mult).wrapping_add(if mult == 2 {
            row.age
        } else {
            row.country
        }),
        base: row,
    })
}
#[cfg(feature = "hylix")]
fn version_owned<'s>(
    owners: &'s cdk_rsx_collections::hylix::ownership::Owners,
    row: cdk_rsx_collections::hylix::ownership::Owned<'s, Row>,
    fault: u8,
    mult: u64,
) -> Result<cdk_rsx_collections::hylix::ownership::Owned<'s, VersionedRow>> {
    let target = version(*row, fault, mult)?;
    drop(row);
    // SAFETY: both values contain only resource-free fixed record fields.
    Ok(unsafe { owners.__produce(|| target) })
}
fn reindex(
    source: State<Row, <tables::Migrate20 as Spec>::Indexes>,
    resources: &Resources,
) -> Result<State<Row, <tables::Migrate20New as Spec>::Indexes>> {
    let State { rows, mut indexes } = source;
    tables::Migrate20::clear(&mut indexes);
    let mut indexes = Default::default();
    storage::visit(
        &rows,
        (core::ops::Bound::Unbounded, core::ops::Bound::Unbounded),
        None,
        usize::MAX,
        resources,
        |id, row| {
            model::validate(row)?;
            let delta =
                tables::Migrate20New::prepare(&indexes, id, None, Some(row), &mut |_, _| Ok(true))?;
            tables::Migrate20New::apply(&mut indexes, id, delta);
            Ok(true)
        },
    )?;
    Ok(State { rows, indexes })
}
fn recode<S: Spec<Indexes = I>, I: IndexState>(
    source: State<Row, I>,
    resources: &Resources,
    fault: u8,
    mult: u64,
) -> Result<State<VersionedRow, I>> {
    let State { rows, indexes } = source;
    #[cfg(not(feature = "hylix"))]
    let rows = storage::map_values(rows, resources, |row| version(row, fault, mult))?;
    #[cfg(feature = "hylix")]
    let rows = {
        let _ = resources;
        storage::map_owned_values(rows, |owners, row| version_owned(owners, row, fault, mult))
    };
    // Every base projection, primary key and validation meaning is unchanged.
    // Existing indexes therefore move as actual owners without reconstruction.
    Ok(State { rows, indexes })
}
fn child(
    source: State<Row, <tables::Migrate24 as Spec>::Indexes>,
    resources: &Resources,
    fault: u8,
) -> Result<State<Row, <tables::Migrate24 as Spec>::Indexes>> {
    if fault & 1 == 0 {
        return Ok(source);
    }
    let State { rows, mut indexes } = source;
    tables::Migrate24::clear(&mut indexes);
    #[cfg(not(feature = "hylix"))]
    let rows = storage::map_values(rows, resources, |mut row| {
        row.owner = u64::MAX;
        row.has_owner = true;
        Ok(row)
    })?;
    #[cfg(feature = "hylix")]
    let rows = storage::map_owned_values(rows, |owners, row| {
        let mut next = *row;
        next.owner = u64::MAX;
        next.has_owner = true;
        drop(row);
        Ok(next.into_stable(owners))
    });
    storage::visit(
        &rows,
        (core::ops::Bound::Unbounded, core::ops::Bound::Unbounded),
        None,
        usize::MAX,
        resources,
        |id, row| {
            let delta =
                tables::Migrate24::prepare(&indexes, id, None, Some(row), &mut |_, _| Ok(true))?;
            tables::Migrate24::apply(&mut indexes, id, delta);
            Ok(true)
        },
    )?;
    Ok(State { rows, indexes })
}
#[cfg(not(feature = "minima"))]
fn owned(
    source: State<owning::OwnedRow, <tables::Owned as Spec>::Indexes>,
    resources: &Resources,
) -> Result<State<owning::OwnedRowV2, <tables::Owned as Spec>::Indexes>> {
    let State { rows, indexes } = source;
    #[cfg(not(feature = "hylix"))]
    let rows = storage::map_values(rows, resources, |row| {
        Ok(owning::OwnedRowV2 {
            base: row.base,
            body: row.body,
            bonus: 42,
        })
    })?;
    #[cfg(feature = "hylix")]
    let rows = {
        let _ = resources;
        storage::map_owned_values(rows, |owners, row| {
            let owning::OwnedRowFields { base, body } = owning::OwnedRow::split_owned(row);
            Ok(owning::OwnedRowV2::from_owned_fields(
                owners,
                owning::OwnedRowV2Fields {
                    base,
                    body,
                    bonus: owners.plain(42),
                },
            ))
        })
    };
    Ok(State { rows, indexes })
}

fn retire_removed(mut source: State<Row, <tables::Migrate23 as Spec>::Indexes>) {
    tables::Migrate23::clear(&mut source.indexes);
    storage::retire(source.rows)
}
fn seed(
    resources: &Resources,
    config: api::Config,
) -> Result<State<Row, <tables::Migrate26 as Spec>::Indexes>> {
    let mut state = State::new(resources)?;
    if config.migration_mode == api::table::MIG_SEED {
        for i in 0..config.migration_rows {
            let id = Id(3_000_000 + u64::from(i));
            let row = Row::from_input(&api::Row::seeded(id.0))?;
            model::validate(&row)?;
            let delta =
                tables::Migrate26::prepare(&state.indexes, id, None, Some(&row), &mut |_, _| {
                    Ok(true)
                })?;
            tables::Migrate26::apply(&mut state.indexes, id, delta);
            storage::put(&mut state.rows, id, row, resources)?;
        }
    }
    Ok(state)
}
fn child_parents(
    parents: &storage::Rows<Row>,
    children: &<tables::Migrate24 as Spec>::Indexes,
    resources: &Resources,
) -> Result<()> {
    let mut previous = None;
    storage::index_visit(
        &children.0,
        (core::ops::Bound::Unbounded, core::ops::Bound::Unbounded),
        None,
        usize::MAX,
        |parent, _| {
            if previous != Some(parent) {
                if !storage::contains(parents, parent, resources)? {
                    return Err(Error::MissingParent {
                        table: api::table::MIG_REINDEX as usize,
                    });
                }
                previous = Some(parent);
            }
            Ok(true)
        },
    )?;
    Ok(())
}

#[cfg(not(feature = "flat"))]
fn convert_table<
    's,
    S: Spec<Indexes = I>,
    R: Stored,
    I: IndexState,
    NS: Spec<Indexes = NI>,
    NR: Stored,
    NI: IndexState,
>(
    upgrade: &Upgrade<'s>,
    source: Detached<'s, module::Table<S, R, I>>,
    convert: impl FnOnce(State<R, I>) -> Result<State<NR, NI>>,
) -> cdk_rsx_store::Result<Detached<'s, module::Table<NS, NR, NI>>> {
    upgrade.convert(
        source,
        &module::Table::<S, R, I>::KEY,
        &module::Table::<NS, NR, NI>::KEY,
        |_, source| {
            #[cfg(feature = "hylix")]
            let source = source.into_value()?;
            let target =
                convert(source).unwrap_or_else(|e| panic!("direct table migration refused: {e:?}"));
            #[cfg(not(feature = "hylix"))]
            {
                Ok(target)
            }
            #[cfg(feature = "hylix")]
            {
                cdk_rsx_store::hylix::Record::new(target)
            }
        },
        |_, _, _| Ok(()),
    )
}

/// One upgrade and one continuous call. Compatible owners retain their actual
/// module/index identity; changed row layouts use consuming engine builders.
pub fn migrate<'s>(
    upgrade: &Upgrade<'s>,
    source: Detached<'s, super::v1::Memory>,
    resources: &Resources,
    config: api::Config,
) -> Detached<'s, Memory> {
    #[cfg(feature = "flat")]
    let target = upgrade.convert(
        source,
        &super::v1::KEY,
        &KEY,
        |_, source| {
            #[cfg(feature = "hylix")]
            let source = source.into_value()?;
            let super::v1::Data {
                meta,
                zero,
                one,
                four,
                unique,
                sparse,
                parents,
                cascade,
                restrict,
                nullable,
                cycle,
                composite,
                custom,
                m20,
                m21,
                m22,
                m23,
                m24,
                #[cfg(not(feature = "minima"))]
                    owned: body,
            } = source;
            retire_removed(m23);
            let target = (|| -> Result<Data> {
                let m20 = reindex(m20, resources)?;
                let m24 = child(m24, resources, config.fault)?;
                child_parents(&m20.rows, &m24.indexes, resources)?;
                Ok(Data {
                    meta,
                    zero,
                    one,
                    four,
                    unique,
                    sparse,
                    parents,
                    cascade,
                    restrict,
                    nullable,
                    cycle,
                    composite,
                    custom,
                    m20,
                    m21: recode::<tables::Migrate21, _>(m21, resources, config.fault, 2)?,
                    m22: recode::<tables::Migrate22, _>(m22, resources, config.fault, 3)?,
                    m25: State::new(resources)?,
                    m26: seed(resources, config)?,
                    m24,
                    #[cfg(not(feature = "minima"))]
                    owned: owned(body, resources)?,
                })
            })()
            .unwrap_or_else(|e| panic!("direct flat migration refused: {e:?}"));
            #[cfg(not(feature = "hylix"))]
            {
                Ok(target)
            }
            #[cfg(feature = "hylix")]
            {
                cdk_rsx_store::hylix::Record::new(target)
            }
        },
        |_, _, _| Ok(()),
    );
    #[cfg(not(feature="flat"))]
    let target=upgrade.convert(source,&super::v1::KEY,&KEY,|_,meta|Ok(meta),|upgrade,old,new|{
        macro_rules! keep{($($field:ident),*)=>{$(new.$field.attach(upgrade.scope(),old.$field.take(upgrade.scope())?.ok_or(cdk_rsx_store::Error::NotInstalled)?)?;)*};}
        keep!(zero,one,four,unique,sparse,parents,cascade,restrict,nullable,cycle,composite,custom);
        // Retire removed owners before allocating changed targets.
        old.m23.clear(upgrade.scope())?;
        macro_rules! convert{($field:ident,$spec:ty,$row:ty,$target_spec:ty,$target_row:ty,$run:expr)=>{new.$field.attach(upgrade.scope(),convert_table::<$spec,$row,_,$target_spec,$target_row,_>(upgrade,old.$field.take(upgrade.scope())?.ok_or(cdk_rsx_store::Error::NotInstalled)?,$run)?)?;};}
        convert!(m20,tables::Migrate20,Row,tables::Migrate20New,Row,|state|reindex(state,resources));
        convert!(m21,tables::Migrate21,Row,tables::Migrate21,VersionedRow,|state|recode::<tables::Migrate21,_>(state,resources,config.fault,2));
        convert!(m22,tables::Migrate22,Row,tables::Migrate22,VersionedRow,|state|recode::<tables::Migrate22,_>(state,resources,config.fault,3));
        convert!(m24,tables::Migrate24,Row,tables::Migrate24,Row,|state|child(state,resources,config.fault));
        #[cfg(not(feature="minima"))]
        convert!(owned,tables::Owned,super::v1::Owned,tables::Owned,Owned,|state|owned(state,resources));
        new.m25.attach(upgrade.scope(),module::create::<tables::Migrate25,Row,_>(upgrade.scope(),resources).unwrap_or_else(|e|panic!("direct new table refused: {e:?}")))?;
        let seeded=module::create::<tables::Migrate26,Row,_>(upgrade.scope(),resources).unwrap_or_else(|e|panic!("direct seed table refused: {e:?}"));
        module::write(seeded.reference(),upgrade.scope(),|state|{let target=seed(resources,config)?;let old=core::mem::replace(state,target);storage::retire(old.rows);Ok(())}).unwrap_or_else(|e|panic!("direct seed refused: {e:?}"));
        new.m26.attach(upgrade.scope(),seeded)?;
        let parent=new.m20.reference(upgrade.scope())?.ok_or(cdk_rsx_store::Error::NotInstalled)?;let children=new.m24.reference(upgrade.scope())?.ok_or(cdk_rsx_store::Error::NotInstalled)?;
        module::read(parent,upgrade.scope(),|parents|module::read(children,upgrade.scope(),|children|child_parents(&parents.rows,&children.indexes,resources))).unwrap_or_else(|e|panic!("direct FK migration refused: {e:?}"));
        Ok(())
    });
    target.unwrap_or_else(|e| panic!("direct upgrade refused: {e:?}"))
}
