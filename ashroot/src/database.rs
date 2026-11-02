//! Closed private table ownership and synchronous mutation coordination.
use crate::{
    Error, Limits, Result, RowId,
    backend::{Backend, Context, PERMIT, Resources, RowStorage, State, TableMemory},
    index::{Definition, IndexAt, IndexView, Indexes, OrderedDefinition, Projection},
    planner::{Dependent, Graph},
    schema::{DatabaseSpec, I0, Next, Position, TableAt, TableSpec, Tables},
};
use cdk_rsx_engine_nyxus::NyxusData;
use cdk_rsx_store::{Access, ChildSlot, Detached, Identity, ModuleChildren, ModuleRef, Scope};

#[derive(NyxusData)]
pub struct RootData {
    #[cfg(not(target_family = "wasm"))]
    poisoned: bool,
    #[cfg(feature = "minima")]
    pub(crate) minima: Option<cdk_rsx_engine_minima::Root>,
}
impl RootData {
    pub(crate) fn new(_resources: &Resources) -> Self {
        Self {
            #[cfg(not(target_family = "wasm"))]
            poisoned: false,
            #[cfg(feature = "minima")]
            minima: _resources.minima.as_ref().map(|p| p.root.clone()),
        }
    }
    pub(crate) fn healthy(&self) -> Result<()> {
        #[cfg(not(target_family = "wasm"))]
        if self.poisoned {
            return Err(Error::Corrupt);
        }
        Ok(())
    }
    fn begin(&mut self) {
        #[cfg(not(target_family = "wasm"))]
        {
            self.poisoned = true;
        }
    }
    fn finish(&mut self) {
        #[cfg(not(target_family = "wasm"))]
        {
            self.poisoned = false;
        }
    }
}

/// Empty tail and owning cons groups are private, closed attachment structures.
#[doc(hidden)]
pub struct End;
impl Default for End {
    fn default() -> Self {
        Self
    }
}
// SAFETY: contains no ownership fields.
unsafe impl ModuleChildren for End {
    unsafe fn bind_owner(&self, _: Identity) -> cdk_rsx_store::Result<()> {
        Ok(())
    }
}
unsafe impl cdk_rsx_memory_abi::CatalogGroup for End {}

#[doc(hidden)]
pub struct ChildFields<M: cdk_rsx_store::ModuleMemory, T> {
    pub(crate) head: ChildSlot<M>,
    pub(crate) tail: T,
}
impl<M: cdk_rsx_store::ModuleMemory, T: Default> Default for ChildFields<M, T> {
    fn default() -> Self {
        Self {
            head: Default::default(),
            tail: Default::default(),
        }
    }
}
// SAFETY: both fields are accounted closed attachments and never move out.
unsafe impl<M: cdk_rsx_store::ModuleMemory, T: ModuleChildren> ModuleChildren
    for ChildFields<M, T>
{
    unsafe fn bind_owner(&self, owner: Identity) -> cdk_rsx_store::Result<()> {
        unsafe {
            self.head.bind_owner(owner)?;
            self.tail.bind_owner(owner)
        }
    }
}
unsafe impl<M: cdk_rsx_store::ModuleMemory, T: cdk_rsx_memory_abi::CatalogGroup>
    cdk_rsx_memory_abi::CatalogGroup for ChildFields<M, T>
{
}

pub type Children<S, T> = ChildFields<<<S as TableSpec>::Backend as Backend<S>>::Memory, T>;

type TableReference<S> = ModuleRef<<<S as TableSpec>::Backend as Backend<S>>::Memory>;

#[doc(hidden)]
pub struct PreparedChange<S: TableSpec> {
    key: S::Key,
    delta: <S::Indexes as Indexes<S>>::Delta,
    indices: Vec<usize>,
}

// This helper carries schema types only in transient static dispatch. The
// retained child group contains exactly ChildSlot<M> and its owning tail.
struct Head<S>(core::marker::PhantomData<fn() -> S>);
impl<S: TableSpec> Head<S>
where
    S::Backend: Backend<S>,
{
    fn position() -> usize {
        S::Position::INDEX
    }
    fn create<'s>(
        slot: &ChildSlot<<S::Backend as Backend<S>>::Memory>,
        scope: &Scope<'s>,
        context: &mut Context<'_>,
    ) -> Result<TableReference<S>> {
        let child = S::Backend::create(&PERMIT, scope, context)?;
        let reference = child.reference();
        slot.attach(scope, child)?;
        Ok(reference)
    }
    fn exists<A: Access>(
        reference: TableReference<S>,
        access: &A,
        key: S::Key,
        context: &mut Context<'_>,
    ) -> Result<bool> {
        S::Backend::read(&PERMIT, reference, access, |state| {
            S::Row::get(&state.rows, key, context, |row, _context| Ok(row.is_some()))
        })
    }
    fn incoming<A: Access>(
        reference: TableReference<S>,
        access: &A,
        row: RowId<S::Key>,
        visit: &mut impl FnMut(Dependent<S::Key>) -> Result<()>,
    ) -> Result<()> {
        for (index, meta) in S::Indexes::METADATA.iter().enumerate() {
            if let Some(target) = meta.target
                && target.position == row.table
            {
                S::Backend::read(&PERMIT, reference, access, |state| {
                    S::Indexes::incoming(&state.indexes, index, row.key, |key| {
                        visit(Dependent {
                            index,
                            row: RowId {
                                table: S::Position::INDEX as usize,
                                key,
                            },
                            rule: target.rule,
                        })
                    })
                })?;
            }
        }
        Ok(())
    }
    fn erase(
        reference: TableReference<S>,
        scope: &Scope<'_>,
        key: S::Key,
        context: &mut Context<'_>,
    ) -> Result<()> {
        let delta = S::Backend::read(&PERMIT, reference, scope, |state| {
            S::Row::get(&state.rows, key, context, |old, _context| {
                let old = old.ok_or(Error::Corrupt)?;
                S::Indexes::prepare(&state.indexes, key, Some(old), None, &mut |_, _| Ok(true))
            })
        })?;
        S::Backend::write(&PERMIT, reference, scope, |state| {
            S::Indexes::commit(&mut state.indexes, key, delta);
            S::Row::remove(&mut state.rows, key, context);
            Ok(())
        })
    }
    fn prepare_nulls<A: Access>(
        reference: TableReference<S>,
        access: &A,
        edits: &[crate::planner::Nullify<S::Key>],
        deleted: &std::collections::BTreeSet<RowId<S::Key>>,
        context: &mut Context<'_>,
        budget: &mut usize,
        limits: Limits,
        check: &mut impl FnMut(RowId<S::Key>, &mut Context<'_>) -> Result<bool>,
    ) -> Result<Vec<PreparedChange<S>>> {
        let mut selected = edits
            .iter()
            .filter(|edit| edit.row.table == S::Position::INDEX)
            .peekable();
        if selected.peek().is_none() {
            return Ok(Vec::new());
        }
        let count = edits
            .iter()
            .filter(|edit| edit.row.table == S::Position::INDEX)
            .count();
        let extra = count
            .checked_mul(
                core::mem::size_of::<PreparedChange<S>>()
                    .checked_mul(2)
                    .ok_or(Error::Limit)?
                    + core::mem::size_of::<usize>(),
            )
            .ok_or(Error::Limit)?
            .checked_add(
                (count + deleted.len())
                    .checked_mul(core::mem::size_of::<S::Key>())
                    .ok_or(Error::Limit)?,
            )
            .ok_or(Error::Limit)?;
        *budget = budget.checked_add(extra).ok_or(Error::Limit)?;
        if *budget > limits.bytes {
            return Err(Error::Limit);
        }
        let mut affected: std::collections::BTreeSet<S::Key> = deleted
            .iter()
            .filter(|row| row.table == S::Position::INDEX)
            .map(|row| row.key)
            .collect();
        for edit in edits
            .iter()
            .filter(|edit| edit.row.table == S::Position::INDEX)
        {
            affected.insert(edit.row.key);
        }
        let mut changes = Vec::new();
        while let Some(edit) = selected.next() {
            let key = edit.row.key;
            let mut indices = vec![edit.index];
            while selected.peek().is_some_and(|next| next.row.key == key) {
                indices.push(selected.next().unwrap().index);
            }
            let delta = S::Backend::read(&PERMIT, reference, access, |state| {
                S::Row::get(&state.rows, key, context, |old, context| {
                    let old = old.ok_or(Error::Corrupt)?;
                    S::Indexes::preview_nulls(old, &indices, |new| {
                        S::validate(new)?;
                        S::Indexes::prepare_batch(
                            &state.indexes,
                            key,
                            Some(old),
                            Some(new),
                            &mut |table, key| check(RowId { table, key }, context),
                            &affected,
                        )
                    })
                })
            })?;
            changes.push(PreparedChange {
                key,
                delta,
                indices,
            });
        }
        S::Backend::read(&PERMIT, reference, access, |state| {
            S::Indexes::validate_batch(
                &state.indexes,
                changes.iter().map(|change| (change.key, change.delta)),
            )
        })?;
        Ok(changes)
    }
    fn remove_null_old(
        reference: TableReference<S>,
        scope: &Scope<'_>,
        changes: &[PreparedChange<S>],
    ) -> Result<()> {
        if changes.is_empty() {
            return Ok(());
        }
        S::Backend::write(&PERMIT, reference, scope, |state| {
            for change in changes {
                S::Indexes::remove_batch_old(&mut state.indexes, change.key, change.delta);
            }
            Ok(())
        })
    }
    fn apply_nulls(
        reference: TableReference<S>,
        scope: &Scope<'_>,
        changes: Vec<PreparedChange<S>>,
        context: &mut Context<'_>,
    ) -> Result<usize> {
        if changes.is_empty() {
            return Ok(0);
        }
        let count = changes.len();
        S::Backend::write(&PERMIT, reference, scope, |state| {
            for change in changes {
                S::Row::edit(&mut state.rows, change.key, context, |row| {
                    S::Indexes::clear_nulls(row, &change.indices)
                });
                S::Indexes::commit_batch_new(&mut state.indexes, change.key, change.delta);
            }
            Ok(())
        })?;
        Ok(count)
    }
    fn keys<A: Access>(
        reference: TableReference<S>,
        access: &A,
        context: &mut Context<'_>,
        limit: usize,
        out: &mut Vec<RowId<S::Key>>,
    ) -> Result<()> {
        let mut keys = Vec::new();
        let remaining = limit.checked_sub(out.len()).ok_or(Error::Limit)?;
        S::Backend::read(&PERMIT, reference, access, |state| {
            S::Row::keys(&state.rows, context, remaining, &mut keys)
        })?;
        out.extend(keys.into_iter().map(|key| RowId {
            table: S::Position::INDEX as usize,
            key,
        }));
        Ok(())
    }
}

/// Infrastructure-only recursion over the private owning child group.
#[doc(hidden)]
pub trait ChildList<D: DatabaseSpec>: ModuleChildren + cdk_rsx_memory_abi::CatalogGroup {
    type Handles: Clone;
    type Changes: Default;
    fn prepare_nulls<A: Access>(
        handles: &Self::Handles,
        access: &A,
        edits: &[crate::planner::Nullify<D::Key>],
        deleted: &std::collections::BTreeSet<RowId<D::Key>>,
        context: &mut Context<'_>,
        budget: &mut usize,
        limits: Limits,
        check: &mut impl FnMut(RowId<D::Key>, &mut Context<'_>) -> Result<bool>,
    ) -> Result<Self::Changes>;
    fn remove_null_old(
        handles: &Self::Handles,
        scope: &Scope<'_>,
        changes: &Self::Changes,
    ) -> Result<()>;
    fn apply_nulls(
        handles: &Self::Handles,
        scope: &Scope<'_>,
        changes: Self::Changes,
        context: &mut Context<'_>,
    ) -> Result<usize>;
    fn create(&self, scope: &Scope<'_>, context: &mut Context<'_>) -> Result<Self::Handles>;
    fn bind<A: Access>(&self, access: &A) -> Result<Self::Handles>;
    fn exists<A: Access>(
        handles: &Self::Handles,
        access: &A,
        row: RowId<D::Key>,
        context: &mut Context<'_>,
    ) -> Result<bool>;
    fn incoming<A: Access>(
        handles: &Self::Handles,
        access: &A,
        row: RowId<D::Key>,
        visit: &mut impl FnMut(Dependent<D::Key>) -> Result<()>,
    ) -> Result<()>;
    fn erase(
        handles: &Self::Handles,
        scope: &Scope<'_>,
        row: RowId<D::Key>,
        context: &mut Context<'_>,
    ) -> Result<()>;
    fn keys<A: Access>(
        handles: &Self::Handles,
        access: &A,
        context: &mut Context<'_>,
        limit: usize,
        out: &mut Vec<RowId<D::Key>>,
    ) -> Result<()>;
}
impl<D: DatabaseSpec> ChildList<D> for End {
    type Handles = ();
    type Changes = ();
    fn prepare_nulls<A: Access>(
        _: &(),
        _: &A,
        _: &[crate::planner::Nullify<D::Key>],
        _: &std::collections::BTreeSet<RowId<D::Key>>,
        _: &mut Context<'_>,
        _: &mut usize,
        _: Limits,
        _: &mut impl FnMut(RowId<D::Key>, &mut Context<'_>) -> Result<bool>,
    ) -> Result<()> {
        Ok(())
    }
    fn remove_null_old(_: &(), _: &Scope<'_>, _: &()) -> Result<()> {
        Ok(())
    }
    fn apply_nulls(_: &(), _: &Scope<'_>, _: (), _: &mut Context<'_>) -> Result<usize> {
        Ok(0)
    }
    fn create(&self, _: &Scope<'_>, _: &mut Context<'_>) -> Result<()> {
        Ok(())
    }
    fn bind<A: Access>(&self, _: &A) -> Result<()> {
        Ok(())
    }
    fn exists<A: Access>(_: &(), _: &A, _: RowId<D::Key>, _: &mut Context<'_>) -> Result<bool> {
        Err(Error::Corrupt)
    }
    fn incoming<A: Access>(
        _: &(),
        _: &A,
        _: RowId<D::Key>,
        _: &mut impl FnMut(Dependent<D::Key>) -> Result<()>,
    ) -> Result<()> {
        Ok(())
    }
    fn erase(_: &(), _: &Scope<'_>, _: RowId<D::Key>, _: &mut Context<'_>) -> Result<()> {
        Err(Error::Corrupt)
    }
    fn keys<A: Access>(
        _: &(),
        _: &A,
        _: &mut Context<'_>,
        _: usize,
        _: &mut Vec<RowId<D::Key>>,
    ) -> Result<()> {
        Ok(())
    }
}
impl<D, M, T> ChildList<D> for ChildFields<M, T>
where
    D: DatabaseSpec,
    M: TableMemory,
    M::Schema: TableSpec<Key = D::Key>,
    <M::Schema as TableSpec>::Backend: Backend<M::Schema, Memory = M>,
    T: ChildList<D>,
{
    type Handles = (ModuleRef<M>, T::Handles);
    type Changes = (Vec<PreparedChange<M::Schema>>, T::Changes);
    fn prepare_nulls<A: Access>(
        handles: &Self::Handles,
        access: &A,
        edits: &[crate::planner::Nullify<D::Key>],
        deleted: &std::collections::BTreeSet<RowId<D::Key>>,
        context: &mut Context<'_>,
        budget: &mut usize,
        limits: Limits,
        check: &mut impl FnMut(RowId<D::Key>, &mut Context<'_>) -> Result<bool>,
    ) -> Result<Self::Changes> {
        Ok((
            Head::<M::Schema>::prepare_nulls(
                handles.0, access, edits, deleted, context, budget, limits, check,
            )?,
            T::prepare_nulls(
                &handles.1, access, edits, deleted, context, budget, limits, check,
            )?,
        ))
    }
    fn remove_null_old(
        handles: &Self::Handles,
        scope: &Scope<'_>,
        changes: &Self::Changes,
    ) -> Result<()> {
        Head::<M::Schema>::remove_null_old(handles.0, scope, &changes.0)?;
        T::remove_null_old(&handles.1, scope, &changes.1)
    }
    fn apply_nulls(
        handles: &Self::Handles,
        scope: &Scope<'_>,
        changes: Self::Changes,
        context: &mut Context<'_>,
    ) -> Result<usize> {
        let own = Head::<M::Schema>::apply_nulls(handles.0, scope, changes.0, context)?;
        Ok(own + T::apply_nulls(&handles.1, scope, changes.1, context)?)
    }
    fn create(&self, scope: &Scope<'_>, context: &mut Context<'_>) -> Result<Self::Handles> {
        let reference = Head::<M::Schema>::create(&self.head, scope, context)?;
        Ok((reference, self.tail.create(scope, context)?))
    }
    fn bind<A: Access>(&self, access: &A) -> Result<Self::Handles> {
        Ok((
            self.head.reference(access)?.ok_or(Error::Corrupt)?,
            self.tail.bind(access)?,
        ))
    }
    fn exists<A: Access>(
        handles: &Self::Handles,
        access: &A,
        row: RowId<D::Key>,
        context: &mut Context<'_>,
    ) -> Result<bool> {
        if row.table == Head::<M::Schema>::position() {
            Head::<M::Schema>::exists(handles.0, access, row.key, context)
        } else {
            T::exists(&handles.1, access, row, context)
        }
    }
    fn incoming<A: Access>(
        handles: &Self::Handles,
        access: &A,
        row: RowId<D::Key>,
        visit: &mut impl FnMut(Dependent<D::Key>) -> Result<()>,
    ) -> Result<()> {
        Head::<M::Schema>::incoming(handles.0, access, row, visit)?;
        T::incoming(&handles.1, access, row, visit)
    }
    fn erase(
        handles: &Self::Handles,
        scope: &Scope<'_>,
        row: RowId<D::Key>,
        context: &mut Context<'_>,
    ) -> Result<()> {
        if row.table == Head::<M::Schema>::position() {
            Head::<M::Schema>::erase(handles.0, scope, row.key, context)
        } else {
            T::erase(&handles.1, scope, row, context)
        }
    }
    fn keys<A: Access>(
        handles: &Self::Handles,
        access: &A,
        context: &mut Context<'_>,
        limit: usize,
        out: &mut Vec<RowId<D::Key>>,
    ) -> Result<()> {
        Head::<M::Schema>::keys(handles.0, access, context, limit, out)?;
        T::keys(&handles.1, access, context, limit, out)
    }
}

// Typed lookup is implemented against the actual recursive handle list below.
pub trait Find<D: DatabaseSpec, P: Position>: ChildList<D> {
    type Table: TableSpec<Key = D::Key>;
    fn find(handles: &Self::Handles) -> TableReference<Self::Table>
    where
        <Self::Table as TableSpec>::Backend: Backend<Self::Table>;
}
impl<D, M, T> Find<D, I0> for ChildFields<M, T>
where
    D: DatabaseSpec,
    M: TableMemory,
    M::Schema: TableSpec<Key = D::Key>,
    <M::Schema as TableSpec>::Backend: Backend<M::Schema, Memory = M>,
    T: ChildList<D>,
{
    type Table = M::Schema;
    fn find(handles: &Self::Handles) -> TableReference<Self::Table> {
        handles.0
    }
}
impl<D, M, T, P> Find<D, Next<P>> for ChildFields<M, T>
where
    D: DatabaseSpec,
    M: TableMemory,
    M::Schema: TableSpec<Key = D::Key>,
    <M::Schema as TableSpec>::Backend: Backend<M::Schema, Memory = M>,
    T: ChildList<D> + Find<D, P>,
    P: Position,
    <T as Find<D, P>>::Table: TableSpec,
    <<T as Find<D, P>>::Table as TableSpec>::Backend: Backend<<T as Find<D, P>>::Table>,
{
    type Table = <T as Find<D, P>>::Table;
    fn find(handles: &Self::Handles) -> TableReference<Self::Table> {
        T::find(&handles.1)
    }
}

#[doc(hidden)]
pub trait RuntimeTables<D: DatabaseSpec>: Tables<D> {
    type Children: ChildList<D>;
}
#[doc(hidden)]
pub trait RuntimeChain<D: DatabaseSpec>: crate::schema::TableChain<D> {
    type Children: ChildList<D>;
}
impl<D: DatabaseSpec> RuntimeChain<D> for crate::schema::Nil {
    type Children = End;
}
impl<D, S, T> RuntimeChain<D> for crate::schema::Cons<S, T>
where
    D: DatabaseSpec,
    S: TableSpec<Key = D::Key>,
    S::Backend: Backend<S>,
    T: RuntimeChain<D>,
{
    type Children = Children<S, T::Children>;
}
impl<D, L, const N: usize> RuntimeTables<D> for crate::schema::List<L, N>
where
    D: DatabaseSpec,
    L: RuntimeChain<D>,
{
    type Children = L::Children;
}

// Keep the reflected declaration's child argument concrete. The pinned
// reflection MVP does not normalize an associated child projection inside the
// Declaration witness, even when ordinary Rust resolves the associated type.
#[cdk_rsx_store::memory(owner=crate::database,data=RootData,children=C,dependencies=[D::POLICY,crate::POLICY])]
pub struct Memory<D: DatabaseSpec, C: ModuleChildren = Child<D>>;

pub(crate) fn memory_key<D: DatabaseSpec>() -> &'static cdk_rsx_store::MemoryKey<Memory<D>>
where
    D::Tables: RuntimeTables<D>,
{
    &Memory::<D>::KEY
}

type Child<D> = <<D as DatabaseSpec>::Tables as RuntimeTables<D>>::Children;
type Handles<D> = <Child<D> as ChildList<D>>::Handles;
type Input<'a, S> = <<S as TableSpec>::Row as RowStorage<<S as TableSpec>::Backend>>::Input<'a>;

#[cfg(not(target_family = "wasm"))]
struct FailureGuard<F: FnOnce()>(Option<F>);
#[cfg(not(target_family = "wasm"))]
impl<F: FnOnce()> Drop for FailureGuard<F> {
    fn drop(&mut self) {
        if let Some(fail) = self.0.take() {
            fail();
        }
    }
}

/// Bound transient services over one private database ownership tree.
pub struct Database<D: DatabaseSpec>
where
    D::Tables: RuntimeTables<D>,
{
    root: ModuleRef<Memory<D>>,
    handles: Handles<D>,
    resources: Resources,
}
impl<D: DatabaseSpec> Clone for Database<D>
where
    D::Tables: RuntimeTables<D>,
{
    fn clone(&self) -> Self {
        Self {
            root: self.root,
            handles: self.handles.clone(),
            resources: self.resources.clone(),
        }
    }
}

#[derive(Clone, Copy)]
enum WriteMode {
    Insert,
    Replace,
    Upsert,
}

impl<D: DatabaseSpec> Database<D>
where
    D::Tables: RuntimeTables<D>,
{
    pub fn create<'s>(scope: &Scope<'s>, resources: &Resources) -> Result<Detached<'s, Memory<D>>> {
        let () = const { <D::Tables as Tables<D>>::CHECK };
        let root = scope.create(&Memory::<D>::KEY, RootData::new(resources))?;
        let reference = root.reference();
        let children = reference.children(scope, &Memory::<D>::KEY)?;
        children.create(scope, &mut Context::new(resources))?;
        Ok(root)
    }
    pub fn bind<A: Access>(
        access: &A,
        reference: ModuleRef<Memory<D>>,
        resources: Resources,
    ) -> Result<Self> {
        let () = const { <D::Tables as Tables<D>>::CHECK };
        let data = reference.read(access, &Memory::<D>::KEY)?;
        data.healthy()?;
        #[cfg(feature = "minima")]
        if let Some(root) = &data.minima {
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
        drop(data);
        let handles = reference
            .children(access, &Memory::<D>::KEY)?
            .bind(access)?;
        Ok(Self {
            root: reference,
            handles,
            resources,
        })
    }
    #[cfg(feature = "minima")]
    pub fn minima_root<A: Access>(
        access: &A,
        reference: ModuleRef<Memory<D>>,
    ) -> Result<Option<cdk_rsx_engine_minima::Root>> {
        Ok(reference.read(access, &Memory::<D>::KEY)?.minima.clone())
    }
    pub fn read<S, R>(
        &self,
        access: &impl Access,
        read: impl FnOnce(&mut TableRead<'_, S>) -> Result<R>,
    ) -> Result<R>
    where
        S: TableSpec<Key = D::Key>,
        S::Backend: Backend<S>,
        D::Tables: TableAt<D, S::Position, Table = S>,
        Child<D>: Find<D, S::Position, Table = S>,
    {
        let gate = self.root.read(access, &Memory::<D>::KEY)?;
        gate.healthy()?;
        let reference = <Child<D> as Find<D, S::Position>>::find(&self.handles);
        S::Backend::read(&PERMIT, reference, access, |state| {
            read(&mut TableRead {
                state,
                context: Context::new(&self.resources),
            })
        })
    }
    pub fn insert<'a, S>(&self, scope: &Scope<'_>, id: S::Key, input: Input<'a, S>) -> Result<()>
    where
        S: TableSpec<Key = D::Key>,
        S::Backend: Backend<S>,
        D::Tables: TableAt<D, S::Position, Table = S>,
        Child<D>: Find<D, S::Position, Table = S>,
    {
        self.mutate::<S>(scope, id, WriteMode::Insert, false, |_| Ok(input))
            .map(|_| ())
    }
    pub fn replace<'a, S>(&self, scope: &Scope<'_>, id: S::Key, input: Input<'a, S>) -> Result<()>
    where
        S: TableSpec<Key = D::Key>,
        S::Backend: Backend<S>,
        D::Tables: TableAt<D, S::Position, Table = S>,
        Child<D>: Find<D, S::Position, Table = S>,
    {
        self.mutate::<S>(scope, id, WriteMode::Replace, false, |_| Ok(input))
            .map(|_| ())
    }
    pub fn upsert<'a, S>(
        &self,
        scope: &Scope<'_>,
        id: S::Key,
        input: Input<'a, S>,
    ) -> Result<crate::PutOutcome>
    where
        S: TableSpec<Key = D::Key>,
        S::Backend: Backend<S>,
        D::Tables: TableAt<D, S::Position, Table = S>,
        Child<D>: Find<D, S::Position, Table = S>,
    {
        self.mutate::<S>(scope, id, WriteMode::Upsert, false, |_| Ok(input))
    }
    /// Build a replacement from one immutable current row. The synchronous
    /// factory returns a new correctly-owned input; no mutable row is exposed.
    pub fn update_with<'a, S>(
        &self,
        scope: &Scope<'_>,
        id: S::Key,
        make: impl FnOnce(&S::Row) -> Result<Input<'a, S>>,
    ) -> Result<()>
    where
        S: TableSpec<Key = D::Key>,
        S::Backend: Backend<S>,
        D::Tables: TableAt<D, S::Position, Table = S>,
        Child<D>: Find<D, S::Position, Table = S>,
    {
        self.mutate::<S>(scope, id, WriteMode::Replace, true, |old| {
            make(old.expect("checked existing row"))
        })
        .map(|_| ())
    }
    fn mutate<'a, S>(
        &self,
        scope: &Scope<'_>,
        id: S::Key,
        mode: WriteMode,
        _release_factory: bool,
        make: impl FnOnce(Option<&S::Row>) -> Result<Input<'a, S>>,
    ) -> Result<crate::PutOutcome>
    where
        S: TableSpec<Key = D::Key>,
        S::Backend: Backend<S>,
        D::Tables: TableAt<D, S::Position, Table = S>,
        Child<D>: Find<D, S::Position, Table = S>,
    {
        let mut gate = self.root.write(scope, &Memory::<D>::KEY)?;
        gate.healthy()?;
        self.mutate_locked::<S>(
            scope,
            id,
            mode,
            _release_factory,
            make,
            &mut gate,
            &mut Context::new(&self.resources),
        )
    }
    fn mutate_locked<'a, S>(
        &self,
        scope: &Scope<'_>,
        id: S::Key,
        mode: WriteMode,
        _release_factory: bool,
        make: impl FnOnce(Option<&S::Row>) -> Result<Input<'a, S>>,
        gate: &mut RootData,
        context: &mut Context<'_>,
    ) -> Result<crate::PutOutcome>
    where
        S: TableSpec<Key = D::Key>,
        S::Backend: Backend<S>,
        D::Tables: TableAt<D, S::Position, Table = S>,
        Child<D>: Find<D, S::Position, Table = S>,
    {
        let reference = <Child<D> as Find<D, S::Position>>::find(&self.handles);
        let (input, delta, outcome) = S::Backend::read(&PERMIT, reference, scope, |state| {
            S::Row::get(&state.rows, id, context, |old, context| {
                match (mode, old.is_some()) {
                    (WriteMode::Insert, true) => return Err(Error::DuplicatePrimary),
                    (WriteMode::Replace, false) => return Err(Error::MissingRow),
                    _ => {}
                }
                let outcome = if old.is_some() {
                    crate::PutOutcome::Replaced
                } else {
                    crate::PutOutcome::Inserted
                };
                #[cfg(feature = "minima")]
                if _release_factory {
                    drop(context.buffer.take());
                }
                let input = make(old)?;
                let candidate = S::Row::candidate(&input);
                S::validate(candidate)?;
                let delta = S::Indexes::prepare(
                    &state.indexes,
                    id,
                    old,
                    Some(candidate),
                    &mut |table, key| {
                        if table == S::Position::INDEX && key == id {
                            return Ok(true);
                        }
                        Child::<D>::exists(&self.handles, scope, RowId { table, key }, context)
                    },
                )?;
                Ok((input, delta, outcome))
            })
        })?;
        gate.begin();
        S::Backend::write(&PERMIT, reference, scope, |state| {
            S::Indexes::commit(&mut state.indexes, id, delta);
            S::Row::put(&mut state.rows, id, input, context);
            Ok(())
        })
        .unwrap_or_else(|_| panic!("Ashroot commit failed"));
        gate.finish();
        Ok(outcome)
    }
    /// Consume at most max_items, leaving an unconsumed suffix in the caller's
    /// iterator. A refusal reports exact successful-prefix counts and failed key.
    pub fn insert_many<'a, S, I>(
        &self,
        scope: &Scope<'_>,
        rows: &mut I,
        max_items: usize,
    ) -> core::result::Result<crate::BatchCounts, crate::BatchError<S::Key>>
    where
        S: TableSpec<Key = D::Key>,
        S::Backend: Backend<S>,
        D::Tables: TableAt<D, S::Position, Table = S>,
        Child<D>: Find<D, S::Position, Table = S>,
        I: Iterator<Item = (S::Key, Input<'a, S>)>,
    {
        self.batch::<S, I>(scope, rows, max_items, WriteMode::Insert)
    }
    pub fn replace_many<'a, S, I>(
        &self,
        scope: &Scope<'_>,
        rows: &mut I,
        max_items: usize,
    ) -> core::result::Result<crate::BatchCounts, crate::BatchError<S::Key>>
    where
        S: TableSpec<Key = D::Key>,
        S::Backend: Backend<S>,
        D::Tables: TableAt<D, S::Position, Table = S>,
        Child<D>: Find<D, S::Position, Table = S>,
        I: Iterator<Item = (S::Key, Input<'a, S>)>,
    {
        self.batch::<S, I>(scope, rows, max_items, WriteMode::Replace)
    }
    pub fn upsert_many<'a, S, I>(
        &self,
        scope: &Scope<'_>,
        rows: &mut I,
        max_items: usize,
    ) -> core::result::Result<crate::BatchCounts, crate::BatchError<S::Key>>
    where
        S: TableSpec<Key = D::Key>,
        S::Backend: Backend<S>,
        D::Tables: TableAt<D, S::Position, Table = S>,
        Child<D>: Find<D, S::Position, Table = S>,
        I: Iterator<Item = (S::Key, Input<'a, S>)>,
    {
        self.batch::<S, I>(scope, rows, max_items, WriteMode::Upsert)
    }
    fn batch<'a, S, I>(
        &self,
        scope: &Scope<'_>,
        rows: &mut I,
        max_items: usize,
        mode: WriteMode,
    ) -> core::result::Result<crate::BatchCounts, crate::BatchError<S::Key>>
    where
        S: TableSpec<Key = D::Key>,
        S::Backend: Backend<S>,
        D::Tables: TableAt<D, S::Position, Table = S>,
        Child<D>: Find<D, S::Position, Table = S>,
        I: Iterator<Item = (S::Key, Input<'a, S>)>,
    {
        let mut counts = crate::BatchCounts::default();
        if max_items == 0 {
            return Ok(counts);
        }
        // Access refusals do not consume an input or invent a failed identity.
        let mut gate =
            self.root
                .write(scope, &Memory::<D>::KEY)
                .map_err(|error| crate::BatchError {
                    completed: counts,
                    key: None,
                    error: Error::from(error),
                })?;
        gate.healthy().map_err(|error| crate::BatchError {
            completed: counts,
            key: None,
            error,
        })?;
        let mut context = Context::new(&self.resources);
        for _ in 0..max_items {
            gate.begin();
            let Some((key, input)) = rows.next() else {
                gate.finish();
                break;
            };
            match self.mutate_locked::<S>(
                scope,
                key,
                mode,
                false,
                |_| Ok(input),
                &mut gate,
                &mut context,
            ) {
                Ok(crate::PutOutcome::Inserted) => counts.inserted += 1,
                Ok(crate::PutOutcome::Replaced) => counts.replaced += 1,
                Err(error) => {
                    gate.finish();
                    return Err(crate::BatchError {
                        completed: counts,
                        key: Some(key),
                        error,
                    });
                }
            }
        }
        Ok(counts)
    }
    /// One IC execution supplies atomicity. Any returned error traps, rolling
    /// back this entire execution; there are no local savepoints or await points.
    /// Native callers must restore/discard the whole failed Store/provider image.
    pub fn atomic<R>(
        &self,
        scope: &Scope<'_>,
        run: impl FnOnce(&Self, &Scope<'_>) -> Result<R>,
    ) -> R {
        #[cfg(not(target_family = "wasm"))]
        let mut failure = FailureGuard(Some(|| {
            if let Ok(mut data) = self.root.write(scope, &Memory::<D>::KEY) {
                data.begin();
            }
        }));
        let value = run(self, scope)
            .unwrap_or_else(|error| panic!("Ashroot atomic operation failed: {error:?}"));
        #[cfg(not(target_family = "wasm"))]
        {
            failure.0 = None;
        }
        value
    }
    pub fn remove_with_effects<S>(
        &self,
        scope: &Scope<'_>,
        id: S::Key,
        limits: Limits,
    ) -> Result<crate::RemoveOutcome>
    where
        S: TableSpec<Key = D::Key>,
        D::Tables: TableAt<D, S::Position, Table = S>,
    {
        self.delete(
            scope,
            [RowId {
                table: S::Position::INDEX,
                key: id,
            }],
            limits,
        )
    }
    pub fn remove_many<S>(
        &self,
        scope: &Scope<'_>,
        ids: impl IntoIterator<Item = S::Key>,
        limits: Limits,
    ) -> Result<crate::RemoveOutcome>
    where
        S: TableSpec<Key = D::Key>,
        D::Tables: TableAt<D, S::Position, Table = S>,
    {
        self.delete(
            scope,
            ids.into_iter().map(|key| RowId {
                table: S::Position::INDEX,
                key,
            }),
            limits,
        )
    }
    pub fn clear_table<S>(&self, scope: &Scope<'_>, limits: Limits) -> Result<crate::RemoveOutcome>
    where
        S: TableSpec<Key = D::Key>,
        S::Backend: Backend<S>,
        D::Tables: TableAt<D, S::Position, Table = S>,
        Child<D>: Find<D, S::Position, Table = S>,
    {
        let gate = self.root.read(scope, &Memory::<D>::KEY)?;
        gate.healthy()?;
        let mut ids = Vec::new();
        let mut context = Context::new(&self.resources);
        let reference = <Child<D> as Find<D, S::Position>>::find(&self.handles);
        let cap = limits
            .rows
            .min(limits.bytes / core::mem::size_of::<RowId<D::Key>>().max(1));
        S::Backend::read(&PERMIT, reference, scope, |state| {
            S::Row::keys(&state.rows, &mut context, cap, &mut ids)
        })?;
        drop(context);
        drop(gate);
        self.remove_many::<S>(scope, ids, limits)
    }
    pub fn remove<S>(&self, scope: &Scope<'_>, id: S::Key, limits: Limits) -> Result<usize>
    where
        S: TableSpec<Key = D::Key>,
        D::Tables: TableAt<D, S::Position, Table = S>,
    {
        self.delete(
            scope,
            [RowId {
                table: S::Position::INDEX as usize,
                key: id,
            }],
            limits,
        )
        .map(|outcome| outcome.deleted)
    }
    fn delete(
        &self,
        scope: &Scope<'_>,
        roots: impl IntoIterator<Item = RowId<D::Key>>,
        limits: Limits,
    ) -> Result<crate::RemoveOutcome> {
        let mut gate = self.root.write(scope, &Memory::<D>::KEY)?;
        gate.healthy()?;
        let graph = DatabaseGraph {
            db: self,
            access: scope,
            context: std::cell::RefCell::new(Context::new(&self.resources)),
        };
        let plan = crate::planner::plan(&graph, roots, limits)?;
        let mut context = graph.context.into_inner();
        // This complete domain cannot produce nullification intents. Keep the
        // ordinary graph plan; discard the grouped patch path in this branch.
        if !const { crate::schema::has_set_null(<D::Tables as Tables<D>>::METADATA) } {
            gate.begin();
            for &row in plan.rows() {
                Child::<D>::erase(&self.handles, scope, row, &mut context)
                    .unwrap_or_else(|_| panic!("Ashroot cascade commit failed"));
            }
            gate.finish();
            return Ok(crate::RemoveOutcome {
                deleted: plan.len(),
                nullified: 0,
            });
        }
        let changes = if plan.nullifies().is_empty() {
            Default::default()
        } else {
            let deleted: std::collections::BTreeSet<_> = plan.rows().iter().copied().collect();
            let mut budget = plan.logical_bytes();
            Child::<D>::prepare_nulls(
                &self.handles,
                scope,
                plan.nullifies(),
                &deleted,
                &mut context,
                &mut budget,
                limits,
                &mut |row, context| {
                    if deleted.contains(&row) {
                        return Ok(false);
                    }
                    Child::<D>::exists(&self.handles, scope, row, context)
                },
            )?
        };
        gate.begin();
        for &row in plan.rows() {
            Child::<D>::erase(&self.handles, scope, row, &mut context)
                .unwrap_or_else(|_| panic!("Ashroot cascade commit failed"));
        }
        Child::<D>::remove_null_old(&self.handles, scope, &changes)
            .unwrap_or_else(|_| panic!("Ashroot reference removal failed"));
        let nullified = Child::<D>::apply_nulls(&self.handles, scope, changes, &mut context)
            .unwrap_or_else(|_| panic!("Ashroot reference change failed"));
        gate.finish();
        Ok(crate::RemoveOutcome {
            deleted: plan.len(),
            nullified,
        })
    }
    /// Explicit complete-domain reset: every referencing and referenced row is
    /// removed together. Bounds are checked before changing any table.
    pub fn clear_all(&self, scope: &Scope<'_>, limits: Limits) -> Result<usize> {
        let mut gate = self.root.write(scope, &Memory::<D>::KEY)?;
        gate.healthy()?;
        let mut context = Context::new(&self.resources);
        let mut rows = Vec::new();
        if limits.rows == 0 || limits.bytes == 0 {
            return Err(Error::Limit);
        }
        let row_bytes = core::mem::size_of::<RowId<D::Key>>()
            .checked_mul(2)
            .ok_or(Error::Limit)?;
        let cap = limits.rows.min(limits.bytes / row_bytes);
        Child::<D>::keys(&self.handles, scope, &mut context, cap, &mut rows)?;
        if rows
            .len()
            .checked_mul(core::mem::size_of::<RowId<D::Key>>())
            .ok_or(Error::Limit)?
            > limits.bytes
        {
            return Err(Error::Limit);
        }
        gate.begin();
        for &row in &rows {
            Child::<D>::erase(&self.handles, scope, row, &mut context)
                .unwrap_or_else(|_| panic!("Ashroot clear commit failed"));
        }
        gate.finish();
        Ok(rows.len())
    }
}

struct DatabaseGraph<'a, D: DatabaseSpec, A: Access>
where
    D::Tables: RuntimeTables<D>,
{
    db: &'a Database<D>,
    access: &'a A,
    context: std::cell::RefCell<Context<'a>>,
}
impl<D: DatabaseSpec, A: Access> Graph<D::Key> for DatabaseGraph<'_, D, A>
where
    D::Tables: RuntimeTables<D>,
{
    fn exists(&self, row: RowId<D::Key>) -> Result<bool> {
        Child::<D>::exists(
            &self.db.handles,
            self.access,
            row,
            &mut self.context.borrow_mut(),
        )
    }
    fn incoming(
        &self,
        row: RowId<D::Key>,
        mut visit: impl FnMut(Dependent<D::Key>) -> Result<()>,
    ) -> Result<()> {
        Child::<D>::incoming(&self.db.handles, self.access, row, &mut visit)
    }
}

/// Borrowed read capability. Rows are lent through callbacks and indexes expose
/// only exact query operations; no persisted mutable row/storage can escape.
pub struct TableRead<'a, S: TableSpec> {
    state: &'a State<S>,
    context: Context<'a>,
}
impl<S: TableSpec> TableRead<'_, S> {
    pub fn len(&self) -> usize {
        S::Row::len(&self.state.rows)
    }
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
    /// Scan ascending primary identities into caller-owned bounded output.
    /// `after` is exclusive and combines with the supplied lower bound.
    pub fn scan_keys(
        &mut self,
        bounds: (core::ops::Bound<S::Key>, core::ops::Bound<S::Key>),
        after: Option<S::Key>,
        out: &mut [S::Key],
    ) -> Result<usize> {
        S::Row::scan_keys(&self.state.rows, bounds, after, out, &mut self.context)
    }
    pub fn with_row<R>(
        &mut self,
        id: S::Key,
        read: impl FnOnce(Option<&S::Row>) -> R,
    ) -> Result<R> {
        S::Row::get(&self.state.rows, id, &mut self.context, |row, _context| {
            // Public read callbacks may compose other already-bound read services.
            // The row has been decoded; no scratch loan is needed while it is lent.
            #[cfg(feature = "minima")]
            drop(_context.buffer.take());
            Ok(read(row))
        })
    }
    /// Test primary identity existence in the current read frame.
    pub fn contains_key(&mut self, id: S::Key) -> Result<bool> {
        self.with_row(id, |row| row.is_some())
    }

    /// Lazily map at most max_visits primary rows in identity order. The bound
    /// applies before caller filter/take combinators; no result array is built.
    /// A mapper or backend error is yielded once and ends this iterator.
    pub fn rows<'q, T: 'q>(
        &'q mut self,
        bounds: (core::ops::Bound<S::Key>, core::ops::Bound<S::Key>),
        after: Option<S::Key>,
        max_visits: usize,
        map: impl FnMut(S::Key, &S::Row) -> Result<T> + 'q,
    ) -> impl Iterator<Item = Result<T>> + 'q {
        let cursor = if max_visits == 0 {
            None
        } else {
            Some(S::Row::cursor(&self.state.rows, bounds, after))
        };
        crate::query::Rows::<S::Row, S::Key, _, _>::new(cursor, &mut self.context, max_visits, map)
    }

    /// Lazily read caller-supplied identities, preserving missing rows as None.
    /// IDs are consumed only on next(), with at most max_visits point reads.
    pub fn lookup<'q, T: 'q>(
        &'q mut self,
        ids: &'q mut impl Iterator<Item = S::Key>,
        max_visits: usize,
        map: impl FnMut(S::Key, Option<&S::Row>) -> Result<T> + 'q,
    ) -> impl Iterator<Item = Result<T>> + 'q {
        crate::query::Lookup::<S::Row, S::Key, S::Backend, _, _>::new(
            ids.map(Ok),
            &self.state.rows,
            &mut self.context,
            max_visits,
            map,
        )
    }

    /// Lazily map primary rows selected by an ordered secondary index. Each
    /// secondary ID requires one primary lookup, inside this same read frame.
    pub fn index_rows<'q, P, T: 'q>(
        &'q mut self,
        bounds: (
            core::ops::Bound<crate::query::IndexKey<S, P>>,
            core::ops::Bound<crate::query::IndexKey<S, P>>,
        ),
        after: Option<(crate::query::IndexKey<S, P>, S::Key)>,
        max_visits: usize,
        mut map: impl FnMut(S::Key, &S::Row) -> Result<T> + 'q,
    ) -> Result<impl Iterator<Item = Result<T>> + 'q>
    where
        P: Projection<S>,
        S::Indexes: IndexAt<S, P::Position>,
        crate::query::IndexDefinition<S, P>: OrderedDefinition<S, Projector = P>,
    {
        use crate::backend::OrderedStorage;
        let index = <S::Indexes as IndexAt<S, P::Position>>::storage(&self.state.indexes);
        let cursor = if max_visits == 0 {
            None
        } else {
            Some(
                <crate::query::IndexDefinition<S, P> as OrderedDefinition<S>>::ordered(index)
                    .entries(bounds, after)?,
            )
        };
        let keys =
            crate::query::Entries::new(cursor, max_visits).map(|entry| entry.map(|(_, id)| id));
        Ok(
            crate::query::Lookup::<S::Row, S::Key, S::Backend, _, _>::new(
                keys,
                &self.state.rows,
                &mut self.context,
                max_visits,
                move |id, row: Option<&S::Row>| map(id, row.ok_or(Error::Corrupt)?),
            ),
        )
    }
    /// Visit at most `limit` primary rows in ascending identity order, seeking
    /// directly to the bounds and exclusive `after`. No result array is built.
    /// A visitor error stops the scan; prior read callbacks have already run.
    pub fn visit_rows(
        &mut self,
        bounds: (core::ops::Bound<S::Key>, core::ops::Bound<S::Key>),
        after: Option<S::Key>,
        limit: usize,
        mut visit: impl FnMut(S::Key, &S::Row) -> Result<()>,
    ) -> Result<usize> {
        S::Row::visit_rows(
            &self.state.rows,
            bounds,
            after,
            limit,
            &mut self.context,
            |id, row, _context| {
                #[cfg(feature = "minima")]
                drop(_context.buffer.take());
                visit(id, row)
            },
        )
    }
    /// Borrow the read capability declared by a custom or built-in index.
    /// The private stored state and mutation authority are never returned.
    pub fn query<D>(&self) -> D::Query<'_>
    where
        D: Definition<S>,
        S::Indexes: IndexAt<S, D::Position, Definition = D>,
    {
        D::query(<S::Indexes as IndexAt<S, D::Position>>::storage(
            &self.state.indexes,
        ))
    }
    pub fn index<P>(&self) -> IndexView<'_, S, <S::Indexes as IndexAt<S, P::Position>>::Definition>
    where
        P: Projection<S>,
        S::Indexes: IndexAt<S, P::Position>,
        <S::Indexes as IndexAt<S, P::Position>>::Definition: OrderedDefinition<S, Projector = P>,
    {
        IndexView::new(<S::Indexes as IndexAt<S, P::Position>>::storage(
            &self.state.indexes,
        ))
    }
}
