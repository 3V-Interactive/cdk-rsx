//! Handwritten native control with the same private-memory split and invariants.
//!
//! This shares only Ashroot's public bounded deletion planner. Primary writes,
//! projections, index deltas, reference validation, tuple dispatch and private
//! module bindings are written directly against SDK Map/Set. Consequently this
//! is a control for typed-table coordination overhead, not a no-Ashroot size test.
#[cfg(feature = "mixed")]
compile_error!(
    "the handwritten control currently qualifies native storage only; do not claim a mixed manual comparison"
);
#[cfg(feature = "v2")]
compile_error!(
    "the native handwritten control is the frozen V1 workload; migration companions use Ashroot storage"
);

use crate::api::{Row, Snapshot};
use cdk_rsx_ashroot::{
    DeleteRule, Error, Limits, Result, RowId,
    backend::Resources,
    key::Desc,
    planner::{Dependent, Graph},
};
use cdk_rsx_collections::nyxus::{Map, NyxusData, Set};
use cdk_rsx_store::{Access, Detached, ModuleRef, Scope, binding::Service};

const MAX_ROWS: usize = 1024;

macro_rules! table {
    ($name:ident { $($field:ident : $ty:ty),* $(,)? }) => {
        mod $name {
            use super::*;
            #[derive(Default, NyxusData)]
            pub struct Data { pub(super) rows: Map<u64, Row>, $(pub(super) $field: $ty,)* }
            #[cdk_rsx_store::memory(owner = crate::fleet::implementation)]
            pub struct Memory;
        }
    };
}
table!(people {
    scores: Set<(Desc<u64>, u64)>, names: Set<(u64, u64)>, countries: Set<((u64, u64), u64)>,
});
table!(cars { owners: Set<(u64, u64)> });
table!(passes { owners: Set<(u64, u64)>, cars: Set<(u64, u64)> });
table!(locks { passes: Set<(u64, u64)> });

cdk_rsx_store::module_children! {
    pub struct Children {
        people: cdk_rsx_store::ChildSlot<people::Memory>,
        cars: cdk_rsx_store::ChildSlot<cars::Memory>,
        passes: cdk_rsx_store::ChildSlot<passes::Memory>,
        locks: cdk_rsx_store::ChildSlot<locks::Memory>,
    }
}
#[cdk_rsx_store::memory(owner = crate::fleet::implementation, data = (), children = Children)]
pub struct Memory;

pub fn create<'a>(scope: &Scope<'a>, _: &Resources) -> Result<Detached<'a, Memory>> {
    let root = scope.create(&KEY, ())?;
    let reference = root.reference();
    let children = reference.children(scope, &KEY)?;
    children
        .people
        .attach(scope, scope.create(&people::KEY, people::Data::default())?)?;
    children
        .cars
        .attach(scope, scope.create(&cars::KEY, cars::Data::default())?)?;
    children
        .passes
        .attach(scope, scope.create(&passes::KEY, passes::Data::default())?)?;
    children
        .locks
        .attach(scope, scope.create(&locks::KEY, locks::Data::default())?)?;
    Ok(root)
}

pub struct Probe {
    root: ModuleRef<Memory>,
    people: ModuleRef<people::Memory>,
    cars: ModuleRef<cars::Memory>,
    passes: ModuleRef<passes::Memory>,
    locks: ModuleRef<locks::Memory>,
}
impl Probe {
    pub fn bind(access: &impl Access, root: ModuleRef<Memory>, _: Resources) -> Result<Self> {
        let children = root.children(access, &KEY)?;
        Ok(Self {
            root,
            people: children.people.reference(access)?.ok_or(Error::Corrupt)?,
            cars: children.cars.reference(access)?.ok_or(Error::Corrupt)?,
            passes: children.passes.reference(access)?.ok_or(Error::Corrupt)?,
            locks: children.locks.reference(access)?.ok_or(Error::Corrupt)?,
        })
    }
}

pub struct View<'a, A: Access> {
    probe: &'a Probe,
    access: &'a A,
}
impl Service for Probe {
    type View<'a, A: Access + 'a> = View<'a, A>;
    fn view<'a, A: Access + 'a>(&'a self, access: &'a A) -> Self::View<'a, A> {
        View {
            probe: self,
            access,
        }
    }
}

impl<A: Access> View<'_, A> {
    pub fn page(&self, table: u8, after: Option<u64>, limit: u16) -> Result<Vec<(u64, Row)>> {
        use core::ops::Bound;
        if limit > 256 {
            return Err(Error::Limit);
        }
        let _gate = self.probe.root.read(self.access, &KEY)?;
        macro_rules! rows {
            ($table:ident) => {{
                let data = self.probe.$table.read(self.access, &$table::KEY)?;
                Ok(data
                    .rows
                    .range((
                        after.map_or(Bound::Unbounded, Bound::Excluded),
                        Bound::Unbounded,
                    ))
                    .take(usize::from(limit))
                    .map(|(&id, &row)| (id, row))
                    .collect())
            }};
        }
        match table {
            0 => rows!(people),
            1 => rows!(cars),
            2 => rows!(passes),
            3 => rows!(locks),
            _ => Err(Error::InvalidKey),
        }
    }
    pub fn index_page(
        &self,
        table: u8,
        index: u8,
        after: Option<(u64, u64, u64)>,
        limit: u16,
    ) -> Result<Vec<(u64, u64, u64)>> {
        use core::ops::Bound;
        if limit > 256 {
            return Err(Error::Limit);
        }
        let _gate = self.probe.root.read(self.access, &KEY)?;
        macro_rules! scalar {
            ($table:ident,$field:ident) => {{
                let data = self.probe.$table.read(self.access, &$table::KEY)?;
                Ok(data
                    .$field
                    .range((
                        after.map_or(Bound::Unbounded, |(a, _, id)| Bound::Excluded((a, id))),
                        Bound::Unbounded,
                    ))
                    .take(usize::from(limit))
                    .map(|&(a, id)| (a, 0, id))
                    .collect())
            }};
        }
        match (table, index) {
            (0, 0) => {
                let data = self.probe.people.read(self.access, &people::KEY)?;
                Ok(data
                    .scores
                    .range((
                        after.map_or(Bound::Unbounded, |(a, _, id)| {
                            Bound::Excluded((Desc(a), id))
                        }),
                        Bound::Unbounded,
                    ))
                    .take(usize::from(limit))
                    .map(|&(Desc(a), id)| (a, 0, id))
                    .collect())
            }
            (0, 1) => scalar!(people, names),
            (0, 2) => {
                let data = self.probe.people.read(self.access, &people::KEY)?;
                Ok(data
                    .countries
                    .range((
                        after.map_or(Bound::Unbounded, |(a, b, id)| Bound::Excluded(((a, b), id))),
                        Bound::Unbounded,
                    ))
                    .take(usize::from(limit))
                    .map(|&((a, b), id)| (a, b, id))
                    .collect())
            }
            (1, 0) => scalar!(cars, owners),
            (2, 0) => scalar!(passes, owners),
            (2, 1) => scalar!(passes, cars),
            (3, 0) => scalar!(locks, passes),
            _ => Err(Error::InvalidKey),
        }
    }
    fn row(&self, table: u8, id: u64) -> Result<Option<Row>> {
        Ok(match table {
            0 => self
                .probe
                .people
                .read(self.access, &people::KEY)?
                .rows
                .get(&id)
                .copied(),
            1 => self
                .probe
                .cars
                .read(self.access, &cars::KEY)?
                .rows
                .get(&id)
                .copied(),
            2 => self
                .probe
                .passes
                .read(self.access, &passes::KEY)?
                .rows
                .get(&id)
                .copied(),
            3 => self
                .probe
                .locks
                .read(self.access, &locks::KEY)?
                .rows
                .get(&id)
                .copied(),
            _ => return Err(Error::InvalidKey),
        })
    }
    pub fn snapshot(&self) -> Result<Snapshot> {
        let _gate = self.probe.root.read(self.access, &KEY)?;
        let people = self.probe.people.read(self.access, &people::KEY)?;
        let cars = self.probe.cars.read(self.access, &cars::KEY)?;
        let passes = self.probe.passes.read(self.access, &passes::KEY)?;
        let locks = self.probe.locks.read(self.access, &locks::KEY)?;
        if [
            people.rows.len(),
            cars.rows.len(),
            passes.rows.len(),
            locks.rows.len(),
        ]
        .into_iter()
        .any(|len| len > MAX_ROWS)
        {
            return Err(Error::Limit);
        }
        Ok(Snapshot {
            people: people.rows.iter().map(|(&id, &row)| (id, row)).collect(),
            cars: cars.rows.iter().map(|(&id, &row)| (id, row)).collect(),
            passes: passes.rows.iter().map(|(&id, &row)| (id, row)).collect(),
            locks: locks.rows.iter().map(|(&id, &row)| (id, row)).collect(),
            scores: people
                .scores
                .iter()
                .map(|&(Desc(score), id)| (score, id))
                .collect(),
            names: people.names.iter().copied().collect(),
            countries: people.countries.iter().copied().collect(),
            ages: Vec::new(),
            car_owners: cars.owners.iter().copied().collect(),
            pass_owners: passes.owners.iter().copied().collect(),
            pass_cars: passes.cars.iter().copied().collect(),
            lock_passes: locks.passes.iter().copied().collect(),
        })
    }
}

fn delta<K: NyxusData + Copy + Ord>(
    set: &mut Set<(K, u64)>,
    id: u64,
    old: Option<K>,
    new: Option<K>,
) {
    if old != new {
        if let Some(key) = old {
            assert!(set.remove(&(key, id)));
        }
        if let Some(key) = new {
            assert!(set.insert((key, id)));
        }
    }
}

impl View<'_, Scope<'_>> {
    fn put(&self, table: u8, id: u64, row: Row, replace: bool) -> Result<()> {
        let _gate = self.probe.root.write(self.access, &KEY)?;
        self.put_locked(table, id, row, u8::from(replace))
            .map(|_| ())
    }
    fn put_locked(&self, table: u8, id: u64, row: Row, mode: u8) -> Result<bool> {
        let old = self.row(table, id)?;
        match (mode, old.is_some()) {
            (0, true) => return Err(Error::DuplicatePrimary),
            (1, false) => return Err(Error::MissingRow),
            _ => {}
        }
        match table {
            0 => {
                if old.map(|row| row.name) != Some(row.name) {
                    let people = self.probe.people.read(self.access, &people::KEY)?;
                    if people
                        .names
                        .range((row.name, u64::MIN)..=(row.name, u64::MAX))
                        .any(|&(_, owner)| owner != id)
                    {
                        return Err(Error::Unique { index: 1 });
                    }
                }
            }
            1 if old.map(|row| row.a) != Some(row.a) && self.row(0, row.a)?.is_none() => {
                return Err(Error::MissingParent { table: 0 });
            }
            2 => {
                if old.map(|row| row.a) != Some(row.a) && self.row(0, row.a)?.is_none() {
                    return Err(Error::MissingParent { table: 0 });
                }
                if old.map(|row| row.b) != Some(row.b) && self.row(1, row.b)?.is_none() {
                    return Err(Error::MissingParent { table: 1 });
                }
            }
            3 if old.map(|row| row.a) != Some(row.a) && self.row(2, row.a)?.is_none() => {
                return Err(Error::MissingParent { table: 2 });
            }
            _ => {}
        }
        // No expected rejection remains. Native allocation/invariant failures trap.
        match table {
            0 => {
                let mut data = self.probe.people.write(self.access, &people::KEY)?;
                delta(
                    &mut data.scores,
                    id,
                    old.map(|row| Desc(row.score)),
                    Some(Desc(row.score)),
                );
                delta(&mut data.names, id, old.map(|row| row.name), Some(row.name));
                delta(
                    &mut data.countries,
                    id,
                    old.map(|row| (row.b, row.score)),
                    Some((row.b, row.score)),
                );
                data.rows.insert(id, row);
            }
            1 => {
                let mut data = self.probe.cars.write(self.access, &cars::KEY)?;
                delta(&mut data.owners, id, old.map(|row| row.a), Some(row.a));
                data.rows.insert(id, row);
            }
            2 => {
                let mut data = self.probe.passes.write(self.access, &passes::KEY)?;
                delta(&mut data.owners, id, old.map(|row| row.a), Some(row.a));
                delta(&mut data.cars, id, old.map(|row| row.b), Some(row.b));
                data.rows.insert(id, row);
            }
            3 => {
                let mut data = self.probe.locks.write(self.access, &locks::KEY)?;
                delta(&mut data.passes, id, old.map(|row| row.a), Some(row.a));
                data.rows.insert(id, row);
            }
            _ => return Err(Error::InvalidKey),
        }
        Ok(old.is_none())
    }
    pub fn insert(&self, table: u8, id: u64, row: Row) -> Result<()> {
        self.put(table, id, row, false)
    }
    pub fn replace(&self, table: u8, id: u64, row: Row) -> Result<()> {
        self.put(table, id, row, true)
    }
    pub fn upsert(&self, table: u8, id: u64, row: Row) -> Result<()> {
        let _gate = self.probe.root.write(self.access, &KEY)?;
        self.put_locked(table, id, row, 2).map(|_| ())
    }
    pub fn batch(
        &self,
        mode: u8,
        rows: Vec<(u64, Row)>,
        max: u16,
    ) -> core::result::Result<cdk_rsx_ashroot::BatchCounts, cdk_rsx_ashroot::BatchError<u64>> {
        let mut counts = cdk_rsx_ashroot::BatchCounts::default();
        if mode > 2 {
            return Err(cdk_rsx_ashroot::BatchError {
                completed: counts,
                key: None,
                error: Error::InvalidKey,
            });
        }
        if max == 0 {
            return Ok(counts);
        }
        let _gate = self.probe.root.write(self.access, &KEY).map_err(|error| {
            cdk_rsx_ashroot::BatchError {
                completed: counts,
                key: None,
                error: error.into(),
            }
        })?;
        for (id, row) in rows.into_iter().take(usize::from(max)) {
            match self.put_locked(0, id, row, mode) {
                Ok(true) => counts.inserted += 1,
                Ok(false) => counts.replaced += 1,
                Err(error) => {
                    return Err(cdk_rsx_ashroot::BatchError {
                        completed: counts,
                        key: Some(id),
                        error,
                    });
                }
            }
        }
        Ok(counts)
    }
    pub fn remove_effects(
        &self,
        table: u8,
        id: u64,
        limits: Limits,
    ) -> Result<cdk_rsx_ashroot::RemoveOutcome> {
        self.remove(table, id, limits)
            .map(|deleted| cdk_rsx_ashroot::RemoveOutcome {
                deleted,
                nullified: 0,
            })
    }
    pub fn seed_range(&self, start: u32, count: u16) -> Result<()> {
        if start == 0 || count > 256 {
            return Err(Error::Limit);
        }
        for id in u64::from(start)..u64::from(start) + u64::from(count) {
            self.insert(
                0,
                id,
                Row {
                    a: 20 + id % 70,
                    b: id % 7,
                    score: id % 97,
                    name: id,
                },
            )?;
            self.insert(
                1,
                10_000 + id,
                Row {
                    a: id,
                    b: 0,
                    score: id * 3,
                    name: 10_000 + id,
                },
            )?;
            self.insert(
                2,
                20_000 + id,
                Row {
                    a: id,
                    b: 10_000 + id,
                    score: id * 5,
                    name: 20_000 + id,
                },
            )?;
            self.insert(
                3,
                30_000 + id,
                Row {
                    a: 20_000 + id,
                    b: 0,
                    score: id * 7,
                    name: 30_000 + id,
                },
            )?;
        }
        Ok(())
    }

    fn erase(&self, table: u8, id: u64) -> Result<()> {
        match table {
            0 => {
                let mut data = self.probe.people.write(self.access, &people::KEY)?;
                let old = data.rows.get(&id).copied().ok_or(Error::Corrupt)?;
                delta(&mut data.scores, id, Some(Desc(old.score)), None);
                delta(&mut data.names, id, Some(old.name), None);
                delta(&mut data.countries, id, Some((old.b, old.score)), None);
                assert!(data.rows.remove(&id).is_some());
            }
            1 => {
                let mut data = self.probe.cars.write(self.access, &cars::KEY)?;
                let old = data.rows.get(&id).copied().ok_or(Error::Corrupt)?;
                delta(&mut data.owners, id, Some(old.a), None);
                assert!(data.rows.remove(&id).is_some());
            }
            2 => {
                let mut data = self.probe.passes.write(self.access, &passes::KEY)?;
                let old = data.rows.get(&id).copied().ok_or(Error::Corrupt)?;
                delta(&mut data.owners, id, Some(old.a), None);
                delta(&mut data.cars, id, Some(old.b), None);
                assert!(data.rows.remove(&id).is_some());
            }
            3 => {
                let mut data = self.probe.locks.write(self.access, &locks::KEY)?;
                let old = data.rows.get(&id).copied().ok_or(Error::Corrupt)?;
                delta(&mut data.passes, id, Some(old.a), None);
                assert!(data.rows.remove(&id).is_some());
            }
            _ => return Err(Error::InvalidKey),
        }
        Ok(())
    }
    pub fn remove(&self, table: u8, id: u64, limits: Limits) -> Result<usize> {
        if table > 3 {
            return Err(Error::InvalidKey);
        }
        let _gate = self.probe.root.write(self.access, &KEY)?;
        let graph = References { view: self };
        let plan = cdk_rsx_ashroot::planner::plan(
            &graph,
            [RowId {
                table: usize::from(table),
                key: id,
            }],
            limits,
        )?;
        for &id in plan.rows() {
            self.erase(id.table as u8, id.key)
                .expect("manual cascade commit");
        }
        Ok(plan.len())
    }
    pub fn clear(&self, limits: Limits) -> Result<usize> {
        let _gate = self.probe.root.write(self.access, &KEY)?;
        if limits.rows == 0 || limits.bytes == 0 {
            return Err(Error::Limit);
        }
        let mut keys = Vec::new();
        macro_rules! append {
            ($table:ident, $tag:expr) => {{
                let data = self.probe.$table.read(self.access, &$table::KEY)?;
                let count = keys
                    .len()
                    .checked_add(data.rows.len())
                    .ok_or(Error::Limit)?;
                if count > limits.rows
                    || count
                        .checked_mul(core::mem::size_of::<RowId<u64>>())
                        .ok_or(Error::Limit)?
                        > limits.bytes
                {
                    return Err(Error::Limit);
                }
                keys.extend(data.rows.keys().map(|&key| RowId { table: $tag, key }));
            }};
        }
        append!(people, 0);
        append!(cars, 1);
        append!(passes, 2);
        append!(locks, 3);
        for &id in &keys {
            self.erase(id.table as u8, id.key)
                .expect("manual clear commit");
        }
        Ok(keys.len())
    }
    pub fn seed(&self, count: u32) -> Result<()> {
        if count == 0 || count as usize > MAX_ROWS {
            return Err(Error::Limit);
        }
        if !self.page(0, None, 1)?.is_empty() {
            return Err(Error::DuplicatePrimary);
        }
        let mut start = 1;
        while start <= count {
            let part = (count - start + 1).min(256) as u16;
            self.seed_range(start, part)?;
            start += u32::from(part);
        }
        Ok(())
    }
    pub fn change_then_trap(&self) -> Result<()> {
        self.replace(
            0,
            1,
            Row {
                a: 77,
                b: 6,
                score: 999_001,
                name: 1,
            },
        )?;
        self.replace(
            1,
            10_001,
            Row {
                a: 2,
                b: 0,
                score: 999_002,
                name: 10_001,
            },
        )?;
        self.replace(
            2,
            20_001,
            Row {
                a: 2,
                b: 10_002,
                score: 999_003,
                name: 20_001,
            },
        )?;
        cdk_rsx::trap("intentional Ashroot three-engine update rollback")
    }
}

struct References<'a, 'b, 'c> {
    view: &'a View<'b, Scope<'c>>,
}
impl Graph<u64> for References<'_, '_, '_> {
    fn exists(&self, row: RowId<u64>) -> Result<bool> {
        Ok(self.view.row(row.table as u8, row.key)?.is_some())
    }
    fn incoming(
        &self,
        row: RowId<u64>,
        mut visit: impl FnMut(Dependent<u64>) -> Result<()>,
    ) -> Result<()> {
        macro_rules! walk {
            ($table:ident, $field:ident, $tag:expr, $index:expr, $rule:expr) => {{
                let data = self
                    .view
                    .probe
                    .$table
                    .read(self.view.access, &$table::KEY)?;
                for &(_, id) in data.$field.range((row.key, u64::MIN)..=(row.key, u64::MAX)) {
                    visit(Dependent {
                        index: $index,
                        row: RowId {
                            table: $tag,
                            key: id,
                        },
                        rule: $rule,
                    })?;
                }
            }};
        }
        match row.table {
            0 => {
                walk!(cars, owners, 1, 0, DeleteRule::Cascade);
                walk!(passes, owners, 2, 0, DeleteRule::Cascade);
            }
            1 => walk!(passes, cars, 2, 1, DeleteRule::Cascade),
            2 => walk!(locks, passes, 3, 0, DeleteRule::Restrict),
            3 => {}
            _ => return Err(Error::InvalidKey),
        }
        Ok(())
    }
}
