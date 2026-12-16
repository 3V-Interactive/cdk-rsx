//! One transient service owns all constraints spanning the two tables.
pub mod memory;
use super::{ClosureNotice, Refusal};
use cdk_rsx_ashroot::{Database, Error as DbError, Text, backend::Resources};
use cdk_rsx_reactor::{Error, Result};
use cdk_rsx_rechain::{Commit, CommitToken, Prepare};
use cdk_rsx_store::{Access, Detached, ModuleRef, Scope};
use core::ops::Bound::Unbounded;
use memory::current::{ByRoad, ByZone, Closure, Closures, Memory, Tables, Zone, Zones};

pub(super) struct Directory(Database<Tables>);

pub(super) struct Change<'a, A> {
    db: &'a Database<Tables>,
    access: &'a A,
}

pub(super) struct Plan {
    id: u64,
    row: Closure,
}

fn integrity(_: DbError) -> Error {
    Error::Corrupt("directory constraint or storage failure")
}

pub(super) fn create<'s>(scope: &Scope<'s>) -> cdk_rsx_ashroot::Result<Detached<'s, Memory>> {
    let child = Database::<Tables>::create(scope, &Resources::default())?;
    let db = Database::bind(scope, child.reference(), Resources::default())?;
    for district in [1, 2] {
        db.insert::<Zones>(scope, district, Zone { district })?;
    }
    Ok(child)
}

impl Directory {
    pub(super) fn open(a: &impl Access, child: ModuleRef<Memory>) -> Result<Self> {
        Database::bind(a, child, Resources::default())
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
        let limit = crate::history::CAPACITY as usize + 1;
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

impl<A: Access> Prepare<ClosureNotice> for Change<'_, A> {
    type Plan = Plan;
    type Error = Refusal;
    fn prepare(&self, n: &ClosureNotice) -> Result<std::result::Result<Plan, Refusal>> {
        let Ok(road) = Text::new(&n.road) else {
            return Ok(Err(Refusal::InvalidNotice));
        };
        let rows = [(n.number, Closure { road, zone: n.zone })];
        match self.db.check_inserts::<Closures>(self.access, &rows, 1) {
            Ok(()) => {
                let [(id, row)] = rows;
                Ok(Ok(Plan { id, row }))
            }
            Err(DbError::DuplicatePrimary) => Ok(Err(Refusal::NumberAlreadyUsed)),
            Err(DbError::MissingParent { .. }) => Ok(Err(Refusal::UnknownZone)),
            Err(DbError::Unique { .. }) => Ok(Err(Refusal::RoadInUse)),
            Err(error) => Err(integrity(error)),
        }
    }
}

impl Commit<ClosureNotice> for Change<'_, Scope<'_>> {
    fn commit(&self, p: Plan, _: u64, auth: &CommitToken) -> Result<()> {
        if auth.chain() != crate::history::CHAIN {
            return Err(Error::Corrupt("wrong chain"));
        }
        // Preflight reserves nothing. The only writer still uses the checked operation.
        self.db
            .insert::<Closures>(self.access, p.id, p.row)
            .map_err(integrity)
    }
}
