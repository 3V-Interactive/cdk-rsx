//! Actual public Ashroot calls, compiled independently of direct controls.
pub mod memory;
mod rows;
mod rows_v2;
mod schema;
use crate::{
    api::{self, Outcome, Request, op, table},
    model::{self, Id},
};
pub use cdk_rsx_ashroot::backend::Resources;
use cdk_rsx_ashroot::{
    backend::RowStorage,
    index::{IndexAt, OrderedDefinition},
    query::{IndexDefinition, IndexKey},
    *,
};
use cdk_rsx_store::{Access, Detached, ModuleRef, Scope, binding::Service};
use core::{cell::Cell, ops::Bound};
use memory::current::{self, Spec};
use rows::{Data, Input};
use schema::*;
pub type Memory = current::Memory;
pub fn create<'s>(scope: &Scope<'s>, resources: &Resources) -> Result<Detached<'s, Memory>> {
    Database::<Spec>::create(scope, resources)
}
#[cfg(feature = "minima")]
pub fn minima_root(
    access: &impl Access,
    memory: ModuleRef<Memory>,
) -> Result<Option<cdk_rsx_engine_minima::Root>> {
    Database::<Spec>::minima_root(access, memory)
}
pub struct Bench {
    db: Database<Spec>,
    memory: ModuleRef<Memory>,
    resources: Resources,
}
impl Bench {
    pub fn bind(
        access: &impl Access,
        memory: ModuleRef<Memory>,
        resources: Resources,
    ) -> Result<Self> {
        Ok(Self {
            db: Database::bind(access, memory, resources.clone())?,
            memory,
            resources,
        })
    }
}
pub struct View<'a, A: Access> {
    bench: &'a Bench,
    access: &'a A,
}
impl Service for Bench {
    type View<'a, A: Access + 'a> = View<'a, A>;
    fn view<'a, A: Access + 'a>(&'a self, access: &'a A) -> Self::View<'a, A> {
        View {
            bench: self,
            access,
        }
    }
}
pub fn table_ids() -> Vec<u8> {
    let mut ids = vec![0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 20, 21, 22, 24];
    #[cfg(not(feature = "v2"))]
    ids.push(23);
    #[cfg(feature = "v2")]
    ids.extend([25, 26]);
    #[cfg(not(feature = "minima"))]
    ids.push(12);
    ids.sort_unstable();
    ids
}
fn protocol_position(position: usize) -> usize {
    match position {
        0..=11 => position,
        12 => 20,
        13 => 21,
        14 => 22,
        #[cfg(not(feature = "v2"))]
        15 => 23,
        #[cfg(not(feature = "v2"))]
        16 => 24,
        #[cfg(not(feature = "v2"))]
        17 => 12,
        #[cfg(feature = "v2")]
        15 => 25,
        #[cfg(feature = "v2")]
        16 => 26,
        #[cfg(feature = "v2")]
        17 => 24,
        #[cfg(feature = "v2")]
        18 => 12,
        _ => position,
    }
}
fn normalize(error: Error) -> Error {
    match error {
        Error::MissingParent { table } => Error::MissingParent {
            table: protocol_position(table),
        },
        Error::Restricted { table } => Error::Restricted {
            table: protocol_position(table),
        },
        other => other,
    }
}
macro_rules! dispatch {
    ($this:ident,$id:expr,$method:ident,$($arg:expr),* )=>{match $id{
        0=>$this.$method::<Zero>($($arg),*),1=>$this.$method::<One>($($arg),*),2=>$this.$method::<Four>($($arg),*),3=>$this.$method::<UniqueRows>($($arg),*),4=>$this.$method::<Sparse>($($arg),*),5=>$this.$method::<Parents>($($arg),*),6=>$this.$method::<CascadeRows>($($arg),*),7=>$this.$method::<RestrictRows>($($arg),*),8=>$this.$method::<NullableRows>($($arg),*),9=>$this.$method::<Cycle>($($arg),*),10=>$this.$method::<Composite>($($arg),*),11=>$this.$method::<CustomRows>($($arg),*),
        20=>$this.$method::<current::ReindexRows>($($arg),*),21=>$this.$method::<current::RecodeRows>($($arg),*),22=>$this.$method::<current::ConsumeRows>($($arg),*),24=>$this.$method::<current::ChildRows>($($arg),*),
        #[cfg(not(feature="v2"))]23=>$this.$method::<current::RemovedRows>($($arg),*),
        #[cfg(feature="v2")]25=>$this.$method::<current::NewRows>($($arg),*),
        #[cfg(feature="v2")]26=>$this.$method::<current::SeedRows>($($arg),*),
        #[cfg(not(feature="minima"))]12=>$this.$method::<current::OwnedRows>($($arg),*),
        _=>Err(Error::InvalidKey)}};
}
macro_rules! index_dispatch{
    ($this:ident,$table:expr,$index:expr,$method:ident,$($arg:expr),*)=>{match($table,$index){
        (1,0)=>$this.$method::<One,Score0>($($arg),*),
        (2,0)=>$this.$method::<Four,Age0>($($arg),*),(2,1)=>$this.$method::<Four,Name1>($($arg),*),(2,2)=>$this.$method::<Four,Country2>($($arg),*),(2,3)=>$this.$method::<Four,Score3>($($arg),*),
        (3,0)=>$this.$method::<UniqueRows,Name0>($($arg),*),(3,1)=>$this.$method::<UniqueRows,Age1>($($arg),*),(4,0)=>$this.$method::<Sparse,MaybeScore>($($arg),*),(5,0)=>$this.$method::<Parents,Score0>($($arg),*),
        (6,0)=>$this.$method::<CascadeRows,Owner0>($($arg),*),(6,1)=>$this.$method::<CascadeRows,Car1>($($arg),*),(7,0)=>$this.$method::<RestrictRows,Owner0>($($arg),*),(8,0)=>$this.$method::<NullableRows,Owner0>($($arg),*),(8,1)=>$this.$method::<NullableRows,Car1>($($arg),*),(8,2)=>$this.$method::<NullableRows,OwnerScore2>($($arg),*),(9,0)=>$this.$method::<Cycle,Owner0>($($arg),*),(9,1)=>$this.$method::<Cycle,Car1>($($arg),*),(10,0)=>$this.$method::<Composite,Composite0>($($arg),*),
        (20,0)=>$this.$method::<current::ReindexRows,Score0>($($arg),*),
        #[cfg(feature="v2")](20,1)=>$this.$method::<current::ReindexRows,Country1>($($arg),*),
        #[cfg(feature="v2")](20,2)=>$this.$method::<current::ReindexRows,Name2>($($arg),*),
        (21,0)=>$this.$method::<current::RecodeRows,Age0>($($arg),*),(21,1)=>$this.$method::<current::RecodeRows,Name1>($($arg),*),(21,2)=>$this.$method::<current::RecodeRows,Country2>($($arg),*),(21,3)=>$this.$method::<current::RecodeRows,Score3>($($arg),*),
        (22,0)=>$this.$method::<current::ConsumeRows,Age0>($($arg),*),(22,1)=>$this.$method::<current::ConsumeRows,Name1>($($arg),*),(22,2)=>$this.$method::<current::ConsumeRows,Country2>($($arg),*),(22,3)=>$this.$method::<current::ConsumeRows,Score3>($($arg),*),
        #[cfg(not(feature="v2"))](23,0)=>$this.$method::<current::RemovedRows,Score0>($($arg),*),
        (24,0)=>$this.$method::<current::ChildRows,Owner0>($($arg),*),
        #[cfg(not(feature="minima"))](12,0)=>$this.$method::<current::OwnedRows,Age0>($($arg),*),
        #[cfg(not(feature="minima"))](12,1)=>$this.$method::<current::OwnedRows,Name1>($($arg),*),
        #[cfg(not(feature="minima"))](12,2)=>$this.$method::<current::OwnedRows,Country2>($($arg),*),
        #[cfg(not(feature="minima"))](12,3)=>$this.$method::<current::OwnedRows,Score3>($($arg),*),
        _=>Err(Error::InvalidKey)}};
}
trait QueryKey: Key {
    fn parse(key: &api::Key) -> Result<Self>;
    fn output(self) -> api::Key;
    fn observe(self, out: &mut Outcome, id: Id);
    fn zero() -> Self;
}
impl QueryKey for u64 {
    fn parse(key: &api::Key) -> Result<Self> {
        Ok(key.a)
    }
    fn output(self) -> api::Key {
        api::Key {
            a: self,
            ..Default::default()
        }
    }
    fn observe(self, out: &mut Outcome, id: Id) {
        out.entry_parts(self, 0, "", id.0)
    }
    fn zero() -> Self {
        0
    }
}
impl QueryKey for Id {
    fn parse(key: &api::Key) -> Result<Self> {
        Ok(Self(key.a))
    }
    fn output(self) -> api::Key {
        self.0.output()
    }
    fn observe(self, out: &mut Outcome, id: Id) {
        self.0.observe(out, id)
    }
    fn zero() -> Self {
        Self(0)
    }
}
impl QueryKey for Desc<u64> {
    fn parse(key: &api::Key) -> Result<Self> {
        Ok(Self(key.a))
    }
    fn output(self) -> api::Key {
        self.0.output()
    }
    fn observe(self, out: &mut Outcome, id: Id) {
        self.0.observe(out, id)
    }
    fn zero() -> Self {
        Self(0)
    }
}
impl QueryKey for (u64, u64) {
    fn parse(key: &api::Key) -> Result<Self> {
        Ok((key.a, key.b))
    }
    fn output(self) -> api::Key {
        api::Key {
            a: self.0,
            b: self.1,
            text: String::new(),
        }
    }
    fn observe(self, out: &mut Outcome, id: Id) {
        out.entry_parts(self.0, self.1, "", id.0)
    }
    fn zero() -> Self {
        (0, 0)
    }
}
impl QueryKey for Text<24> {
    fn parse(key: &api::Key) -> Result<Self> {
        Self::new(&key.text)
    }
    fn output(self) -> api::Key {
        api::Key {
            text: self.as_str().to_owned(),
            ..Default::default()
        }
    }
    fn observe(self, out: &mut Outcome, id: Id) {
        out.entry_parts(0, 0, self.as_str(), id.0)
    }
    fn zero() -> Self {
        Self::new("").unwrap()
    }
}
fn primary_bounds(req: &Request) -> Result<(Bound<Id>, Bound<Id>)> {
    req.bounds.map(|key| Ok(Id(key.a)))
}
fn primary_after(req: &Request) -> Option<Id> {
    req.after.as_ref().map(|(_, id)| Id(*id))
}
fn visit<R: Data>(
    out: &mut Outcome,
    id: Id,
    row: Option<&R>,
    kind: u8,
    fail_at: u32,
) -> Result<bool> {
    if fail_at != 0 && out.visited + 1 == u64::from(fail_at) {
        return Err(Error::InvalidKey);
    }
    Ok(R::observe(out, id.0, row, kind))
}
impl<A: Access> View<'_, A> {
    pub fn page(&self, table: u8, after: Option<u64>, limit: u16) -> Result<Vec<(u64, api::Row)>> {
        if limit > 256 {
            return Err(Error::Limit);
        }
        dispatch!(self, table, page_table, after, usize::from(limit))
    }
    fn page_table<S>(&self, after: Option<u64>, limit: usize) -> Result<Vec<(u64, api::Row)>>
    where
        S: TableIn<Spec, Key = Id>,
        S::Row: Data,
    {
        self.bench.db.read::<S, _>(self.access, |view| {
            let mut rows = Vec::new();
            view.visit_rows(
                (Bound::Unbounded, Bound::Unbounded),
                after.map(Id),
                limit,
                |id, row| {
                    rows.push((id.0, row.output()));
                    Ok(())
                },
            )?;
            Ok(rows)
        })
    }
    pub fn index_page(
        &self,
        table: u8,
        index: u8,
        after: Option<(api::Key, u64)>,
        limit: u16,
    ) -> Result<Vec<(api::Key, u64)>> {
        if limit > 256 {
            return Err(Error::Limit);
        }
        index_dispatch!(self, table, index, page_index, after, usize::from(limit))
    }
    fn page_index<S, P>(
        &self,
        after: Option<(api::Key, u64)>,
        limit: usize,
    ) -> Result<Vec<(api::Key, u64)>>
    where
        S: TableIn<Spec, Key = Id>,
        P: Projection<S>,
        S::Indexes: IndexAt<S, P::Position>,
        IndexDefinition<S, P>: OrderedDefinition<S, Projector = P>,
        IndexKey<S, P>: QueryKey,
    {
        let after = after
            .map(|(key, id)| Ok::<_, Error>((IndexKey::<S, P>::parse(&key)?, Id(id))))
            .transpose()?;
        self.bench.db.read::<S, _>(self.access, |view| {
            view.index::<P>()
                .entries((Bound::Unbounded, Bound::Unbounded), after, limit)?
                .map(|entry| entry.map(|(key, id)| (key.output(), id.0)))
                .collect()
        })
    }
    fn read_table<S>(&self, req: &Request) -> Result<Outcome>
    where
        S: TableIn<Spec, Key = Id>,
        S::Row: Data,
    {
        let mut out = Outcome::default();
        match req.op {
            op::DB_WITH_ROW => {
                self.bench
                    .db
                    .with_row::<S, _>(self.access, Id(req.key), |row| {
                        visit(&mut out, Id(req.key), row, req.filter, req.fail_at)
                    })??;
                return Ok(out);
            }
            op::DB_CONTAINS => {
                out = Outcome::scalar(
                    self.bench.db.contains_key::<S>(self.access, Id(req.key))? as u64
                );
                out.visited = 1;
                return Ok(out);
            }
            _ => {}
        }
        self.bench.db.read::<S, _>(self.access, |view| {
            match req.op {
                op::READ => {}
                op::TABLE_WITH_ROW => {
                    view.with_row(Id(req.key), |row| {
                        visit(&mut out, Id(req.key), row, req.filter, req.fail_at)
                    })??;
                }
                op::TABLE_CONTAINS => {
                    out = Outcome::scalar(view.contains_key(Id(req.key))? as u64);
                    out.visited = 1
                }
                op::LEN => out = Outcome::scalar(view.len() as u64),
                op::IS_EMPTY => out = Outcome::scalar(view.is_empty() as u64),
                op::SCAN_KEYS => {
                    let mut keys = vec![Id(0); req.limit as usize];
                    let n = view.scan_keys(primary_bounds(req)?, primary_after(req), &mut keys)?;
                    for id in &keys[..n] {
                        out.key(id.0)
                    }
                }
                op::VISIT_ROWS => {
                    view.visit_rows(
                        primary_bounds(req)?,
                        primary_after(req),
                        req.visits as usize,
                        |id, row| {
                            visit(&mut out, id, Some(row), req.filter, req.fail_at).map(|_| ())
                        },
                    )?;
                }
                op::ROWS | op::ROWS_HINT => {
                    let mut it = view.rows(
                        primary_bounds(req)?,
                        primary_after(req),
                        req.visits as usize,
                        |id, row| visit(&mut out, id, Some(row), req.filter, req.fail_at),
                    );
                    if req.op == op::ROWS_HINT {
                        for _ in 0..req.limit {
                            if let Some(item) = it.next() {
                                item?;
                            } else {
                                break;
                            }
                        }
                        let (low, high) = it.size_hint();
                        drop(it);
                        out.hint_low = low as u64;
                        out.hint_high = high.map(|n| n as u64)
                    } else {
                        let mut accepted = 0;
                        while accepted < req.limit {
                            let Some(item) = it.next() else { break };
                            if item? {
                                accepted += 1
                            }
                        }
                    }
                }
                op::LOOKUP | op::LOOKUP_HINT => {
                    let consumed = Cell::new(0u64);
                    let mut ids = req.keys.iter().map(|&id| {
                        consumed.set(consumed.get() + 1);
                        Id(id)
                    });
                    let mut it = view.lookup(&mut ids, req.visits as usize, |id, row| {
                        visit(&mut out, id, row, req.filter, req.fail_at)
                    });
                    let hints = if req.op == op::LOOKUP_HINT {
                        for _ in 0..req.limit {
                            if let Some(item) = it.next() {
                                item?;
                            } else {
                                break;
                            }
                        }
                        Some(it.size_hint())
                    } else {
                        let mut accepted = 0;
                        while accepted < req.limit {
                            let Some(item) = it.next() else { break };
                            if item? {
                                accepted += 1
                            }
                        }
                        None
                    };
                    drop(it);
                    out.consumed = consumed.get();
                    if let Some((low, high)) = hints {
                        out.hint_low = low as u64;
                        out.hint_high = high.map(|n| n as u64)
                    }
                }
                _ => return Err(Error::InvalidKey),
            }
            Ok(out)
        })
    }
    fn read_index<S, P>(&self, req: &Request) -> Result<Outcome>
    where
        S: TableIn<Spec, Key = Id>,
        S::Row: Data,
        P: Projection<S>,
        S::Indexes: IndexAt<S, P::Position>,
        IndexDefinition<S, P>: OrderedDefinition<S, Projector = P>,
        IndexKey<S, P>: QueryKey,
    {
        let range = || -> Result<_> {
            Ok((
                req.bounds.map(IndexKey::<S, P>::parse)?,
                req.after
                    .as_ref()
                    .map(|(key, id)| Ok::<_, Error>((IndexKey::<S, P>::parse(key)?, Id(*id))))
                    .transpose()?,
            ))
        };
        self.bench.db.read::<S, _>(self.access, |view| {
            let mut out = Outcome::default();
            match req.op {
                op::INDEX_ROWS => {
                    let (bounds, after) = range()?;
                    let mut it =
                        view.index_rows::<P, _>(bounds, after, req.visits as usize, |id, row| {
                            visit(&mut out, id, Some(row), req.filter, req.fail_at)
                        })?;
                    let mut accepted = 0;
                    while accepted < req.limit {
                        let Some(item) = it.next() else { break };
                        if item? {
                            accepted += 1
                        }
                    }
                }
                op::INDEX_VIEW => {
                    let _ = view.index::<P>();
                }
                op::INDEX_LEN => out = Outcome::scalar(view.index::<P>().len() as u64),
                op::INDEX_IS_EMPTY => out = Outcome::scalar(view.index::<P>().is_empty() as u64),
                op::INDEX_FIRST => {
                    let id = view
                        .index::<P>()
                        .first(IndexKey::<S, P>::parse(&req.bounds.lower)?);
                    out.returned = 1;
                    out.visited = id.is_some() as u64;
                    out.mix(id.is_some() as u64);
                    if let Some(id) = id {
                        out.mix(id.0)
                    }
                }
                op::INDEX_SCAN => {
                    let (bounds, after) = range()?;
                    let mut entries = vec![(IndexKey::<S, P>::zero(), Id(0)); req.limit as usize];
                    let n = view.index::<P>().scan(bounds, after, &mut entries)?;
                    for &(key, id) in &entries[..n] {
                        key.observe(&mut out, id)
                    }
                }
                op::INDEX_ENTRIES | op::ENTRIES_HINT => {
                    let (bounds, after) = range()?;
                    let mut it = view
                        .index::<P>()
                        .entries(bounds, after, req.visits as usize)?;
                    if req.op == op::ENTRIES_HINT {
                        for _ in 0..req.limit {
                            if let Some(entry) = it.next() {
                                let (key, id) = entry?;
                                key.observe(&mut out, id)
                            } else {
                                break;
                            }
                        }
                        let (low, high) = it.size_hint();
                        out.hint_low = low as u64;
                        out.hint_high = high.map(|n| n as u64)
                    } else {
                        for entry in it.take(req.limit as usize) {
                            let (key, id) = entry?;
                            key.observe(&mut out, id)
                        }
                    }
                }
                _ => return Err(Error::InvalidKey),
            }
            Ok(out)
        })
    }
}
fn with_input<R: Input, T>(
    row: &api::Row,
    payload: &[u8],
    run: impl for<'s> FnOnce(<R as RowStorage<Engine>>::Input<'s>) -> Result<T>,
) -> Result<T> {
    #[cfg(feature = "hylix")]
    {
        cdk_rsx_collections::hylix::ownership::scope(|owners| run(R::make(row, payload, owners)?))
    }
    #[cfg(not(feature = "hylix"))]
    {
        run(R::make(row, payload)?)
    }
}
fn mutation(inserted: u64, replaced: u64) -> Outcome {
    Outcome {
        changed: inserted + replaced,
        inserted,
        replaced,
        ..Default::default()
    }
}
fn removal(result: RemoveOutcome) -> Outcome {
    Outcome {
        changed: (result.deleted + result.nullified) as u64,
        deleted: result.deleted as u64,
        nullified: result.nullified as u64,
        ..Default::default()
    }
}
impl View<'_, Scope<'_>> {
    /// Root prepares the caller-owned graph before the measured API body.
    pub fn planner(
        &self,
        req: &Request,
        graph: &crate::graph_input::GraphInput,
    ) -> Result<Outcome> {
        plan_outcome(req, graph)
    }
    pub fn run(&self, req: Request) -> Result<Outcome> {
        self.run_inner(&req).map_err(normalize)
    }
    fn run_inner(&self, req: &Request) -> Result<Outcome> {
        match req.op {
            op::EMPTY => Ok(Outcome::default()),
            op::CLEAR_ALL => {
                let deleted = self.bench.db.clear_all(self.access, req.limits.get())? as u64;
                Ok(Outcome {
                    changed: deleted,
                    deleted,
                    ..Default::default()
                })
            }
            op::BIND => {
                let _ = Bench::bind(self.access, self.bench.memory, self.bench.resources.clone())?;
                Ok(Outcome::default())
            }
            // Root supplies scratch attachment/binding and measures full retirement.
            op::CREATE => {
                let fresh = create(self.access, &self.bench.resources)?;
                drop(fresh);
                Ok(Outcome::default())
            }
            op::MINIMA_ROOT => {
                #[cfg(feature = "minima")]
                {
                    let root = Database::<Spec>::minima_root(self.access, self.bench.memory)?;
                    Ok(Outcome::scalar(root.is_some() as u64))
                }
                #[cfg(not(feature = "minima"))]
                {
                    Ok(Outcome::unsupported())
                }
            }
            op::QUERY_VIEW => {
                if req.table == table::CUSTOM {
                    self.bench.db.read::<CustomRows, _>(self.access, |view| {
                        Ok(Outcome::scalar(view.query::<Count>().total()))
                    })
                } else {
                    index_dispatch!(self, req.table, req.index, query_index, req)
                }
            }
            op::INDEX_ROWS
            | op::INDEX_VIEW
            | op::INDEX_LEN
            | op::INDEX_IS_EMPTY
            | op::INDEX_FIRST
            | op::INDEX_SCAN
            | op::INDEX_ENTRIES
            | op::ENTRIES_HINT => index_dispatch!(self, req.table, req.index, read_index, req),
            op::PLANNER | op::PLAN_ACCESSORS => {
                self.planner(req, &crate::graph_input::GraphInput::new(req))
            }
            op::TEXT => {
                let value = Text::<24>::new(&req.row.name)?;
                let mut out = Outcome::scalar(value.len() as u64);
                for &byte in value.as_bytes() {
                    out.mix(byte as u64)
                }
                Ok(out)
            }
            op::KEY_CODEC => {
                let value = Id(req.key);
                let mut bytes = [0u8; 8];
                value.encode(&mut bytes);
                let decoded = Id::decode(&bytes)?;
                Ok(Outcome::scalar(decoded.0))
            }
            // Root intercepts this with the actual provider-owned constructor.
            op::RESOURCE => {
                #[cfg(feature = "minima")]
                {
                    let _ = self.bench.resources.clone();
                    Ok(Outcome::default())
                }
                #[cfg(not(feature = "minima"))]
                {
                    Ok(Outcome::unsupported())
                }
            }
            100.. => Ok(Outcome::unsupported()),
            #[cfg(feature = "minima")]
            _ if req.table == table::OWNED => Ok(Outcome::unsupported()),
            _ => dispatch!(self, req.table, run_table, req),
        }
    }
    fn query_index<S, P>(&self, _req: &Request) -> Result<Outcome>
    where
        S: TableIn<Spec, Key = Id>,
        P: Projection<S>,
        S::Indexes: IndexAt<S, P::Position>,
        IndexDefinition<S, P>: OrderedDefinition<S, Projector = P>
            + cdk_rsx_ashroot::index::Definition<S, Position = P::Position>,
    {
        self.bench.db.read::<S, _>(self.access, |view| {
            let _ = view.query::<IndexDefinition<S, P>>();
            Ok(Outcome::default())
        })
    }
    fn run_table<S>(&self, req: &Request) -> Result<Outcome>
    where
        S: TableIn<Spec, Key = Id, Backend = Engine>,
        S::Row: Input,
    {
        match req.op {
            op::READ
            | op::DB_WITH_ROW
            | op::TABLE_WITH_ROW
            | op::DB_CONTAINS
            | op::TABLE_CONTAINS
            | op::LEN
            | op::IS_EMPTY
            | op::SCAN_KEYS
            | op::ROWS
            | op::VISIT_ROWS
            | op::LOOKUP
            | op::ROWS_HINT
            | op::LOOKUP_HINT => self.read_table::<S>(req),
            op::INSERT => with_input::<S::Row, _>(&req.row, &req.payload, |row| {
                self.bench.db.insert::<S>(self.access, Id(req.key), row)
            })
            .map(|_| mutation(1, 0)),
            op::REPLACE => with_input::<S::Row, _>(&req.row, &req.payload, |row| {
                self.bench.db.replace::<S>(self.access, Id(req.key), row)
            })
            .map(|_| mutation(0, 1)),
            op::UPSERT => with_input::<S::Row, _>(&req.row, &req.payload, |row| {
                self.bench.db.upsert::<S>(self.access, Id(req.key), row)
            })
            .map(|result| match result {
                PutOutcome::Inserted => mutation(1, 0),
                PutOutcome::Replaced => mutation(0, 1),
            }),
            op::UPDATE_WITH => {
                macro_rules! run {
                    ($make:expr) => {
                        self.bench
                            .db
                            .update_with::<S>(self.access, Id(req.key), |_old| {
                                model::counts::add(model::counts::FACTORY, 1);
                                if req.fail_at == 1 {
                                    return Err(Error::InvalidKey);
                                }
                                $make
                            })
                    };
                }
                #[cfg(feature = "hylix")]
                {
                    cdk_rsx_collections::hylix::ownership::scope(|owners| {
                        run!(S::Row::make(&req.row, &req.payload, owners))
                    })?;
                }
                #[cfg(not(feature = "hylix"))]
                {
                    run!(S::Row::make(&req.row, &req.payload))?;
                }
                Ok(mutation(0, 1))
            }
            op::INSERT_MANY | op::REPLACE_MANY | op::UPSERT_MANY => self.batch::<S>(req),
            op::ATOMIC | op::ATOMIC_TRAP => {
                let out = self.bench.db.atomic(self.access, |db, scope| {
                    let mut out = mutation(0, 0);
                    if req.rows.is_empty() {
                        if req.fail_at == 1 {
                            return Err(Error::InvalidKey);
                        }
                        with_input::<S::Row, _>(&req.row, &req.payload, |row| {
                            db.insert::<S>(scope, Id(req.key), row)
                        })?;
                        out = mutation(1, 0)
                    } else {
                        for (i, (id, dto)) in req.rows.iter().enumerate() {
                            if req.fail_at != 0 && i + 1 == req.fail_at as usize {
                                return Err(Error::InvalidKey);
                            }
                            with_input::<S::Row, _>(dto, &req.payload, |row| {
                                db.insert::<S>(scope, Id(*id), row)
                            })?;
                            out.inserted += 1;
                            out.changed += 1;
                        }
                    }
                    if req.op == op::ATOMIC_TRAP {
                        return Err(Error::InvalidKey);
                    }
                    Ok(out)
                });
                Ok(out)
            }
            op::REMOVE => {
                let deleted =
                    self.bench
                        .db
                        .remove::<S>(self.access, Id(req.key), req.limits.get())?
                        as u64;
                Ok(Outcome {
                    changed: deleted,
                    deleted,
                    ..Default::default()
                })
            }
            op::REMOVE_EFFECTS => self
                .bench
                .db
                .remove_with_effects::<S>(self.access, Id(req.key), req.limits.get())
                .map(removal),
            op::REMOVE_MANY => self
                .bench
                .db
                .remove_many::<S>(
                    self.access,
                    req.keys.iter().copied().map(Id),
                    req.limits.get(),
                )
                .map(removal),
            op::CLEAR_TABLE => self
                .bench
                .db
                .clear_table::<S>(self.access, req.limits.get())
                .map(removal),
            _ => Err(Error::InvalidKey),
        }
    }
    fn batch<S>(&self, req: &Request) -> Result<Outcome>
    where
        S: TableIn<Spec, Key = Id, Backend = Engine>,
        S::Row: Input,
    {
        macro_rules! run {
            ($make:expr) => {{
                let make = $make;
                let consumed = Cell::new(0u64);
                let conversion = Cell::new(None);
                let mut source = req.rows.iter();
                let mut inputs = core::iter::from_fn(|| {
                    let (id, row) = source.next()?;
                    consumed.set(consumed.get() + 1);
                    match make(row) {
                        Ok(row) => Some((Id(*id), row)),
                        Err(error) => {
                            conversion.set(Some((Id(*id), error)));
                            None
                        }
                    }
                });
                let result = match req.op {
                    op::INSERT_MANY => self.bench.db.insert_many::<S, _>(
                        self.access,
                        &mut inputs,
                        req.visits as usize,
                    ),
                    op::REPLACE_MANY => self.bench.db.replace_many::<S, _>(
                        self.access,
                        &mut inputs,
                        req.visits as usize,
                    ),
                    _ => self.bench.db.upsert_many::<S, _>(
                        self.access,
                        &mut inputs,
                        req.visits as usize,
                    ),
                };
                drop(inputs);
                let result = match (result, conversion.get()) {
                    (Ok(completed), Some((key, error))) => Err(BatchError {
                        completed,
                        key: Some(key),
                        error,
                    }),
                    (result, _) => result,
                };
                let mut out = match result {
                    Ok(counts) => mutation(counts.inserted as u64, counts.replaced as u64),
                    Err(error) => {
                        let mut out = Outcome::failure(normalize(error.error));
                        out.inserted = error.completed.inserted as u64;
                        out.replaced = error.completed.replaced as u64;
                        out.changed = out.inserted + out.replaced;
                        out.failed_key = error.key.map(|id| id.0);
                        out
                    }
                };
                out.consumed = consumed.get();
                Ok(out)
            }};
        }
        #[cfg(feature = "hylix")]
        {
            cdk_rsx_collections::hylix::ownership::scope(|owners| {
                run!(|row: &api::Row| S::Row::make(row, &req.payload, owners))
            })
        }
        #[cfg(not(feature = "hylix"))]
        {
            run!(|row: &api::Row| S::Row::make(row, &req.payload))
        }
    }
    pub fn seed(&self, table: u8, start: u64, count: u16) -> Result<()> {
        if count > 256 {
            return Err(Error::Limit);
        }
        for offset in 0..u64::from(count) {
            let id = start.checked_add(offset).ok_or(Error::Limit)?;
            let req = Request {
                op: op::INSERT,
                table,
                key: id,
                row: api::Row::seeded(id),
                ..Default::default()
            };
            self.run(req)?;
        }
        Ok(())
    }
    pub fn prepare(&self, config: api::Config) -> Result<()> {
        self.bench.db.clear_all(self.access, Limits::unbounded())?;
        for i in 0..config.migration_rows {
            let mode = config.migration_mode;
            let id = 1_000_000 + u64::from(i);
            match mode {
                table::MIG_REINDEX
                | table::MIG_RECODE
                | table::MIG_CONSUME
                | table::MIG_REMOVED => {
                    self.run(Request {
                        op: op::INSERT,
                        table: mode,
                        key: id,
                        row: api::Row::seeded(id),
                        ..Default::default()
                    })?;
                }
                table::MIG_CHILD => {
                    self.run(Request {
                        op: op::INSERT,
                        table: table::MIG_REINDEX,
                        key: id,
                        row: api::Row::seeded(id),
                        ..Default::default()
                    })?;
                    let child = 2_000_000 + u64::from(i);
                    let mut row = api::Row::seeded(child);
                    row.owner = id;
                    row.has_owner = true;
                    self.run(Request {
                        op: op::INSERT,
                        table: table::MIG_CHILD,
                        key: child,
                        row,
                        ..Default::default()
                    })?;
                }
                table::OWNED => {
                    self.run(Request {
                        op: op::INSERT,
                        table: mode,
                        key: id,
                        row: api::Row::seeded(id),
                        payload: format!("payload-{id}").into_bytes(),
                        ..Default::default()
                    })?;
                }
                _ => {}
            }
        }
        Ok(())
    }
}
fn plan_outcome(req: &Request, graph: &impl cdk_rsx_ashroot::planner::Graph<Id>) -> Result<Outcome> {
    let plan = cdk_rsx_ashroot::planner::plan(
        graph,
        req.keys.iter().map(|&key| RowId {
            table: 0,
            key: Id(key),
        }),
        req.limits.get(),
    )?;
    let mut out = Outcome::default();
    out.visited = plan.rows().len() as u64;
    out.returned = plan.len() as u64;
    out.deleted = plan.rows().len() as u64;
    out.nullified = plan.nullifies().len() as u64;
    out.mix(plan.len() as u64);
    out.mix(plan.is_empty() as u64);
    out.mix(plan.logical_bytes() as u64);
    for row in plan.rows() {
        out.mix(row.table as u64);
        out.mix(row.key.0)
    }
    for edit in plan.nullifies() {
        out.mix(edit.row.table as u64);
        out.mix(edit.row.key.0);
        out.mix(edit.index as u64)
    }
    Ok(out)
}
#[cfg(test)]
mod tests;
