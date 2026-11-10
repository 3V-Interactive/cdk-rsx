//! Unchanged component storage is transferred as an opaque child on upgrade.
use super::storage::{self, Index, Resources, Rows};
use crate::model::Row;
use cdk_rsx_ashroot::{Desc, Result, Text};

#[cfg_attr(not(feature = "hylix"), derive(cdk_rsx_engine_nyxus::NyxusData))]
#[cfg_attr(
    feature = "hylix",
    derive(cdk_rsx_engine_hylix::Codec, cdk_rsx_engine_hylix::HylixValue)
)]
pub struct Four {
    pub age: Index<u64>,
    pub name: Index<Text<24>>,
    pub country: Index<u64>,
    pub score: Index<Desc<u64>>,
}
impl Four {
    pub fn new() -> Self {
        Self {
            age: Index::new(),
            name: Index::new(),
            country: Index::new(),
            score: Index::new(),
        }
    }
    pub fn insert(&mut self, index: u8, id: crate::model::Id, row: &Row) -> Result<()> {
        use crate::model;
        match index {
            0 => storage::index_insert(&mut self.age, model::age(row), id),
            1 => storage::index_insert(&mut self.name, model::name(row), id),
            2 => storage::index_insert(&mut self.country, model::country(row), id),
            3 => storage::index_insert(&mut self.score, Desc(model::score(row)), id),
            _ => return Err(cdk_rsx_ashroot::Error::InvalidKey),
        }
        Ok(())
    }
}
#[cfg_attr(not(feature = "hylix"), derive(cdk_rsx_engine_nyxus::NyxusData))]
#[cfg_attr(
    feature = "hylix",
    derive(cdk_rsx_engine_hylix::Codec, cdk_rsx_engine_hylix::HylixValue)
)]
pub struct Composed {
    pub rows: Rows,
    pub indexes: Four,
}

#[cfg(not(feature = "hylix"))]
pub trait Persist: cdk_rsx_engine_nyxus::NyxusData {
    const POLICY: [u8; 32] =
        cdk_rsx_source_policy::source_policy!("memory.rs", "storage.rs", "mod.rs", "../model.rs");
}
#[cfg(not(feature = "hylix"))]
impl<T: cdk_rsx_engine_nyxus::NyxusData> Persist for T {}
#[cfg(feature = "hylix")]
pub trait Persist: cdk_rsx_engine_hylix::HylixValue {
    const POLICY: [u8; 32] =
        cdk_rsx_source_policy::source_policy!("memory.rs", "storage.rs", "mod.rs", "../model.rs");
}
#[cfg(feature = "hylix")]
impl<T: cdk_rsx_engine_hylix::HylixValue> Persist for T {}

#[cfg(not(feature = "hylix"))]
#[cdk_rsx_store::memory(owner=crate::components,data=D,children=(),dependencies=[D::POLICY])]
pub struct Cell<D: Persist>;
#[cfg(feature = "hylix")]
#[cdk_rsx_store::memory(owner=crate::components,data=D,children=(),hylix,dependencies=[D::POLICY])]
pub struct Cell<D: Persist>;

use cdk_rsx_store::{Access, Detached, ModuleRef, Scope};
pub fn create_cell<'s, D: Persist>(scope: &Scope<'s>, data: D) -> Result<Detached<'s, Cell<D>>> {
    #[cfg(not(feature = "hylix"))]
    {
        Ok(scope.create(&Cell::<D>::KEY, data)?)
    }
    #[cfg(feature = "hylix")]
    {
        Ok(cdk_rsx_store::hylix::create(scope, &Cell::<D>::KEY, data)?)
    }
}
pub fn read<D: Persist, T>(
    reference: ModuleRef<Cell<D>>,
    access: &impl Access,
    run: impl FnOnce(&D) -> Result<T>,
) -> Result<T> {
    #[cfg(not(feature = "hylix"))]
    {
        let data = reference.read(access, &Cell::<D>::KEY)?;
        run(&data)
    }
    #[cfg(feature = "hylix")]
    {
        let data = cdk_rsx_store::hylix::read(reference, access, &Cell::<D>::KEY)?;
        run(&data)
    }
}
pub fn write<D: Persist, T>(
    reference: ModuleRef<Cell<D>>,
    scope: &Scope<'_>,
    run: impl FnOnce(&mut D) -> Result<T>,
) -> Result<T> {
    #[cfg(not(feature = "hylix"))]
    {
        let mut data = reference.write(scope, &Cell::<D>::KEY)?;
        run(&mut data)
    }
    #[cfg(feature = "hylix")]
    {
        let mut data = cdk_rsx_store::hylix::write(reference, scope, &Cell::<D>::KEY)?;
        run(&mut data)
    }
}
cdk_rsx_store::module_children! {pub struct Children{
    pub primary:cdk_rsx_store::ChildSlot<Cell<Rows>>,
    pub composed:cdk_rsx_store::ChildSlot<Cell<Composed>>,
    pub sorted:cdk_rsx_store::ChildSlot<Cell<Rows>>,
    pub grouped:cdk_rsx_store::ChildSlot<Cell<Rows>>,
    pub age:cdk_rsx_store::ChildSlot<Cell<Index<u64>>>,
    pub name:cdk_rsx_store::ChildSlot<Cell<Index<Text<24>>>>,
    pub country:cdk_rsx_store::ChildSlot<Cell<Index<u64>>>,
    pub score:cdk_rsx_store::ChildSlot<Cell<Index<Desc<u64>>>>,
}}
#[cdk_rsx_store::memory(owner=crate::components,data=(),children=Children)]
pub struct Memory;
pub struct Handles {
    pub primary: ModuleRef<Cell<Rows>>,
    pub composed: ModuleRef<Cell<Composed>>,
    pub sorted: ModuleRef<Cell<Rows>>,
    pub grouped: ModuleRef<Cell<Rows>>,
    pub age: ModuleRef<Cell<Index<u64>>>,
    pub name: ModuleRef<Cell<Index<Text<24>>>>,
    pub country: ModuleRef<Cell<Index<u64>>>,
    pub score: ModuleRef<Cell<Index<Desc<u64>>>>,
}
impl Handles {
    pub fn bind(access: &impl Access, root: ModuleRef<Memory>) -> Result<Self> {
        let c = root.children(access, &KEY)?;
        Ok(Self {
            primary: c
                .primary
                .reference(access)?
                .ok_or(cdk_rsx_ashroot::Error::Corrupt)?,
            composed: c
                .composed
                .reference(access)?
                .ok_or(cdk_rsx_ashroot::Error::Corrupt)?,
            sorted: c.sorted.reference(access)?.ok_or(cdk_rsx_ashroot::Error::Corrupt)?,
            grouped: c
                .grouped
                .reference(access)?
                .ok_or(cdk_rsx_ashroot::Error::Corrupt)?,
            age: c.age.reference(access)?.ok_or(cdk_rsx_ashroot::Error::Corrupt)?,
            name: c.name.reference(access)?.ok_or(cdk_rsx_ashroot::Error::Corrupt)?,
            country: c
                .country
                .reference(access)?
                .ok_or(cdk_rsx_ashroot::Error::Corrupt)?,
            score: c.score.reference(access)?.ok_or(cdk_rsx_ashroot::Error::Corrupt)?,
        })
    }
}
pub fn create<'s>(scope: &Scope<'s>, resources: &Resources) -> Result<Detached<'s, Memory>> {
    let root = scope.create(&KEY, ())?;
    let c = root.reference().children(scope, &KEY)?;
    c.primary
        .attach(scope, create_cell(scope, storage::rows(resources)?)?)?;
    c.composed.attach(
        scope,
        create_cell(
            scope,
            Composed {
                rows: storage::rows(resources)?,
                indexes: Four::new(),
            },
        )?,
    )?;
    c.sorted
        .attach(scope, create_cell(scope, storage::rows(resources)?)?)?;
    c.grouped
        .attach(scope, create_cell(scope, storage::rows(resources)?)?)?;
    c.age
        .attach(scope, create_cell(scope, Index::<u64>::new())?)?;
    c.name
        .attach(scope, create_cell(scope, Index::<Text<24>>::new())?)?;
    c.country
        .attach(scope, create_cell(scope, Index::<u64>::new())?)?;
    c.score
        .attach(scope, create_cell(scope, Index::<Desc<u64>>::new())?)?;
    Ok(root)
}
