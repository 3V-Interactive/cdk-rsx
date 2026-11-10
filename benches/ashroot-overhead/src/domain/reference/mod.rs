//! Direct, owner-private reference. Tables use SDK carriers without Ashroot hooks.
mod graph;
pub mod memory;
mod module;
mod owning;
#[cfg(not(feature = "minima"))]
mod owning_v2;
mod storage;
mod tables;
mod value_v2;
pub use storage::Resources;
pub type Memory = memory::current::Memory;
use crate::{
    api::{self, op},
    model::{self, Id, Row},
};
use cdk_rsx_ashroot::{Error, Result};
use cdk_rsx_store::{Access, Detached, ModuleRef, Scope, binding::Service};
use memory::Location;
use storage::{Stored, Value};
use tables::{Spec, State};

pub fn create<'s>(scope: &Scope<'s>, resources: &Resources) -> Result<Detached<'s, Memory>> {
    memory::current::create(scope, resources)
}
#[cfg(feature = "minima")]
pub fn minima_root(
    access: &impl Access,
    reference: ModuleRef<Memory>,
) -> Result<Option<cdk_rsx_engine_minima::Root>> {
    memory::current::minima_root(access, reference)
}
pub struct Bench {
    pub(super) handles: memory::current::Handles,
    pub(super) resources: Resources,
}
impl Bench {
    pub fn bind(
        access: &impl Access,
        reference: ModuleRef<Memory>,
        resources: Resources,
    ) -> Result<Self> {
        Ok(Self {
            handles: memory::current::Handles::bind(access, reference)?,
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

macro_rules! dispatch{
    ($table:expr,$this:expr,$method:ident($($arg:expr),*$(,)?))=>{{
        match $table{
            api::table::ZERO=>$this.$method::<tables::Zero,Row>($($arg),*),
            api::table::ONE=>$this.$method::<tables::One,Row>($($arg),*),
            api::table::FOUR=>$this.$method::<tables::Four,Row>($($arg),*),
            api::table::UNIQUE=>$this.$method::<tables::UniqueName,Row>($($arg),*),
            api::table::SPARSE=>$this.$method::<tables::Sparse,Row>($($arg),*),
            api::table::PARENTS=>$this.$method::<tables::Parents,Row>($($arg),*),
            api::table::CASCADE=>$this.$method::<tables::Cascade,Row>($($arg),*),
            api::table::RESTRICT=>$this.$method::<tables::Restrict,Row>($($arg),*),
            api::table::NULLABLE=>$this.$method::<tables::Nullable,Row>($($arg),*),
            api::table::CYCLE=>$this.$method::<tables::Cycle,Row>($($arg),*),
            api::table::COMPOSITE=>$this.$method::<tables::Composite,Row>($($arg),*),
            api::table::CUSTOM=>$this.$method::<tables::Custom,Row>($($arg),*),
            #[cfg(all(not(feature="minima"),not(feature="v2")))]
            api::table::OWNED=>$this.$method::<tables::Owned,owning::OwnedRow>($($arg),*),
            #[cfg(all(not(feature="minima"),feature="v2"))]
            api::table::OWNED=>$this.$method::<tables::Owned,owning::OwnedRowV2>($($arg),*),
            #[cfg(not(feature="v2"))]
            api::table::MIG_REINDEX=>$this.$method::<tables::Migrate20,Row>($($arg),*),
            #[cfg(feature="v2")]
            api::table::MIG_REINDEX=>$this.$method::<tables::Migrate20New,Row>($($arg),*),
            #[cfg(not(feature="v2"))]
            api::table::MIG_RECODE=>$this.$method::<tables::Migrate21,Row>($($arg),*),
            #[cfg(feature="v2")]
            api::table::MIG_RECODE=>$this.$method::<tables::Migrate21,model::VersionedRow>($($arg),*),
            #[cfg(not(feature="v2"))]
            api::table::MIG_CONSUME=>$this.$method::<tables::Migrate22,Row>($($arg),*),
            #[cfg(feature="v2")]
            api::table::MIG_CONSUME=>$this.$method::<tables::Migrate22,model::VersionedRow>($($arg),*),
            #[cfg(not(feature="v2"))]
            api::table::MIG_REMOVED=>$this.$method::<tables::Migrate23,Row>($($arg),*),
            api::table::MIG_CHILD=>$this.$method::<tables::Migrate24,Row>($($arg),*),
            #[cfg(feature="v2")]
            api::table::MIG_NEW=>$this.$method::<tables::Migrate25,Row>($($arg),*),
            #[cfg(feature="v2")]
            api::table::MIG_SEED=>$this.$method::<tables::Migrate26,Row>($($arg),*),
            _=>Err(Error::InvalidKey),
        }
    }};
}
pub(super) use dispatch;

impl<A: Access> View<'_, A> {
    pub fn page(&self, table: u8, after: Option<u64>, limit: u16) -> Result<Vec<(u64, api::Row)>> {
        if limit > 256 {
            return Err(Error::Limit);
        }
        dispatch!(table, self, page_table(after, limit))
    }
    fn page_table<S: Spec, R: Stored>(
        &self,
        after: Option<u64>,
        limit: u16,
    ) -> Result<Vec<(u64, api::Row)>>
    where
        memory::current::Handles: Location<S, R>,
    {
        self.bench
            .handles
            .read(self.access, |state: &State<R, S::Indexes>| {
                let mut out = Vec::new();
                storage::visit(
                    &state.rows,
                    (core::ops::Bound::Unbounded, core::ops::Bound::Unbounded),
                    after.map(Id),
                    limit as usize,
                    &self.bench.resources,
                    |id, row| {
                        out.push((id.0, row.output()));
                        Ok(true)
                    },
                )?;
                Ok(out)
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
        let request = api::Request {
            table,
            index,
            after,
            visits: limit as u32,
            ..Default::default()
        };
        dispatch!(table, self, index_page_table(&request))
    }
    fn index_page_table<S: Spec, R: Stored>(
        &self,
        request: &api::Request,
    ) -> Result<Vec<(api::Key, u64)>>
    where
        memory::current::Handles: Location<S, R>,
    {
        self.bench
            .handles
            .read(self.access, |state: &State<R, S::Indexes>| {
                let mut out = Vec::new();
                S::visit(
                    &state.indexes,
                    request,
                    request.visits as usize,
                    |key, id| {
                        out.push((key.api(), id.0));
                        Ok(true)
                    },
                )?;
                Ok(out)
            })
    }
    pub(super) fn contains(&self, table: u8, key: Id) -> Result<bool> {
        dispatch!(table, self, contains_table(key))
    }
    fn contains_table<S: Spec, R: Stored>(&self, key: Id) -> Result<bool>
    where
        memory::current::Handles: Location<S, R>,
    {
        self.bench
            .handles
            .read(self.access, |state: &State<R, S::Indexes>| {
                storage::contains(&state.rows, key, &self.bench.resources)
            })
    }
    fn read_table<S: Spec, R: Stored>(&self, request: &api::Request) -> Result<api::Outcome>
    where
        memory::current::Handles: Location<S, R>,
    {
        self.bench
            .handles
            .read(self.access, |state: &State<R, S::Indexes>| {
                let mut out = api::Outcome::default();
                let id = Id(request.key);
                let mapper = |out: &mut api::Outcome, id, row: Option<&R>| -> Result<bool> {
                    if request.fail_at != 0 && out.visited + 1 == request.fail_at as u64 {
                        return Err(Error::InvalidKey);
                    }
                    Ok(R::digest(out, id, row, request.filter))
                };
                match request.op {
                    op::READ | op::INDEX_VIEW | op::QUERY_VIEW => {
                        if S::ID == api::table::CUSTOM && request.op == op::QUERY_VIEW {
                            out = api::Outcome::scalar(S::index_len(&state.indexes, 0)? as u64)
                        } else if request.op != op::READ {
                            S::valid_index(request.index)?;
                        }
                    }
                    op::DB_WITH_ROW | op::TABLE_WITH_ROW => {
                        storage::with(&state.rows, id, &self.bench.resources, |row| {
                            mapper(&mut out, id, row).map(drop)
                        })?;
                    }
                    op::DB_CONTAINS | op::TABLE_CONTAINS => {
                        out = api::Outcome::scalar(storage::contains(
                            &state.rows,
                            id,
                            &self.bench.resources,
                        )? as u64);
                        out.visited = 1;
                    }
                    op::LEN => out = api::Outcome::scalar(storage::len(&state.rows) as u64),
                    op::IS_EMPTY => {
                        out = api::Outcome::scalar((storage::len(&state.rows) == 0) as u64)
                    }
                    op::SCAN_KEYS => {
                        storage::key_visit(
                            &state.rows,
                            request.bounds.map(|key| Ok(Id(key.a)))?,
                            request.after.as_ref().map(|(_, id)| Id(*id)),
                            request.limit as usize,
                            |id| {
                                out.key(id.0);
                                Ok(true)
                            },
                        )?;
                    }
                    op::ROWS | op::VISIT_ROWS | op::ROWS_HINT => {
                        let range = request.bounds.map(|key| Ok(Id(key.a)))?;
                        let after = request.after.as_ref().map(|(_, id)| Id(*id));
                        let source = core::iter::once_with(|| {
                            storage::cursor(&state.rows, range, after, &self.bench.resources)
                        })
                        .flatten();
                        let mut rows = storage::Bounded::new(source, request.visits as usize);
                        if request.op == op::VISIT_ROWS || request.limit > 0 {
                            while let Some(item) = rows.next() {
                                let (id, row) = item?;
                                mapper(&mut out, id, Some(&row))?;
                                if request.op != op::VISIT_ROWS
                                    && (if request.op == op::ROWS_HINT {
                                        out.visited
                                    } else {
                                        out.returned
                                    }) >= request.limit as u64
                                {
                                    break;
                                }
                            }
                        }
                        if request.op == op::ROWS_HINT {
                            let (low, high) = rows.size_hint();
                            out.hint_low = low as u64;
                            out.hint_high = high.map(|n| n as u64);
                        }
                    }
                    op::LOOKUP | op::LOOKUP_HINT => {
                        let mut ids = storage::Bounded::new(
                            request.keys.iter().copied(),
                            request.visits as usize,
                        );
                        if request.limit > 0 {
                            while let Some(key) = ids.next() {
                                let id = Id(key);
                                storage::with(&state.rows, id, &self.bench.resources, |row| {
                                    mapper(&mut out, id, row).map(drop)
                                })?;
                                out.consumed += 1;
                                if (if request.op == op::LOOKUP_HINT {
                                    out.visited
                                } else {
                                    out.returned
                                }) >= request.limit as u64
                                {
                                    break;
                                }
                            }
                        }
                        if request.op == op::LOOKUP_HINT {
                            let (low, high) = ids.size_hint();
                            out.hint_low = low as u64;
                            out.hint_high = high.map(|n| n as u64);
                        }
                    }
                    op::ENTRIES_HINT => S::entries_hint(&state.indexes, request, &mut out)?,
                    op::INDEX_LEN => {
                        S::valid_index(request.index)?;
                        out = api::Outcome::scalar(
                            S::index_len(&state.indexes, request.index)? as u64
                        )
                    }
                    op::INDEX_IS_EMPTY => {
                        S::valid_index(request.index)?;
                        out = api::Outcome::scalar(
                            (S::index_len(&state.indexes, request.index)? == 0) as u64,
                        )
                    }
                    op::INDEX_FIRST => {
                        let found = S::first(&state.indexes, request.index, &request.bounds.lower)?;
                        out.returned = 1;
                        out.mix(found.is_some() as u64);
                        if let Some(id) = found {
                            out.visited = 1;
                            out.mix(id.0)
                        }
                    }
                    op::INDEX_SCAN | op::INDEX_ENTRIES | op::INDEX_ROWS => {
                        let visits = if request.op == op::INDEX_SCAN {
                            request.limit
                        } else {
                            request.visits
                        } as usize;
                        if request.limit == 0 {
                            S::visit(&state.indexes, request, 0, |_, _| Ok(true))?;
                        }
                        if request.limit > 0 {
                            S::visit(&state.indexes, request, visits, |key, id| {
                                if request.op == op::INDEX_ROWS {
                                    storage::with(&state.rows, id, &self.bench.resources, |row| {
                                        mapper(&mut out, id, Some(row.ok_or(Error::Corrupt)?))
                                            .map(drop)
                                    })?;
                                } else {
                                    key.mix(&mut out, id)
                                }
                                let keep = request.op == op::INDEX_SCAN
                                    || out.returned < request.limit as u64;
                                Ok(keep)
                            })?;
                        }
                    }
                    _ => return Err(Error::InvalidKey),
                }
                Ok(out)
            })
    }
}

#[derive(Clone, Copy)]
enum Mode {
    Insert,
    Replace,
    Upsert,
}
/// Static fixture policy: these tables have no outgoing foreign projections.
/// The optimizer discards this branch after each typed dispatch.
fn has_foreign(table: u8) -> bool {
    matches!(
        table,
        api::table::CASCADE
            | api::table::RESTRICT
            | api::table::NULLABLE
            | api::table::CYCLE
            | api::table::MIG_CHILD
    )
}
fn prepare_change<S: Spec, R: Stored>(
    indexes: &S::Indexes,
    request: &api::Request,
    id: Id,
    source: &api::Row,
    mode: Mode,
    factory: bool,
    supplied: Option<owning::Pending<R>>,
    old: Option<&R>,
    exists: &mut impl FnMut(u8, Id) -> Result<bool>,
) -> Result<(owning::Pending<R>, S::Delta, bool)> {
    match (mode, old.is_some()) {
        (Mode::Insert, true) => return Err(Error::DuplicatePrimary),
        (Mode::Replace, false) => return Err(Error::MissingRow),
        _ => {}
    }
    if factory {
        model::counts::add(model::counts::FACTORY, 1);
        if request.fail_at == 1 {
            return Err(Error::InvalidKey);
        }
    }
    let input = match supplied {
        Some(input) => input,
        None => owning::Pending::new(R::from_input(source, &request.payload)?),
    };
    model::validate(input.row().base())?;
    let delta = S::prepare(
        indexes,
        id,
        old.map(Value::base),
        Some(input.row().base()),
        exists,
    )?;
    Ok((input, delta, old.is_some()))
}
fn prepare_local<S: Spec, R: Stored>(
    indexes: &S::Indexes,
    request: &api::Request,
    id: Id,
    source: &api::Row,
    mode: Mode,
    factory: bool,
    supplied: Option<owning::Pending<R>>,
    old: Option<&R>,
) -> Result<(owning::Pending<R>, S::Delta, bool)> {
    prepare_change::<S, R>(
        indexes,
        request,
        id,
        source,
        mode,
        factory,
        supplied,
        old,
        &mut |_, _| Err(Error::Corrupt),
    )
}
/// One actual table loan can serve one row or an entire successful prefix.
fn put_local<S: Spec, R: Stored>(
    state: &mut State<R, S::Indexes>,
    resources: &Resources,
    request: &api::Request,
    id: Id,
    source: &api::Row,
    mode: Mode,
    factory: bool,
    supplied: Option<owning::Pending<R>>,
) -> Result<bool> {
    #[cfg(not(any(feature = "hylix", feature = "minima")))]
    {
        use std::collections::btree_map::Entry;
        let entry = state.rows.entry(id);
        let old = match &entry {
            Entry::Vacant(_) => None,
            Entry::Occupied(entry) => Some(entry.get()),
        };
        let (input, delta, replaced) = prepare_local::<S, R>(
            &state.indexes,
            request,
            id,
            source,
            mode,
            factory,
            supplied,
            old,
        )?;
        S::apply(&mut state.indexes, id, delta);
        match entry {
            Entry::Vacant(entry) => {
                entry.insert(input.take());
            }
            Entry::Occupied(mut entry) => drop(entry.insert(input.take())),
        }
        let _ = resources;
        Ok(replaced)
    }
    #[cfg(feature = "hylix")]
    {
        let (input, delta, replaced) = storage::with(&state.rows, id, resources, |old| {
            prepare_local::<S, R>(
                &state.indexes,
                request,
                id,
                source,
                mode,
                factory,
                supplied,
                old,
            )
        })?;
        S::apply(&mut state.indexes, id, delta);
        storage::put(&mut state.rows, id, input.take(), resources)?;
        Ok(replaced)
    }
    #[cfg(feature = "minima")]
    {
        let State { rows, indexes } = state;
        storage::edit(rows, id, mode, resources, |old| {
            let (input, delta, replaced) =
                prepare_local::<S, R>(indexes, request, id, source, mode, factory, supplied, old)?;
            S::apply(indexes, id, delta);
            Ok((input.take(), replaced))
        })
    }
}
impl View<'_, Scope<'_>> {
    fn put_table<S: Spec, R: Stored>(
        &self,
        request: &api::Request,
        id: Id,
        input: &api::Row,
        mode: Mode,
        factory: bool,
    ) -> Result<bool>
    where
        memory::current::Handles: Location<S, R>,
    {
        let supplied = if factory {
            None
        } else {
            Some(owning::Pending::new(R::from_input(
                input,
                &request.payload,
            )?))
        };
        if !has_foreign(S::ID) {
            return self
                .bench
                .handles
                .write(self.access, |state: &mut State<R, S::Indexes>| {
                    put_local::<S, R>(
                        state,
                        &self.bench.resources,
                        request,
                        id,
                        input,
                        mode,
                        factory,
                        supplied,
                    )
                });
        }
        #[cfg(feature = "minima")]
        if S::ID != api::table::CYCLE && (!cfg!(feature = "flat") || !has_foreign(S::ID)) {
            return self
                .bench
                .handles
                .write(self.access, |state: &mut State<R, S::Indexes>| {
                    let State { rows, indexes } = state;
                    storage::edit(rows, id, mode, &self.bench.resources, |old| {
                        let (input, delta, replaced) = prepare_change::<S, R>(
                            indexes,
                            request,
                            id,
                            input,
                            mode,
                            factory,
                            supplied,
                            old,
                            &mut |table, key| self.contains(table, key),
                        )?;
                        S::apply(indexes, id, delta);
                        Ok((input.take(), replaced))
                    })
                });
        }
        #[cfg(not(any(feature = "hylix", feature = "minima")))]
        if S::ID != api::table::CYCLE
            && (!cfg!(feature = "flat")
                || !matches!(
                    S::ID,
                    api::table::CASCADE
                        | api::table::RESTRICT
                        | api::table::NULLABLE
                        | api::table::MIG_CHILD
                ))
        {
            return self
                .bench
                .handles
                .write(self.access, |state: &mut State<R, S::Indexes>| {
                    use std::collections::btree_map::Entry;
                    let entry = state.rows.entry(id);
                    let old = match &entry {
                        Entry::Vacant(_) => None,
                        Entry::Occupied(entry) => Some(entry.get()),
                    };
                    match (mode, old.is_some()) {
                        (Mode::Insert, true) => return Err(Error::DuplicatePrimary),
                        (Mode::Replace, false) => return Err(Error::MissingRow),
                        _ => {}
                    }
                    if factory {
                        model::counts::add(model::counts::FACTORY, 1);
                        if request.fail_at == 1 {
                            return Err(Error::InvalidKey);
                        }
                    }
                    let input = match supplied {
                        Some(input) => input,
                        None => owning::Pending::new(R::from_input(input, &request.payload)?),
                    };
                    model::validate(input.row().base())?;
                    let replaced = old.is_some();
                    let delta = S::prepare(
                        &state.indexes,
                        id,
                        old.map(|row| row.base()),
                        Some(input.row().base()),
                        &mut |table, key| self.contains(table, key),
                    )?;
                    S::apply(&mut state.indexes, id, delta);
                    match entry {
                        Entry::Vacant(entry) => {
                            entry.insert(input.take());
                        }
                        Entry::Occupied(mut entry) => drop(entry.insert(input.take())),
                    }
                    Ok(replaced)
                });
        }
        let (delta, replaced, input) =
            self.bench
                .handles
                .read(self.access, |state: &State<R, S::Indexes>| {
                    storage::with(&state.rows, id, &self.bench.resources, |old| {
                        match (mode, old.is_some()) {
                            (Mode::Insert, true) => return Err(Error::DuplicatePrimary),
                            (Mode::Replace, false) => return Err(Error::MissingRow),
                            _ => {}
                        }
                        if factory {
                            model::counts::add(model::counts::FACTORY, 1);
                            if request.fail_at == 1 {
                                return Err(Error::InvalidKey);
                            }
                        }
                        let input = match supplied {
                            Some(input) => input,
                            None => owning::Pending::new(R::from_input(input, &request.payload)?),
                        };
                        model::validate(input.row().base())?;
                        let delta = S::prepare(
                            &state.indexes,
                            id,
                            old.map(Value::base),
                            Some(input.row().base()),
                            &mut |table, key| {
                                if table == S::ID && key == id {
                                    Ok(true)
                                } else {
                                    self.contains(table, key)
                                }
                            },
                        )?;
                        Ok((delta, old.is_some(), input))
                    })
                })?;
        self.bench
            .handles
            .write(self.access, |state: &mut State<R, S::Indexes>| {
                S::apply(&mut state.indexes, id, delta);
                storage::put(&mut state.rows, id, input.take(), &self.bench.resources)
            })?;
        Ok(replaced)
    }

    /// The native unique control keeps both primary and unique-map search
    /// paths until all refusal checks pass, then commits without another seek.
    #[cfg(not(any(feature = "hylix", feature = "minima")))]
    fn put_unique(
        &self,
        request: &api::Request,
        id: Id,
        input: &api::Row,
        mode: Mode,
        factory: bool,
    ) -> Result<bool> {
        let supplied = if factory {
            None
        } else {
            Some(Row::from_input(input)?)
        };
        <memory::current::Handles as Location<tables::UniqueName, Row>>::write(
            &self.bench.handles,
            self.access,
            |state| Self::put_unique_state(state, request, id, input, mode, factory, supplied),
        )
    }
    #[cfg(not(any(feature = "hylix", feature = "minima")))]
    fn put_unique_state(
        state: &mut State<Row, tables::UniqueNameIndexes>,
        request: &api::Request,
        id: Id,
        input: &api::Row,
        mode: Mode,
        factory: bool,
        supplied: Option<Row>,
    ) -> Result<bool> {
        use std::collections::btree_map::Entry;

        let primary = state.rows.entry(id);
        let old = match &primary {
            Entry::Vacant(_) => None,
            Entry::Occupied(entry) => Some(*entry.get()),
        };
        match (mode, old.is_some()) {
            (Mode::Insert, true) => return Err(Error::DuplicatePrimary),
            (Mode::Replace, false) => return Err(Error::MissingRow),
            _ => {}
        }
        if factory {
            model::counts::add(model::counts::FACTORY, 1);
            if request.fail_at == 1 {
                return Err(Error::InvalidKey);
            }
        }
        let input = match supplied {
            Some(input) => input,
            None => Row::from_input(input)?,
        };
        model::validate(&input)?;
        let old_name = old.as_ref().map(model::name);
        let name = model::name(&input);
        let unique = if old_name != Some(name) {
            Some(state.indexes.0.entry(name))
        } else {
            None
        };
        if let Some(Entry::Occupied(entry)) = &unique
            && *entry.get() != id
        {
            return Err(Error::Unique { index: 0 });
        }
        let old_age = old.as_ref().map(model::age);
        let age = model::age(&input);
        if old_age != Some(age) {
            if let Some(old) = old_age {
                storage::index_remove(&mut state.indexes.1, old, id)
            }
            storage::index_insert(&mut state.indexes.1, age, id)
        }
        if let Some(unique) = unique {
            match unique {
                Entry::Vacant(entry) => {
                    entry.insert(id);
                }
                Entry::Occupied(mut entry) => {
                    entry.insert(id);
                }
            }
            if let Some(old) = old_name {
                storage::unique_remove(&mut state.indexes.0, old, id)
            }
        }
        match primary {
            Entry::Vacant(entry) => {
                entry.insert(input);
            }
            Entry::Occupied(mut entry) => {
                entry.insert(input);
            }
        }
        Ok(old.is_some())
    }
    fn put_dispatch(
        &self,
        request: &api::Request,
        id: Id,
        input: &api::Row,
        mode: Mode,
        factory: bool,
    ) -> Result<bool> {
        #[cfg(not(any(feature = "hylix", feature = "minima")))]
        if request.table == api::table::UNIQUE {
            return self.put_unique(request, id, input, mode, factory);
        }
        dispatch!(
            request.table,
            self,
            put_table(request, id, input, mode, factory)
        )
    }
    fn batch_table<S: Spec, R: Stored>(
        &self,
        request: &api::Request,
        mode: Mode,
    ) -> Result<api::Outcome>
    where
        memory::current::Handles: Location<S, R>,
    {
        if request.visits == 0 || request.rows.is_empty() {
            return Ok(api::Outcome::default());
        }
        if has_foreign(S::ID) {
            return self.batch_foreign(request, mode);
        }
        self.bench
            .handles
            .write(self.access, |state: &mut State<R, S::Indexes>| {
                let mut out = api::Outcome::default();
                for &(id, ref row) in request.rows.iter().take(request.visits as usize) {
                    out.consumed += 1;
                    let result = (|| {
                        let input = owning::Pending::new(R::from_input(row, &request.payload)?);
                        put_local::<S, R>(
                            state,
                            &self.bench.resources,
                            request,
                            Id(id),
                            row,
                            mode,
                            false,
                            Some(input),
                        )
                    })();
                    if !batch_result(&mut out, id, result) {
                        break;
                    }
                }
                Ok(out)
            })
    }
    fn batch_foreign(&self, request: &api::Request, mode: Mode) -> Result<api::Outcome> {
        let mut out = api::Outcome::default();
        for &(id, ref row) in request.rows.iter().take(request.visits as usize) {
            out.consumed += 1;
            if !batch_result(
                &mut out,
                id,
                self.put_dispatch(request, Id(id), row, mode, false),
            ) {
                break;
            }
        }
        Ok(out)
    }
    #[cfg(not(any(feature = "hylix", feature = "minima")))]
    fn batch_unique(&self, request: &api::Request, mode: Mode) -> Result<api::Outcome> {
        if request.visits == 0 || request.rows.is_empty() {
            return Ok(api::Outcome::default());
        }
        <memory::current::Handles as Location<tables::UniqueName, Row>>::write(
            &self.bench.handles,
            self.access,
            |state| {
                let mut out = api::Outcome::default();
                for &(id, ref row) in request.rows.iter().take(request.visits as usize) {
                    out.consumed += 1;
                    let result = (|| {
                        let input = Row::from_input(row)?;
                        Self::put_unique_state(
                            state,
                            request,
                            Id(id),
                            row,
                            mode,
                            false,
                            Some(input),
                        )
                    })();
                    if !batch_result(&mut out, id, result) {
                        break;
                    }
                }
                Ok(out)
            },
        )
    }
    pub fn seed(&self, table: u8, start: u64, count: u16) -> Result<()> {
        for id in start..start + count as u64 {
            let request = api::Request {
                table,
                ..Default::default()
            };
            self.put_dispatch(&request, Id(id), &api::Row::seeded(id), Mode::Insert, false)?;
        }
        Ok(())
    }
    pub fn prepare(&self, config: api::Config) -> Result<()> {
        self.clear_all(cdk_rsx_ashroot::Limits::unbounded())?;
        let table = match config.migration_mode {
            12 => api::table::OWNED,
            20..=24 => config.migration_mode,
            _ => return Ok(()),
        };
        let n = config.migration_rows as u64;
        if config.migration_mode == 24 {
            for i in 0..n {
                let id = 1_000_000 + i;
                self.put_dispatch(
                    &api::Request {
                        table: api::table::MIG_REINDEX,
                        ..Default::default()
                    },
                    Id(id),
                    &api::Row::seeded(id),
                    Mode::Insert,
                    false,
                )?;
            }
            for i in 0..n {
                let mut row = api::Row::seeded(2_000_000 + i);
                row.has_owner = true;
                row.owner = 1_000_000 + i % n;
                self.put_dispatch(
                    &api::Request {
                        table,
                        ..Default::default()
                    },
                    Id(2_000_000 + i),
                    &row,
                    Mode::Insert,
                    false,
                )?;
            }
        } else {
            for i in 0..n {
                let id = 1_000_000 + i;
                let request = api::Request {
                    table,
                    payload: format!("payload-{id}").into_bytes(),
                    ..Default::default()
                };
                self.put_dispatch(&request, Id(id), &api::Row::seeded(id), Mode::Insert, false)?;
            }
        }
        Ok(())
    }
    fn clear_table_state<S: Spec, R: Stored>(&self) -> Result<usize>
    where
        memory::current::Handles: Location<S, R>,
    {
        self.bench
            .handles
            .write(self.access, |state: &mut State<R, S::Indexes>| {
                let n = storage::len(&state.rows);
                storage::clear(&mut state.rows, &self.bench.resources)?;
                S::clear(&mut state.indexes);
                Ok(n)
            })
    }
    fn clear_all(&self, limits: cdk_rsx_ashroot::Limits) -> Result<usize> {
        if limits.rows == 0 || limits.bytes == 0 {
            return Err(Error::Limit);
        }
        let mut count = 0;
        for table in all_tables() {
            count += dispatch!(table, self, count_table())?;
        }
        if count > limits.rows
            || count > limits.bytes / (2 * core::mem::size_of::<cdk_rsx_ashroot::RowId<Id>>())
        {
            return Err(Error::Limit);
        }
        for table in all_tables() {
            dispatch!(table, self, clear_table_state())?;
        }
        Ok(count)
    }
    fn count_table<S: Spec, R: Stored>(&self) -> Result<usize>
    where
        memory::current::Handles: Location<S, R>,
    {
        self.bench
            .handles
            .read(self.access, |state: &State<R, S::Indexes>| {
                Ok(storage::len(&state.rows))
            })
    }
    pub fn planner(
        &self,
        request: &api::Request,
        graph: &crate::graph_input::GraphInput,
    ) -> Result<api::Outcome> {
        graph::inspect_prepared(request, graph)
    }
    pub fn run(&self, request: api::Request) -> Result<api::Outcome> {
        #[cfg(feature = "minima")]
        if request.table == api::table::OWNED {
            return Ok(api::Outcome::unsupported());
        }
        let mut out = api::Outcome::default();
        match request.op {
            op::EMPTY => {}
            op::READ..=op::INDEX_ENTRIES | op::ROWS_HINT | op::LOOKUP_HINT | op::ENTRIES_HINT => {
                return dispatch!(request.table, self, read_table(&request));
            }
            op::INSERT | op::REPLACE | op::UPSERT | op::UPDATE_WITH => {
                let mode = match request.op {
                    op::INSERT => Mode::Insert,
                    op::UPSERT => Mode::Upsert,
                    _ => Mode::Replace,
                };
                let replaced = self.put_dispatch(
                    &request,
                    Id(request.key),
                    &request.row,
                    mode,
                    request.op == op::UPDATE_WITH,
                )?;
                out.changed = 1;
                out.replaced = replaced as u64;
                out.inserted = (!replaced) as u64;
            }
            op::INSERT_MANY | op::REPLACE_MANY | op::UPSERT_MANY => {
                let mode = match request.op {
                    op::INSERT_MANY => Mode::Insert,
                    op::UPSERT_MANY => Mode::Upsert,
                    _ => Mode::Replace,
                };
                #[cfg(not(any(feature = "hylix", feature = "minima")))]
                if request.table == api::table::UNIQUE {
                    return self.batch_unique(&request, mode);
                }
                return dispatch!(request.table, self, batch_table(&request, mode));
            }
            op::ATOMIC | op::ATOMIC_TRAP => {
                let source = request.rows.iter().map(|(id, row)| (*id, row)).chain(
                    request
                        .rows
                        .is_empty()
                        .then_some((request.key, &request.row)),
                );
                for (position, (id, row)) in source.enumerate() {
                    if request.fail_at != 0 && position + 1 == request.fail_at as usize {
                        panic!("direct atomic mapper refused")
                    }
                    let replaced = self
                        .put_dispatch(&request, Id(id), row, Mode::Insert, false)
                        .unwrap_or_else(|e| panic!("direct atomic failed: {e:?}"));
                    out.changed += 1;
                    out.replaced += replaced as u64;
                    out.inserted += (!replaced) as u64;
                }
                if request.op == op::ATOMIC_TRAP {
                    panic!("direct atomic intentional trap")
                }
            }
            op::REMOVE | op::REMOVE_EFFECTS | op::REMOVE_MANY | op::CLEAR_TABLE => {
                let mut result = graph::remove(self, &request)?;
                if request.op == op::REMOVE {
                    result.changed = result.deleted;
                    result.nullified = 0;
                }
                return Ok(result);
            }
            op::CLEAR_ALL => {
                out.deleted = self.clear_all(request.limits.get())? as u64;
                out.changed = out.deleted;
            }
            op::BIND => {
                let _ = Bench::bind(
                    self.access,
                    self.bench.handles.root,
                    self.bench.resources.clone(),
                )?;
            }
            op::MINIMA_ROOT => {
                #[cfg(feature = "minima")]
                return Ok(api::Outcome::scalar(
                    minima_root(self.access, self.bench.handles.root)?.is_some() as u64,
                ));
                #[cfg(not(feature = "minima"))]
                return Ok(api::Outcome::unsupported());
            }
            op::CREATE => {
                let orphan = create(self.access, &self.bench.resources)?;
                drop(orphan);
            }
            op::PLANNER | op::PLAN_ACCESSORS => return graph::inspect(self, &request),
            op::TEXT => {
                let text = cdk_rsx_ashroot::Text::<24>::new(&request.row.name)?;
                out = api::Outcome::scalar(text.len() as u64);
                for &b in text.as_bytes() {
                    out.mix(b as u64)
                }
            }
            op::KEY_CODEC => {
                let mut bytes = [0u8; 8];
                <Id as cdk_rsx_ashroot::Key>::encode(&Id(request.key), &mut bytes);
                out = api::Outcome::scalar(<Id as cdk_rsx_ashroot::Key>::decode(&bytes)?.0);
            }
            op::RESOURCE => {}
            op::PRIMITIVE_PRIMARY..=op::PRIMITIVE_GROUPED_READ => {
                return Ok(api::Outcome::unsupported());
            }
            _ => return Err(Error::InvalidKey),
        }
        Ok(out)
    }
}
fn batch_result(out: &mut api::Outcome, id: u64, result: Result<bool>) -> bool {
    match result {
        Ok(replaced) => {
            out.changed += 1;
            out.replaced += replaced as u64;
            out.inserted += (!replaced) as u64;
            true
        }
        Err(error) => {
            let failed = api::Outcome::failure(error);
            out.code = failed.code;
            out.detail = failed.detail;
            out.failed_key = Some(id);
            false
        }
    }
}
pub(super) fn all_tables() -> impl Iterator<Item = u8> {
    const TABLES: &[u8] = &[
        0,
        1,
        2,
        3,
        4,
        5,
        6,
        7,
        8,
        9,
        10,
        11,
        #[cfg(not(feature = "minima"))]
        12,
        20,
        21,
        22,
        24,
        #[cfg(not(feature = "v2"))]
        23,
        #[cfg(feature = "v2")]
        25,
        #[cfg(feature = "v2")]
        26,
    ];
    TABLES.iter().copied()
}

#[cfg(all(test, not(target_family = "wasm")))]
mod tests;
