//! Single-upgrade owner-local schema evolution with explicit source selection.
//! Targets are built privately, then all target foreign keys are validated.
//! Every failure traps; there is no journal, await or published partial state.
use crate::{
    Error, Limits, Result, RowId,
    backend::{Backend, Context, PERMIT, Resources, RowStorage, State, TableMemory},
    database::{ChildFields, ChildList, End, Memory, RootData, memory_key},
    index::Indexes,
    schema::{DatabaseSpec, I0, Next, Position, TableAt, TableSpec, Tables},
};
use cdk_rsx_collections::nyxus::Map as NativeMap;
use cdk_rsx_store::{Access, ChildSlot, Detached, ModuleRef, Scope, Upgrade};
use core::{marker::PhantomData, ops::Bound::Unbounded};

type Input<'a, S> = <<S as TableSpec>::Row as RowStorage<<S as TableSpec>::Backend>>::Input<'a>;
type Reference<S> = ModuleRef<<<S as TableSpec>::Backend as Backend<S>>::Memory>;
type Children<D> = <<D as DatabaseSpec>::Tables as Tables<D>>::Children;

// Conversion already consumed the detached owner. Preserve the original cause
// here, before Store's conversion callback can replace it with Conversion.
#[cold]
#[inline(never)]
#[track_caller]
fn fail(phase: &str, source: Option<usize>, target: Option<usize>, error: Error) -> ! {
    match (source, target) {
        (Some(source), Some(target)) => panic!(
            "Ashroot migration {phase} failed (source table {source}, target table {target}): {error:?}"
        ),
        (_, Some(target)) => {
            panic!("Ashroot migration {phase} failed (target table {target}): {error:?}")
        }
        _ => panic!("Ashroot migration {phase} failed: {error:?}"),
    }
}

/// Move unchanged primary storage and rebuild target indexes in one pass.
pub struct Reindex;
/// Borrowed source-row conversion, including engine changes. Construct target
/// inputs and use Sink only: no sibling reads, clocks, unrelated writes or
/// external effects. Rust does not prove this owner-local authoring rule.
pub struct Recode<F>(pub F);
/// Consume native rows so unchanged owned fields can move without cloning.
pub struct NativeValues<F>(pub F);
/// Move stable child owners through the SDK's linear balanced-map builder.
#[cfg(feature = "hylix")]
pub struct HylixValues<F>(pub F);
/// Make this target table empty; it consumes no source.
pub struct New;
/// Populate a newly added table from deterministic owner-local configuration.
/// The callback sees a checked insertion sink, not raw stored state or siblings.
pub struct Seed<F>(pub F);
pub struct From<O, M> {
    mapper: M,
    marker: PhantomData<fn() -> O>,
}
/// Name a source schema independently of the target position.
pub fn from<O: TableSpec, M>(mapper: M) -> From<O, M> {
    From {
        mapper,
        marker: PhantomData,
    }
}

/// One preserved primary identity. Recode must store exactly one actual target
/// owner, using Owned<Row> for Hylix rather than an inert decoded alias.
pub struct Sink<'a, 'r, S: TableSpec> {
    id: S::Key,
    state: &'a mut State<S>,
    context: &'a mut Context<'r>,
    stored: bool,
}
impl<S: TableSpec> Sink<'_, '_, S> {
    pub fn store<'s>(&mut self, input: Input<'s, S>) -> Result<()> {
        if self.stored {
            return Err(Error::Corrupt);
        }
        let row = S::Row::candidate(&input);
        S::validate(row)?;
        let delta = S::Indexes::prepare(
            &self.state.indexes,
            self.id,
            None,
            Some(row),
            &mut |_, _| Ok(true),
        )?;
        S::Indexes::commit(&mut self.state.indexes, self.id, delta);
        S::Row::put(&mut self.state.rows, self.id, input, self.context);
        self.stored = true;
        Ok(())
    }
}
/// Checked builder for one new target table. Foreign keys are deferred until
/// the complete target database exists; uniqueness and row checks are immediate.
pub struct TableSink<'a, 'r, S: TableSpec> {
    state: &'a mut State<S>,
    context: &'a mut Context<'r>,
    construction: &'a mut ConstructionBudget,
}
impl<S: TableSpec> TableSink<'_, '_, S> {
    pub fn store<'s>(&mut self, id: S::Key, input: Input<'s, S>) -> Result<()> {
        let row = S::Row::candidate(&input);
        S::validate(row)?;
        let delta = S::Row::get::<S::Key, _>(&self.state.rows, id, self.context, |old, _| {
            if old.is_some() {
                return Err(Error::DuplicatePrimary);
            }
            S::Indexes::prepare(&self.state.indexes, id, None, Some(row), &mut |_, _| {
                Ok(true)
            })
        })?;
        self.construction.reserve(1)?;
        S::Indexes::commit(&mut self.state.indexes, id, delta);
        S::Row::put(&mut self.state.rows, id, input, self.context);
        Ok(())
    }
}
/// Shared target population bound, checked before constructing each table's
/// mapped rows or storing a seed row. Mapper/backend allocations are separate.
#[doc(hidden)]
pub struct ConstructionBudget {
    rows: usize,
    limit: usize,
}
impl ConstructionBudget {
    fn reserve(&mut self, count: usize) -> Result<()> {
        let rows = self.rows.checked_add(count).ok_or(Error::Limit)?;
        if rows > self.limit {
            return Err(Error::Limit);
        }
        self.rows = rows;
        Ok(())
    }
}
mod sealed {
    pub trait Mapper<O, N> {}
    pub trait Take<D, P> {}
    pub trait Action<D, N, C> {}
    pub trait Build<O, N, C, A> {}
    pub trait Inspect<D, W> {}
}
#[doc(hidden)]
pub trait Mapper<O: TableSpec, N: TableSpec<Key = O::Key>>: sealed::Mapper<O, N> {
    fn run(
        &mut self,
        source: State<O>,
        context: &mut Context<'_>,
        limits: Limits,
    ) -> Result<State<N>>;
}
fn rebuild<S: TableSpec>(
    rows: <S::Row as RowStorage<S::Backend>>::Rows<S::Key>,
    context: &mut Context<'_>,
    limits: Limits,
) -> Result<State<S>> {
    let count = S::Row::len::<S::Key>(&rows);
    if count > limits.rows {
        return Err(Error::Limit);
    }
    let mut indexes = S::Indexes::new();
    let visited = S::Row::visit_rows::<S::Key>(
        &rows,
        (Unbounded, Unbounded),
        None,
        count,
        context,
        |id, row, _| {
            S::validate(row)?;
            let delta = S::Indexes::prepare(&indexes, id, None, Some(row), &mut |_, _| Ok(true))?;
            S::Indexes::commit(&mut indexes, id, delta);
            Ok(())
        },
    )?;
    if visited != count {
        return Err(Error::Corrupt);
    }
    Ok(State::<S> { rows, indexes })
}
impl<O, N, F> sealed::Mapper<O, N> for Recode<F>
where
    O: TableSpec,
    N: TableSpec<Key = O::Key>,
    F: FnMut(&O::Row, &mut Sink<'_, '_, N>) -> Result<()>,
{
}
impl<O, N, F> Mapper<O, N> for Recode<F>
where
    O: TableSpec,
    N: TableSpec<Key = O::Key>,
    F: FnMut(&O::Row, &mut Sink<'_, '_, N>) -> Result<()>,
{
    fn run(
        &mut self,
        mut source: State<O>,
        context: &mut Context<'_>,
        limits: Limits,
    ) -> Result<State<N>> {
        let count = O::Row::len::<O::Key>(&source.rows);
        if count > limits.rows {
            return Err(Error::Limit);
        }
        let mut target = State::<N> {
            rows: N::Row::new::<N::Key>(context)?,
            indexes: N::Indexes::new(),
        };
        let visited = O::Row::visit_rows::<O::Key>(
            &source.rows,
            (Unbounded, Unbounded),
            None,
            count,
            context,
            |id, row, context| {
                let mut sink = Sink {
                    id,
                    state: &mut target,
                    context,
                    stored: false,
                };
                (self.0)(row, &mut sink)?;
                if !sink.stored {
                    return Err(Error::Corrupt);
                }
                Ok(())
            },
        )?;
        if visited != count || N::Row::len::<N::Key>(&target.rows) != count {
            return Err(Error::Corrupt);
        }
        O::Indexes::clear(&mut source.indexes);
        O::Row::retire_rows(source.rows, context)?;
        Ok(target)
    }
}
impl<O, N> sealed::Mapper<O, N> for Reindex
where
    O: TableSpec,
    N: TableSpec<Key = O::Key, Row = O::Row, Backend = O::Backend>,
{
}
impl<O, N> Mapper<O, N> for Reindex
where
    O: TableSpec,
    N: TableSpec<Key = O::Key, Row = O::Row, Backend = O::Backend>,
{
    fn run(
        &mut self,
        mut source: State<O>,
        context: &mut Context<'_>,
        limits: Limits,
    ) -> Result<State<N>> {
        let target = rebuild::<N>(source.rows, context, limits)?;
        O::Indexes::clear(&mut source.indexes);
        Ok(target)
    }
}
impl<O, N, F> sealed::Mapper<O, N> for NativeValues<F>
where
    O: TableSpec<Backend = crate::backend::Nyxus>,
    N: TableSpec<Key = O::Key, Backend = crate::backend::Nyxus>,
    O::Row: cdk_rsx_engine_nyxus::NyxusData
        + RowStorage<crate::backend::Nyxus, Rows<O::Key> = NativeMap<O::Key, O::Row>>,
    N::Row: cdk_rsx_engine_nyxus::NyxusData
        + RowStorage<crate::backend::Nyxus, Rows<O::Key> = NativeMap<O::Key, N::Row>>,
    for<'s> N::Row: RowStorage<crate::backend::Nyxus, Input<'s> = N::Row>,
    F: FnMut(O::Row) -> Result<N::Row>,
{
}
impl<O, N, F> Mapper<O, N> for NativeValues<F>
where
    O: TableSpec<Backend = crate::backend::Nyxus>,
    N: TableSpec<Key = O::Key, Backend = crate::backend::Nyxus>,
    O::Row: cdk_rsx_engine_nyxus::NyxusData
        + RowStorage<crate::backend::Nyxus, Rows<O::Key> = NativeMap<O::Key, O::Row>>,
    N::Row: cdk_rsx_engine_nyxus::NyxusData
        + RowStorage<crate::backend::Nyxus, Rows<O::Key> = NativeMap<O::Key, N::Row>>,
    for<'s> N::Row: RowStorage<crate::backend::Nyxus, Input<'s> = N::Row>,
    F: FnMut(O::Row) -> Result<N::Row>,
{
    fn run(
        &mut self,
        mut source: State<O>,
        context: &mut Context<'_>,
        limits: Limits,
    ) -> Result<State<N>> {
        let count = source.rows.len();
        if count > limits.rows {
            return Err(Error::Limit);
        }
        let mut rows = N::Row::new::<N::Key>(context)?;
        for (id, row) in source.rows {
            N::Row::put::<N::Key>(&mut rows, id, (self.0)(row)?, context);
        }
        O::Indexes::clear(&mut source.indexes);
        if N::Row::len::<N::Key>(&rows) != count {
            return Err(Error::Corrupt);
        }
        rebuild::<N>(rows, context, limits)
    }
}
#[cfg(feature = "hylix")]
impl<O, N, F> sealed::Mapper<O, N> for HylixValues<F>
where
    O: TableSpec<Backend = crate::backend::Hylix>,
    N: TableSpec<Key = O::Key, Backend = crate::backend::Hylix>,
    O::Row: cdk_rsx_engine_hylix::HylixValue
        + RowStorage<crate::backend::Hylix, Rows<O::Key> = crate::backend::StableRows<O::Key, O::Row>>,
    N::Row: cdk_rsx_engine_hylix::HylixValue
        + RowStorage<crate::backend::Hylix, Rows<O::Key> = crate::backend::StableRows<O::Key, N::Row>>,
    F: for<'s> FnMut(
        &'s cdk_rsx_collections::hylix::ownership::Owners,
        cdk_rsx_collections::hylix::ownership::Owned<'s, O::Row>,
    ) -> Result<cdk_rsx_collections::hylix::ownership::Owned<'s, N::Row>>,
{
}
#[cfg(feature = "hylix")]
impl<O, N, F> Mapper<O, N> for HylixValues<F>
where
    O: TableSpec<Backend = crate::backend::Hylix>,
    N: TableSpec<Key = O::Key, Backend = crate::backend::Hylix>,
    O::Row: cdk_rsx_engine_hylix::HylixValue
        + RowStorage<crate::backend::Hylix, Rows<O::Key> = crate::backend::StableRows<O::Key, O::Row>>,
    N::Row: cdk_rsx_engine_hylix::HylixValue
        + RowStorage<crate::backend::Hylix, Rows<O::Key> = crate::backend::StableRows<O::Key, N::Row>>,
    F: for<'s> FnMut(
        &'s cdk_rsx_collections::hylix::ownership::Owners,
        cdk_rsx_collections::hylix::ownership::Owned<'s, O::Row>,
    ) -> Result<cdk_rsx_collections::hylix::ownership::Owned<'s, N::Row>>,
{
    fn run(
        &mut self,
        mut source: State<O>,
        context: &mut Context<'_>,
        limits: Limits,
    ) -> Result<State<N>> {
        let count = O::Row::len::<O::Key>(&source.rows);
        if count > limits.rows {
            return Err(Error::Limit);
        }
        let rows = crate::backend::stable_transform_values::<O::Key, O::Row, N::Row, _>(
            source.rows,
            &mut self.0,
        )?;
        O::Indexes::clear(&mut source.indexes);
        if N::Row::len::<N::Key>(&rows) != count {
            return Err(Error::Corrupt);
        }
        rebuild::<N>(rows, context, limits)
    }
}
/// Target-ordered actions, with no boxing or runtime registration.
#[macro_export]
macro_rules! mappers{()=>{()};($head:expr $(,$tail:expr)* $(,)?)=>{($head,$crate::mappers!($($tail),*))};}

#[doc(hidden)]
pub trait Take<D: DatabaseSpec, P: Position>: ChildList<D> + sealed::Take<D, P> {
    type Table: TableSpec<Key = D::Key>;
    fn take<'s>(
        &self,
        scope: &Scope<'s>,
    ) -> Result<Detached<'s, <<Self::Table as TableSpec>::Backend as Backend<Self::Table>>::Memory>>
    where
        <Self::Table as TableSpec>::Backend: Backend<Self::Table>;
}
impl<D, M, T> sealed::Take<D, I0> for ChildFields<M, T>
where
    D: DatabaseSpec,
    M: TableMemory,
    M::Schema: TableSpec<Key = D::Key>,
    <M::Schema as TableSpec>::Backend: Backend<M::Schema, Memory = M>,
    T: ChildList<D>,
{
}
impl<D, M, T> Take<D, I0> for ChildFields<M, T>
where
    D: DatabaseSpec,
    M: TableMemory,
    M::Schema: TableSpec<Key = D::Key>,
    <M::Schema as TableSpec>::Backend: Backend<M::Schema, Memory = M>,
    T: ChildList<D>,
{
    type Table = M::Schema;
    fn take<'s>(&self, scope: &Scope<'s>) -> Result<Detached<'s, M>> {
        self.head.take(scope)?.ok_or(Error::Corrupt)
    }
}
impl<D, M, T, P> sealed::Take<D, Next<P>> for ChildFields<M, T>
where
    D: DatabaseSpec,
    M: TableMemory,
    M::Schema: TableSpec<Key = D::Key>,
    <M::Schema as TableSpec>::Backend: Backend<M::Schema, Memory = M>,
    T: ChildList<D> + Take<D, P>,
    P: Position,
{
}
impl<D, M, T, P> Take<D, Next<P>> for ChildFields<M, T>
where
    D: DatabaseSpec,
    M: TableMemory,
    M::Schema: TableSpec<Key = D::Key>,
    <M::Schema as TableSpec>::Backend: Backend<M::Schema, Memory = M>,
    T: ChildList<D> + Take<D, P>,
    P: Position,
{
    type Table = <T as Take<D, P>>::Table;
    fn take<'s>(
        &self,
        scope: &Scope<'s>,
    ) -> Result<Detached<'s, <<Self::Table as TableSpec>::Backend as Backend<Self::Table>>::Memory>>
    where
        <Self::Table as TableSpec>::Backend: Backend<Self::Table>,
    {
        self.tail.take(scope)
    }
}

#[doc(hidden)]
pub trait Action<D: DatabaseSpec, N: TableSpec<Key = D::Key>, C: ChildList<D>>:
    sealed::Action<D, N, C>
where
    N::Backend: Backend<N>,
{
    const SOURCE: Option<usize>;
    fn apply(
        &mut self,
        source: &C,
        target: &ChildSlot<<N::Backend as Backend<N>>::Memory>,
        upgrade: &Upgrade<'_>,
        context: &mut Context<'_>,
        limits: Limits,
        construction: &mut ConstructionBudget,
    ) -> Result<()>;
}
impl<D, N, C> sealed::Action<D, N, C> for New
where
    D: DatabaseSpec,
    N: TableSpec<Key = D::Key>,
    N::Backend: Backend<N>,
    C: ChildList<D>,
{
}
impl<D, N, C> Action<D, N, C> for New
where
    D: DatabaseSpec,
    N: TableSpec<Key = D::Key>,
    N::Backend: Backend<N>,
    C: ChildList<D>,
{
    const SOURCE: Option<usize> = None;
    fn apply(
        &mut self,
        _: &C,
        target: &ChildSlot<<N::Backend as Backend<N>>::Memory>,
        upgrade: &Upgrade<'_>,
        context: &mut Context<'_>,
        _: Limits,
        _: &mut ConstructionBudget,
    ) -> Result<()> {
        target.attach(
            upgrade.scope(),
            N::Backend::create(&PERMIT, upgrade.scope(), context)?,
        )?;
        Ok(())
    }
}
impl<D, N, C, F> sealed::Action<D, N, C> for Seed<F>
where
    D: DatabaseSpec,
    N: TableSpec<Key = D::Key>,
    N::Backend: Backend<N>,
    C: ChildList<D>,
    F: FnMut(&mut TableSink<'_, '_, N>) -> Result<()>,
{
}
impl<D, N, C, F> Action<D, N, C> for Seed<F>
where
    D: DatabaseSpec,
    N: TableSpec<Key = D::Key>,
    N::Backend: Backend<N>,
    C: ChildList<D>,
    F: FnMut(&mut TableSink<'_, '_, N>) -> Result<()>,
{
    const SOURCE: Option<usize> = None;
    fn apply(
        &mut self,
        _: &C,
        target: &ChildSlot<<N::Backend as Backend<N>>::Memory>,
        upgrade: &Upgrade<'_>,
        context: &mut Context<'_>,
        _: Limits,
        construction: &mut ConstructionBudget,
    ) -> Result<()> {
        let value = N::Backend::create(&PERMIT, upgrade.scope(), context)?;
        N::Backend::write(&PERMIT, value.reference(), upgrade.scope(), |state| {
            (self.0)(&mut TableSink {
                state,
                context,
                construction,
            })
        })?;
        target.attach(upgrade.scope(), value)?;
        Ok(())
    }
}
impl<D, O, N, C, M> sealed::Action<D, N, C> for From<O, M>
where
    D: DatabaseSpec,
    O: TableSpec<Key = D::Key>,
    N: TableSpec<Key = D::Key>,
    O::Backend: Backend<O>,
    N::Backend: Backend<N>,
    D::Tables: TableAt<D, O::Position, Table = O>,
    C: ChildList<D> + Take<D, O::Position, Table = O>,
    M: Mapper<O, N>,
{
}
impl<D, O, N, C, M> Action<D, N, C> for From<O, M>
where
    D: DatabaseSpec,
    O: TableSpec<Key = D::Key>,
    N: TableSpec<Key = D::Key>,
    O::Backend: Backend<O>,
    N::Backend: Backend<N>,
    D::Tables: TableAt<D, O::Position, Table = O>,
    C: ChildList<D> + Take<D, O::Position, Table = O>,
    M: Mapper<O, N>,
{
    const SOURCE: Option<usize> = Some(O::Position::INDEX);
    fn apply(
        &mut self,
        source: &C,
        target: &ChildSlot<<N::Backend as Backend<N>>::Memory>,
        upgrade: &Upgrade<'_>,
        context: &mut Context<'_>,
        limits: Limits,
        construction: &mut ConstructionBudget,
    ) -> Result<()> {
        let source = <C as Take<D, O::Position>>::take(source, upgrade.scope())?;
        let count = O::Backend::read(&PERMIT, source.reference(), upgrade.scope(), |state| {
            Ok(O::Row::len::<O::Key>(&state.rows))
        })?;
        construction.reserve(count)?;
        let target_value = upgrade.convert(
            source,
            O::Backend::key(&PERMIT),
            N::Backend::key(&PERMIT),
            |_, old| {
                let source = Some(O::Position::INDEX);
                let target = Some(N::Position::INDEX);
                let state = O::Backend::into_state(&PERMIT, old)
                    .unwrap_or_else(|error| fail("read source", source, target, error));
                let state = self
                    .mapper
                    .run(state, context, limits)
                    .unwrap_or_else(|error| fail("map", source, target, error));
                Ok(N::Backend::from_state(&PERMIT, state)
                    .unwrap_or_else(|error| fail("store target", source, target, error)))
            },
            |_, _, _| Ok(()),
        )?;
        target.attach(upgrade.scope(), target_value)?;
        Ok(())
    }
}
#[derive(Clone, Copy)]
#[doc(hidden)]
pub struct ActionNode {
    source: Option<usize>,
    tail: Option<&'static ActionNode>,
}
#[doc(hidden)]
pub trait Build<O: DatabaseSpec, N: DatabaseSpec<Key = O::Key>, C: ChildList<O>, A>:
    ChildList<N> + sealed::Build<O, N, C, A>
{
    const ACTIONS: Option<ActionNode>;
    fn build(
        &self,
        source: &C,
        upgrade: &Upgrade<'_>,
        actions: &mut A,
        context: &mut Context<'_>,
        limits: Limits,
        construction: &mut ConstructionBudget,
    ) -> Result<()>;
}
impl<O: DatabaseSpec, N: DatabaseSpec<Key = O::Key>, C: ChildList<O>> sealed::Build<O, N, C, ()>
    for End
{
}
impl<O: DatabaseSpec, N: DatabaseSpec<Key = O::Key>, C: ChildList<O>> Build<O, N, C, ()> for End {
    const ACTIONS: Option<ActionNode> = None;
    fn build(
        &self,
        _: &C,
        _: &Upgrade<'_>,
        _: &mut (),
        _: &mut Context<'_>,
        _: Limits,
        _: &mut ConstructionBudget,
    ) -> Result<()> {
        Ok(())
    }
}
impl<O, N, C, M, T, A, R> sealed::Build<O, N, C, (A, R)> for ChildFields<M, T>
where
    O: DatabaseSpec,
    N: DatabaseSpec<Key = O::Key>,
    C: ChildList<O>,
    M: TableMemory,
    M::Schema: TableSpec<Key = O::Key>,
    <M::Schema as TableSpec>::Backend: Backend<M::Schema, Memory = M>,
    T: ChildList<N> + Build<O, N, C, R>,
    A: Action<O, M::Schema, C>,
{
}
impl<O, N, C, M, T, A, R> Build<O, N, C, (A, R)> for ChildFields<M, T>
where
    O: DatabaseSpec,
    N: DatabaseSpec<Key = O::Key>,
    C: ChildList<O>,
    M: TableMemory,
    M::Schema: TableSpec<Key = O::Key>,
    <M::Schema as TableSpec>::Backend: Backend<M::Schema, Memory = M>,
    T: ChildList<N> + Build<O, N, C, R>,
    A: Action<O, M::Schema, C>,
{
    const ACTIONS: Option<ActionNode> = Some(ActionNode {
        source: A::SOURCE,
        tail: <T as Build<O, N, C, R>>::ACTIONS.as_ref(),
    });
    fn build(
        &self,
        source: &C,
        upgrade: &Upgrade<'_>,
        actions: &mut (A, R),
        context: &mut Context<'_>,
        limits: Limits,
        construction: &mut ConstructionBudget,
    ) -> Result<()> {
        actions
            .0
            .apply(source, &self.head, upgrade, context, limits, construction)
            .unwrap_or_else(|error| {
                fail(
                    "build",
                    A::SOURCE,
                    Some(<M::Schema as TableSpec>::Position::INDEX),
                    error,
                )
            });
        self.tail.build(
            source,
            upgrade,
            &mut actions.1,
            context,
            limits,
            construction,
        )
    }
}
const fn valid_sources(
    first: Option<&ActionNode>,
    source_count: usize,
    target_count: usize,
) -> bool {
    let mut current = first;
    let mut count = 0;
    while let Some(node) = current {
        if let Some(source) = node.source {
            if source >= source_count {
                return false;
            }
            let mut prior = first;
            let mut index = 0;
            while index < count {
                let previous = match prior {
                    Some(previous) => previous,
                    None => return false,
                };
                if let Some(old) = previous.source
                    && old == source
                {
                    return false;
                }
                prior = previous.tail;
                index += 1;
            }
        }
        current = node.tail;
        count += 1;
    }
    count == target_count
}
#[doc(hidden)]
pub trait Inspect<D: DatabaseSpec, W: ChildList<D>>: ChildList<D> + sealed::Inspect<D, W> {
    fn count(handles: &Self::Handles, access: &impl Access) -> Result<usize>;
    fn validate(
        handles: &Self::Handles,
        all: &W::Handles,
        access: &impl Access,
        context: &mut Context<'_>,
        budget: &mut ValidationBudget,
    ) -> Result<()>;
}
#[doc(hidden)]
pub struct ValidationBudget {
    rows: usize,
    edges: usize,
    limits: Limits,
}
impl<D: DatabaseSpec, W: ChildList<D>> sealed::Inspect<D, W> for End {}
impl<D: DatabaseSpec, W: ChildList<D>> Inspect<D, W> for End {
    fn count(_: &(), _: &impl Access) -> Result<usize> {
        Ok(0)
    }
    fn validate(
        _: &(),
        _: &W::Handles,
        _: &impl Access,
        _: &mut Context<'_>,
        _: &mut ValidationBudget,
    ) -> Result<()> {
        Ok(())
    }
}
impl<D, W, M, T> sealed::Inspect<D, W> for ChildFields<M, T>
where
    D: DatabaseSpec,
    W: ChildList<D>,
    M: TableMemory,
    M::Schema: TableSpec<Key = D::Key>,
    <M::Schema as TableSpec>::Backend: Backend<M::Schema, Memory = M>,
    T: ChildList<D> + Inspect<D, W>,
{
}
impl<D, W, M, T> Inspect<D, W> for ChildFields<M, T>
where
    D: DatabaseSpec,
    W: ChildList<D>,
    M: TableMemory,
    M::Schema: TableSpec<Key = D::Key>,
    <M::Schema as TableSpec>::Backend: Backend<M::Schema, Memory = M>,
    T: ChildList<D> + Inspect<D, W>,
{
    fn count(handles: &Self::Handles, access: &impl Access) -> Result<usize> {
        let head = <M::Schema as TableSpec>::Backend::read(&PERMIT, handles.0, access, |state| {
            Ok(<M::Schema as TableSpec>::Row::len(&state.rows))
        })?;
        head.checked_add(T::count(&handles.1, access)?)
            .ok_or(Error::Limit)
    }
    fn validate(
        handles: &Self::Handles,
        all: &W::Handles,
        access: &impl Access,
        context: &mut Context<'_>,
        budget: &mut ValidationBudget,
    ) -> Result<()> {
        validate_table::<D, M::Schema, W>(handles.0, all, access, context, budget).unwrap_or_else(
            |error| {
                fail(
                    "validate",
                    None,
                    Some(<M::Schema as TableSpec>::Position::INDEX),
                    error,
                )
            },
        );
        T::validate(&handles.1, all, access, context, budget)
    }
}
fn validate_table<D, S, W>(
    reference: Reference<S>,
    all: &W::Handles,
    access: &impl Access,
    context: &mut Context<'_>,
    budget: &mut ValidationBudget,
) -> Result<()>
where
    D: DatabaseSpec,
    S: TableSpec<Key = D::Key>,
    S::Backend: Backend<S>,
    W: ChildList<D>,
{
    S::Backend::read(&PERMIT, reference, access, |state| {
        let count = S::Row::len(&state.rows);
        budget.rows = budget.rows.checked_add(count).ok_or(Error::Limit)?;
        if budget.rows > budget.limits.rows {
            return Err(Error::Limit);
        }
        let foreign = S::Indexes::METADATA
            .iter()
            .filter(|index| index.target.is_some())
            .count();
        budget.edges = budget
            .edges
            .checked_add(count.checked_mul(foreign).ok_or(Error::Limit)?)
            .ok_or(Error::Limit)?;
        if budget.edges > budget.limits.edges {
            return Err(Error::Limit);
        }
        if count == 0 || foreign == 0 {
            return Ok(());
        }
        if foreign
            .checked_mul(core::mem::size_of::<(usize, crate::DeleteRule, D::Key)>())
            .ok_or(Error::Limit)?
            > budget.limits.bytes
        {
            return Err(Error::Limit);
        }
        let mut references = Vec::new();
        references
            .try_reserve_exact(foreign)
            .map_err(|_| Error::Resource)?;
        let visited = S::Row::visit_rows(
            &state.rows,
            (Unbounded, Unbounded),
            None,
            count,
            context,
            |_, row, context| {
                references.clear();
                S::Indexes::references(row, &mut references)?;
                if references.len() > foreign {
                    return Err(Error::Corrupt);
                }
                for &(table, _, key) in &references {
                    if !W::exists(all, access, RowId { table, key }, context)? {
                        return Err(Error::MissingParent { table });
                    }
                }
                Ok(())
            },
        )?;
        if visited != count {
            return Err(Error::Corrupt);
        }
        Ok(())
    })
}
/// Convert in one synchronous upgrade. Target-ordered actions name old source
/// schemas with From or create empty tables with New. Unselected source tables
/// retire only after target validation. A source cannot be selected twice.
/// Every failure traps; caught native panic is not rollback.
pub fn migrate<'s, O, N, A>(
    upgrade: &Upgrade<'s>,
    source: Detached<'s, Memory<O>>,
    resources: &Resources,
    actions: A,
    limits: Limits,
) -> Detached<'s, Memory<N>>
where
    O: DatabaseSpec,
    N: DatabaseSpec<Key = O::Key>,
    Children<O>: Inspect<O, Children<O>>,
    Children<N>: Build<O, N, Children<O>, A> + Inspect<N, Children<N>>,
{
    let () = const { <O::Tables as Tables<O>>::CHECK };
    let () = const { <N::Tables as Tables<N>>::CHECK };
    let () = const {
        assert!(
            valid_sources(
                <Children<N> as Build<O, N, Children<O>, A>>::ACTIONS.as_ref(),
                <O::Tables as Tables<O>>::METADATA.len(),
                <N::Tables as Tables<N>>::METADATA.len()
            ),
            "migration sources must be unique and cover every target"
        );
    };
    try_migrate(upgrade, source, resources, actions, limits)
        .unwrap_or_else(|error| fail("prepare", None, None, error))
}
fn try_migrate<'s, O, N, A>(
    upgrade: &Upgrade<'s>,
    source: Detached<'s, Memory<O>>,
    resources: &Resources,
    mut actions: A,
    limits: Limits,
) -> Result<Detached<'s, Memory<N>>>
where
    O: DatabaseSpec,
    N: DatabaseSpec<Key = O::Key>,
    Children<O>: Inspect<O, Children<O>>,
    Children<N>: Build<O, N, Children<O>, A> + Inspect<N, Children<N>>,
{
    if limits.rows == 0 || limits.bytes == 0 {
        return Err(Error::Limit);
    }
    let reference = source.reference();
    {
        let old = reference.read(upgrade.scope(), memory_key::<O>())?;
        old.healthy()?;
        #[cfg(feature = "minima")]
        if let Some(root) = &old.minima {
            let supplied = resources.minima.as_ref().ok_or(Error::Resource)?;
            if !supplied
                .storage
                .try_borrow()
                .map_err(|_| Error::Resource)?
                .same_root(root)
            {
                return Err(Error::Resource);
            }
        }
    }
    {
        let children = reference.children(upgrade.scope(), memory_key::<O>())?;
        let handles = children.bind(upgrade.scope())?;
        if <Children<O> as Inspect<O, Children<O>>>::count(&handles, upgrade.scope())? > limits.rows
        {
            return Err(Error::Limit);
        }
    }
    Ok(upgrade.convert(
        source,
        memory_key::<O>(),
        memory_key::<N>(),
        |_, old| {
            old.healthy()
                .unwrap_or_else(|error| fail("read source", None, None, error));
            Ok(RootData::new(resources))
        },
        |upgrade, old, new| {
            let mut context = Context::new(resources);
            let mut construction = ConstructionBudget {
                rows: 0,
                limit: limits.rows,
            };
            new.build(
                old,
                upgrade,
                &mut actions,
                &mut context,
                limits,
                &mut construction,
            )
            .unwrap_or_else(|error| fail("build", None, None, error));
            let handles = new
                .bind(upgrade.scope())
                .unwrap_or_else(|error| fail("bind target", None, None, error));
            let mut budget = ValidationBudget {
                rows: 0,
                edges: 0,
                limits,
            };
            <Children<N> as Inspect<N, Children<N>>>::validate(
                &handles,
                &handles,
                upgrade.scope(),
                &mut context,
                &mut budget,
            )
            .unwrap_or_else(|error| fail("validate", None, None, error));
            Ok(())
        },
    )?)
}
