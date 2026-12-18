//! One transient service owns all constraints spanning the two tables.
pub mod memory;
use super::{ClosureNotice, Refusal};
use cdk_rsx_ashroot::{Database, Error as DbError, Text, backend::Resources};
use cdk_rsx_reactor::{Error, Result};
use cdk_rsx_store::{
    Access, Detached, ModuleRef, Scope,
    reducer::{Commit, Local, Prepare},
};
use core::ops::Bound::Unbounded;
use memory::current::{ByRoad, ByZone, Closure, Closures, KEY, Memory, Tables, Zone, Zones};

pub(super) struct Directory(Database<Tables>);

pub(super) struct Change<'a, A> {
    db: &'a Database<Tables>,
    access: &'a A,
}

pub(super) struct Plan<'a, A> {
    owner: Change<'a, A>,
    id: u64,
    row: Closure,
}

fn integrity(_: DbError) -> Error {
    Error::Corrupt("directory constraint or storage failure")
}

fn storage(error: DbError) -> cdk_rsx_store::Error {
    match error {
        DbError::Store(error) => error,
        _ => panic!("unexpected directory failure: {error:?}"),
    }
}

pub(super) fn create<'s>(scope: &Scope<'s>) -> cdk_rsx_ashroot::Result<Detached<'s, Memory>> {
    let owner = scope.create(&KEY, ())?;
    let child = Database::<Tables>::create(scope, &Resources::default())?;
    let db = Database::bind(scope, child.reference(), Resources::default())?;
    for district in [1, 2] {
        db.insert::<Zones>(scope, district, Zone { district })?;
    }
    owner
        .reference()
        .children(scope, &KEY)?
        .tables
        .attach(scope, child)?;
    Ok(owner)
}

impl Directory {
    pub(super) fn open(a: &impl Access, child: ModuleRef<Memory>) -> Result<Self> {
        let tables = child
            .children(a, &KEY)?
            .tables
            .reference(a)?
            .ok_or(Error::NotFound)?;
        Database::bind(a, tables, Resources::default())
            .map(Self)
            .map_err(integrity)
    }

    pub(super) fn change<'a, A: Access>(&'a self, a: &'a A) -> Change<'a, A> {
        Change {
            db: &self.0,
            access: a,
        }
    }

    pub(super) fn inspect(&self, a: &impl Access) -> Result<super::IndexView> {
        // Read one beyond the history bound to catch an extra row or index entry.
        let limit = super::CAPACITY as usize + 1;
        self.0
            .read::<Closures, _>(a, |t| {
                let rows = t
                    .rows((Unbounded, Unbounded), None, limit, |id, row| {
                        Ok((id, row.road.as_str().to_owned(), row.zone))
                    })
                    .collect::<cdk_rsx_ashroot::Result<Vec<_>>>()?;
                let roads = t
                    .index::<ByRoad>()
                    .entries((Unbounded, Unbounded), None, limit)?
                    .map(|pair| pair.map(|(key, id)| (key.as_str().to_owned(), id)))
                    .collect::<cdk_rsx_ashroot::Result<Vec<_>>>()?;
                let zones = t
                    .index::<ByZone>()
                    .entries((Unbounded, Unbounded), None, limit)?
                    .collect::<cdk_rsx_ashroot::Result<Vec<_>>>()?;
                Ok(super::IndexView { rows, roads, zones })
            })
            .map_err(integrity)
    }
}

impl<'a, A: Access> Prepare<ClosureNotice> for Change<'a, A> {
    type Plan = Plan<'a, A>;
    type Error = Refusal;
    fn prepare(
        &self,
        n: &ClosureNotice,
    ) -> cdk_rsx_store::Result<std::result::Result<Self::Plan, Refusal>> {
        let Ok(road) = Text::new(&n.road) else {
            return Ok(Err(Refusal::InvalidNotice));
        };
        let rows = [(n.number, Closure { road, zone: n.zone })];
        match self.db.check_inserts::<Closures>(self.access, &rows, 1) {
            Ok(()) => {
                let [(id, row)] = rows;
                let owner = Change {
                    db: self.db,
                    access: self.access,
                };
                Ok(Ok(Plan { owner, id, row }))
            }
            Err(DbError::DuplicatePrimary) => Ok(Err(Refusal::NumberAlreadyUsed)),
            Err(DbError::MissingParent { .. }) => Ok(Err(Refusal::UnknownZone)),
            Err(DbError::Unique { .. }) => Ok(Err(Refusal::RoadInUse)),
            Err(error) => Err(storage(error)),
        }
    }
}

impl Commit<ClosureNotice> for Change<'_, Scope<'_>> {
    fn commit(&self, p: Self::Plan, _: &Local) -> cdk_rsx_store::Result<()> {
        // Preflight reserves nothing. The only writer still uses the checked operation.
        p.owner
            .db
            .insert::<Closures>(p.owner.access, p.id, p.row)
            .map_err(storage)
    }
}
