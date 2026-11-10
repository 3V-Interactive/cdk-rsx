//! Checked workload, complete bounded reads and explicit portable row ownership.
use crate::{
    api::{Row, Snapshot},
    fleet::memory::*,
};
use cdk_rsx_ashroot::{Database, Limits, Result, backend::Resources, key::Desc};
#[cfg(feature = "mixed")]
use cdk_rsx_collections::hylix::ownership;
use cdk_rsx_store::{Access, Detached, ModuleRef, Scope, binding::Service};
use core::ops::Bound;
use std::rc::Rc;
const MAX_ROWS: usize = 1024;
pub type Memory = cdk_rsx_ashroot::Memory<Fleet>;
pub fn create<'a>(scope: &Scope<'a>, resources: &Resources) -> Result<Detached<'a, Memory>> {
    Database::<Fleet>::create(scope, resources)
}
#[cfg(feature = "mixed")]
pub fn minima_root(
    access: &impl Access,
    reference: ModuleRef<Memory>,
) -> Result<Option<cdk_rsx_engine_minima::Root>> {
    Database::<Fleet>::minima_root(access, reference)
}
pub struct Probe {
    db: Rc<Database<Fleet>>,
}
impl Probe {
    pub fn bind(
        access: &impl Access,
        memory: ModuleRef<Memory>,
        resources: Resources,
    ) -> Result<Self> {
        Ok(Self {
            db: Rc::new(Database::bind(access, memory, resources)?),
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
fn plain(row: &Row) -> Row {
    *row
}
macro_rules! row_page {
    ($this:ident,$table:ty,$after:expr,$limit:expr,$encode:expr) => {
        $this.probe.db.read::<$table, _>($this.access, |view| {
            let mut rows = Vec::new();
            view.visit_rows(
                (Bound::Unbounded, Bound::Unbounded),
                $after,
                $limit,
                |id, row| {
                    rows.push((id, ($encode)(row)));
                    Ok(())
                },
            )?;
            Ok(rows)
        })
    };
}
macro_rules! scalar_page {
    ($this:ident,$table:ty,$project:ty,$after:expr,$limit:expr) => {
        $this.probe.db.read::<$table, _>($this.access, |view| {
            let mut out = vec![(0u64, 0u64); $limit];
            let after = $after.map(|(a, _b, id)| (a, id));
            let count = view.index::<$project>().scan(
                (Bound::Unbounded, Bound::Unbounded),
                after,
                &mut out,
            )?;
            Ok(out[..count].iter().map(|&(a, id)| (a, 0, id)).collect())
        })
    };
}
impl<A: Access> View<'_, A> {
    pub fn page(&self, table: u8, after: Option<u64>, limit: u16) -> Result<Vec<(u64, Row)>> {
        let limit = usize::from(limit);
        if limit > 256 {
            return Err(cdk_rsx_ashroot::Error::Limit);
        }
        match table {
            0 => row_page!(self, People, after, limit, plain),
            1 => {
                #[cfg(feature = "v3")]
                {
                    row_page!(self, Cars, after, limit, CarRow::dto)
                }
                #[cfg(not(feature = "v3"))]
                {
                    row_page!(self, Cars, after, limit, plain)
                }
            }
            2 => row_page!(self, Passes, after, limit, plain),
            #[cfg(not(feature = "v3"))]
            3 => row_page!(self, Locks, after, limit, plain),
            #[cfg(feature = "v3")]
            4 => row_page!(self, Tags, after, limit, plain),
            #[cfg(feature = "v3")]
            5 => row_page!(self, Receipts, after, limit, plain),
            _ => Err(cdk_rsx_ashroot::Error::InvalidKey),
        }
    }
    pub fn index_page(
        &self,
        table: u8,
        index: u8,
        after: Option<(u64, u64, u64)>,
        limit: u16,
    ) -> Result<Vec<(u64, u64, u64)>> {
        let limit = usize::from(limit);
        if limit > 256 {
            return Err(cdk_rsx_ashroot::Error::Limit);
        }
        match (table, index) {
            (0, 0) => self.probe.db.read::<People, _>(self.access, |view| {
                let mut out = vec![(Desc(0u64), 0u64); limit];
                let count = view.index::<Score>().scan(
                    (Bound::Unbounded, Bound::Unbounded),
                    after.map(|(a, _, id)| (Desc(a), id)),
                    &mut out,
                )?;
                Ok(out[..count]
                    .iter()
                    .map(|&(Desc(a), id)| (a, 0, id))
                    .collect())
            }),
            (0, 1) => scalar_page!(self, People, Name, after, limit),
            #[cfg(not(feature = "v3"))]
            (0, 2) => self.probe.db.read::<People, _>(self.access, |view| {
                let mut out = vec![((0u64, 0u64), 0u64); limit];
                let count = view.index::<CountryScore>().scan(
                    (Bound::Unbounded, Bound::Unbounded),
                    after.map(|(a, b, id)| ((a, b), id)),
                    &mut out,
                )?;
                Ok(out[..count]
                    .iter()
                    .map(|&((a, b), id)| (a, b, id))
                    .collect())
            }),
            #[cfg(feature = "v2")]
            (0, 3) => scalar_page!(self, People, Age, after, limit),
            (1, 0) => scalar_page!(self, Cars, CarOwner, after, limit),
            #[cfg(feature = "v3")]
            (1, 1) => scalar_page!(self, Cars, AttachedName, after, limit),
            #[cfg(not(feature = "v3"))]
            (2, 0) => scalar_page!(self, Passes, PassOwner, after, limit),
            (2, 1) => scalar_page!(self, Passes, PassCar, after, limit),
            #[cfg(not(feature = "v3"))]
            (3, 0) => scalar_page!(self, Locks, LockPass, after, limit),
            #[cfg(feature = "v3")]
            (4, 0) => scalar_page!(self, Tags, TagCar, after, limit),
            #[cfg(feature = "v3")]
            (4, 1) => scalar_page!(self, Tags, TagReceipt, after, limit),
            #[cfg(feature = "v3")]
            (4, 2) => scalar_page!(self, Tags, TagName, after, limit),
            #[cfg(feature = "v3")]
            (5, 0) => scalar_page!(self, Receipts, ReceiptPass, after, limit),
            #[cfg(feature = "v3")]
            (5, 1) => scalar_page!(self, Receipts, ReceiptTag, after, limit),
            _ => Err(cdk_rsx_ashroot::Error::InvalidKey),
        }
    }
    fn all_rows(&self, table: u8) -> Result<Vec<(u64, Row)>> {
        let mut all = Vec::new();
        let mut after = None;
        loop {
            let rows = self.page(table, after, 256)?;
            if rows.is_empty() {
                break;
            }
            after = rows.last().map(|(id, _)| *id);
            all.extend(rows);
            if all.len() > MAX_ROWS {
                return Err(cdk_rsx_ashroot::Error::Limit);
            }
        }
        Ok(all)
    }
    fn all_index(&self, table: u8, index: u8) -> Result<Vec<(u64, u64, u64)>> {
        let mut all = Vec::new();
        let mut after = None;
        loop {
            let rows = self.index_page(table, index, after, 256)?;
            if rows.is_empty() {
                break;
            }
            after = rows.last().copied();
            all.extend(rows);
            if all.len() > MAX_ROWS {
                return Err(cdk_rsx_ashroot::Error::Limit);
            }
        }
        Ok(all)
    }
    pub fn snapshot(&self) -> Result<Snapshot> {
        let people = self.all_rows(0)?;
        let cars = self.all_rows(1)?;
        let passes = self.all_rows(2)?;
        #[cfg(not(feature = "v3"))]
        let locks = self.all_rows(3)?;
        #[cfg(feature = "v3")]
        let locks = Vec::new();
        let pair = |v: Vec<(u64, u64, u64)>| v.into_iter().map(|(a, _, id)| (a, id)).collect();
        let scores = pair(self.all_index(0, 0)?);
        let names = pair(self.all_index(0, 1)?);
        #[cfg(not(feature = "v3"))]
        let countries = self
            .all_index(0, 2)?
            .into_iter()
            .map(|(a, b, id)| ((a, b), id))
            .collect();
        #[cfg(feature = "v3")]
        let countries = Vec::new();
        #[cfg(feature = "v2")]
        let ages = pair(self.all_index(0, 3)?);
        #[cfg(not(feature = "v2"))]
        let ages = Vec::new();
        let car_owners = pair(self.all_index(1, 0)?);
        let pass_cars = pair(self.all_index(2, 1)?);
        #[cfg(not(feature = "v3"))]
        let pass_owners = pair(self.all_index(2, 0)?);
        #[cfg(feature = "v3")]
        let pass_owners = Vec::new();
        #[cfg(not(feature = "v3"))]
        let lock_passes = pair(self.all_index(3, 0)?);
        #[cfg(feature = "v3")]
        let lock_passes = Vec::new();
        Ok(Snapshot {
            people,
            cars,
            passes,
            locks,
            scores,
            names,
            countries,
            ages,
            car_owners,
            pass_owners,
            pass_cars,
            lock_passes,
        })
    }
}
#[cfg(feature = "mixed")]
fn owned<'a>(owners: &'a ownership::Owners, row: Row) -> ownership::Owned<'a, Row> {
    Row::from_owned_fields(
        owners,
        crate::api::RowFields {
            a: owners.plain(row.a),
            b: owners.plain(row.b),
            score: owners.plain(row.score),
            name: owners.plain(row.name),
        },
    )
}
macro_rules! put {
    ($this:ident,$table:ty,$id:expr,$row:expr,$mode:expr) => {
        match $mode {
            0 => $this.probe.db.insert::<$table>($this.access, $id, $row),
            1 => $this.probe.db.replace::<$table>($this.access, $id, $row),
            2 => $this
                .probe
                .db
                .upsert::<$table>($this.access, $id, $row)
                .map(|_| ()),
            _ => Err(cdk_rsx_ashroot::Error::InvalidKey),
        }
    };
}
impl View<'_, Scope<'_>> {
    fn put(&self, table: u8, id: u64, row: Row, mode: u8) -> Result<()> {
        match table {
            0 => {
                #[cfg(any(feature = "v2-engine", all(feature = "v3", feature = "mixed")))]
                {
                    ownership::scope(|o| put!(self, People, id, owned(o, row), mode))
                }
                #[cfg(not(any(feature = "v2-engine", all(feature = "v3", feature = "mixed"))))]
                {
                    put!(self, People, id, row, mode)
                }
            }
            1 => {
                #[cfg(feature = "v3")]
                {
                    let row = CarRow::from_dto(row)?;
                    #[cfg(feature = "v3-hylix-car")]
                    {
                        ownership::scope(|o| put!(self, Cars, id, row.into_stable(o), mode))
                    }
                    #[cfg(not(feature = "v3-hylix-car"))]
                    {
                        put!(self, Cars, id, row, mode)
                    }
                }
                #[cfg(all(not(feature = "v3"), feature = "mixed", not(feature = "v2-engine")))]
                {
                    ownership::scope(|o| put!(self, Cars, id, owned(o, row), mode))
                }
                #[cfg(all(
                    not(feature = "v3"),
                    any(not(feature = "mixed"), feature = "v2-engine")
                ))]
                {
                    put!(self, Cars, id, row, mode)
                }
            }
            2 => put!(self, Passes, id, row, mode),
            #[cfg(not(feature = "v3"))]
            3 => {
                #[cfg(feature = "mixed")]
                {
                    ownership::scope(|o| put!(self, Locks, id, owned(o, row), mode))
                }
                #[cfg(not(feature = "mixed"))]
                {
                    put!(self, Locks, id, row, mode)
                }
            }
            #[cfg(feature = "v3")]
            4 => {
                #[cfg(feature = "mixed")]
                {
                    ownership::scope(|o| put!(self, Tags, id, owned(o, row), mode))
                }
                #[cfg(not(feature = "mixed"))]
                {
                    put!(self, Tags, id, row, mode)
                }
            }
            #[cfg(feature = "v3")]
            5 => put!(self, Receipts, id, row, mode),
            _ => Err(cdk_rsx_ashroot::Error::InvalidKey),
        }
    }
    pub fn insert(&self, table: u8, id: u64, row: Row) -> Result<()> {
        self.put(table, id, row, 0)
    }
    pub fn replace(&self, table: u8, id: u64, row: Row) -> Result<()> {
        self.put(table, id, row, 1)
    }
    pub fn upsert(&self, table: u8, id: u64, row: Row) -> Result<()> {
        self.put(table, id, row, 2)
    }
    pub fn batch(
        &self,
        mode: u8,
        rows: Vec<(u64, Row)>,
        max: u16,
    ) -> core::result::Result<cdk_rsx_ashroot::BatchCounts, cdk_rsx_ashroot::BatchError<u64>> {
        macro_rules! run {
            ($rows:expr) => {{
                let mut rows = $rows;
                match mode {
                    0 => self.probe.db.insert_many::<People, _>(
                        self.access,
                        &mut rows,
                        usize::from(max),
                    ),
                    1 => self.probe.db.replace_many::<People, _>(
                        self.access,
                        &mut rows,
                        usize::from(max),
                    ),
                    2 => self.probe.db.upsert_many::<People, _>(
                        self.access,
                        &mut rows,
                        usize::from(max),
                    ),
                    _ => Err(cdk_rsx_ashroot::BatchError {
                        completed: Default::default(),
                        key: None,
                        error: cdk_rsx_ashroot::Error::InvalidKey,
                    }),
                }
            }};
        }
        #[cfg(any(feature = "v2-engine", all(feature = "v3", feature = "mixed")))]
        {
            ownership::scope(|o| run!(rows.into_iter().map(|(id, row)| (id, owned(o, row)))))
        }
        #[cfg(not(any(feature = "v2-engine", all(feature = "v3", feature = "mixed"))))]
        {
            run!(rows.into_iter())
        }
    }
    pub fn remove_effects(
        &self,
        table: u8,
        id: u64,
        limits: Limits,
    ) -> Result<cdk_rsx_ashroot::RemoveOutcome> {
        match table {
            0 => self
                .probe
                .db
                .remove_with_effects::<People>(self.access, id, limits),
            1 => self
                .probe
                .db
                .remove_with_effects::<Cars>(self.access, id, limits),
            2 => self
                .probe
                .db
                .remove_with_effects::<Passes>(self.access, id, limits),
            #[cfg(not(feature = "v3"))]
            3 => self
                .probe
                .db
                .remove_with_effects::<Locks>(self.access, id, limits),
            #[cfg(feature = "v3")]
            4 => self
                .probe
                .db
                .remove_with_effects::<Tags>(self.access, id, limits),
            #[cfg(feature = "v3")]
            5 => self
                .probe
                .db
                .remove_with_effects::<Receipts>(self.access, id, limits),
            _ => Err(cdk_rsx_ashroot::Error::InvalidKey),
        }
    }
    pub fn remove(&self, table: u8, id: u64, limits: Limits) -> Result<usize> {
        self.remove_effects(table, id, limits).map(|x| x.deleted)
    }
    pub fn clear(&self, limits: Limits) -> Result<usize> {
        self.probe.db.clear_all(self.access, limits)
    }
    pub fn seed_range(&self, start: u32, count: u16) -> Result<()> {
        if count > 256 || start == 0 {
            return Err(cdk_rsx_ashroot::Error::Limit);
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
            #[cfg(not(feature = "v3"))]
            let car = Row {
                a: id,
                b: 0,
                score: id * 3,
                name: 10_000 + id,
            };
            #[cfg(feature = "v3")]
            let car = Row {
                a: 1,
                b: id,
                score: id * 3,
                name: 10_000 + id,
            };
            self.insert(1, 10_000 + id, car)?;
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
            #[cfg(not(feature = "v3"))]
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
    pub fn seed(&self, count: u32) -> Result<()> {
        if count == 0 || count as usize > MAX_ROWS {
            return Err(cdk_rsx_ashroot::Error::Limit);
        }
        if !self.page(0, None, 1)?.is_empty() {
            return Err(cdk_rsx_ashroot::Error::DuplicatePrimary);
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
                a: if cfg!(feature = "v3") { 1 } else { 2 },
                b: if cfg!(feature = "v3") { 2 } else { 0 },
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
