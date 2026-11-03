//! Native retained rows and ordered entries, without schema-specific algorithms.
use super::{
    Backend, Context, Engine, OrderedStorage, Permit, RowCursor, RowStorage, State, StoredState,
    empty_bounds, entry_bounds, key_bounds,
};
use crate::{Error, Key, PrimaryKey, Result, index::Indexes, schema::TableSpec};
use cdk_rsx_collections::nyxus::{Map, NyxusData, Set};
use cdk_rsx_store::{Access, Detached, MemoryKey, ModuleMemory, ModuleRef, Scope};
use core::ops::Bound;

const NATIVE_POLICY: [u8; 32] = cdk_rsx_source_policy::source_policy!("native.rs");

/// Retained native B-tree rows and ordered indexes.
pub struct Nyxus;

impl Engine for Nyxus {
    type Ordered<K: Key, I: PrimaryKey> = NativeOrdered<K, I>;
    const POLICY: [u8; 32] = NATIVE_POLICY;
}

/// An index owns only immutable projected keys and primary identities.
#[repr(C)]
pub struct NativeOrdered<K: Key, I: PrimaryKey> {
    entries: Set<(K, I)>,
}

// SAFETY: every allocation is owned by the concrete Nyxus Set. Key excludes
// resources and interior mutation; its explicit policy freezes comparison and
// interpretation. The actual Set/node representation enters physical admission.
unsafe impl<K: Key, I: PrimaryKey> NyxusData for NativeOrdered<K, I> {
    const __NYXUS_POLICY: [u8; 32] = cdk_rsx_memory_abi::semantic_contract(
        "ashroot-native-ordered-v1",
        &[],
        &[NATIVE_POLICY, K::POLICY, I::POLICY],
    );
}

impl<K: Key, I: PrimaryKey> OrderedStorage<K, I> for NativeOrdered<K, I> {
    const POLICY: [u8; 32] = <Self as NyxusData>::__NYXUS_POLICY;

    fn new() -> Self {
        Self {
            entries: Set::new(),
        }
    }

    fn len(&self) -> usize {
        self.entries.len()
    }

    fn entries(
        &self,
        bounds: (Bound<K>, Bound<K>),
        after: Option<(K, I)>,
    ) -> Result<impl Iterator<Item = Result<(K, I)>> + '_> {
        let bounds = entry_bounds(bounds, after)?;
        let range = if empty_bounds(&bounds) {
            None
        } else {
            Some(self.entries.range(bounds))
        };
        Ok(range.into_iter().flatten().copied().map(Ok))
    }

    fn clear(&mut self) {
        self.entries.clear();
    }

    fn insert(&mut self, key: K, id: I) {
        crate::invariant(self.entries.insert((key, id)));
    }

    fn remove(&mut self, key: K, id: I) {
        crate::invariant(self.entries.remove(&(key, id)));
    }

    fn conflict(&self, key: K, skip: Option<I>) -> Option<I> {
        self.entries
            .range((
                Bound::Included((key, I::MIN)),
                Bound::Included((key, I::MAX)),
            ))
            .find_map(|(_, id)| (Some(*id) != skip).then_some(*id))
    }

    fn equal(&self, key: K, mut visit: impl FnMut(I) -> Result<()>) -> Result<()> {
        for (_, id) in self.entries.range((
            Bound::Included((key, I::MIN)),
            Bound::Included((key, I::MAX)),
        )) {
            visit(*id)?;
        }
        Ok(())
    }

    fn scan(
        &self,
        bounds: (Bound<K>, Bound<K>),
        after: Option<(K, I)>,
        out: &mut [(K, I)],
    ) -> Result<usize> {
        if out.is_empty() {
            return Ok(0);
        }
        let bounds = entry_bounds(bounds, after)?;
        if empty_bounds(&bounds) {
            return Ok(0);
        }
        let mut written = 0;
        for entry in self.entries.range(bounds).take(out.len()) {
            out[written] = *entry;
            written += 1;
        }
        Ok(written)
    }
}

struct NativeRowCursor<'a, I: PrimaryKey, R: NyxusData> {
    rows: Option<std::collections::btree_map::Range<'a, I, R>>,
}
impl<I: PrimaryKey, R: NyxusData> RowCursor<R, I> for NativeRowCursor<'_, I, R> {
    fn read_next<T>(
        &mut self,
        context: &mut Context<'_>,
        read: impl FnOnce(I, &R, &mut Context<'_>) -> Result<T>,
    ) -> Result<Option<T>> {
        match self.rows.as_mut().and_then(Iterator::next) {
            Some((&id, row)) => read(id, row, context).map(Some),
            None => Ok(None),
        }
    }
}

impl<R: NyxusData> RowStorage<Nyxus> for R {
    type Rows<I: PrimaryKey> = Map<I, R>;
    type Input<'a> = R;

    fn cursor<I: PrimaryKey>(
        rows: &Self::Rows<I>,
        bounds: (Bound<I>, Bound<I>),
        after: Option<I>,
    ) -> impl RowCursor<Self, I> + '_ {
        let bounds = key_bounds(bounds, after);
        NativeRowCursor {
            rows: if empty_bounds(&bounds) {
                None
            } else {
                Some(rows.range(bounds))
            },
        }
    }

    fn candidate<'a, 's>(input: &'a Self::Input<'s>) -> &'a Self {
        input
    }

    fn new<I: PrimaryKey>(_: &mut Context<'_>) -> Result<Self::Rows<I>> {
        Ok(Map::new())
    }

    fn get<I: PrimaryKey, T>(
        rows: &Self::Rows<I>,
        key: I,
        context: &mut Context<'_>,
        read: impl FnOnce(Option<&Self>, &mut Context<'_>) -> Result<T>,
    ) -> Result<T> {
        read(rows.get(&key), context)
    }

    fn contains<I: PrimaryKey>(rows: &Self::Rows<I>, key: I, _: &mut Context<'_>) -> Result<bool> {
        Ok(rows.contains_key(&key))
    }
    fn len<I: PrimaryKey>(rows: &Self::Rows<I>) -> usize {
        rows.len()
    }

    fn keys<I: PrimaryKey>(
        rows: &Self::Rows<I>,
        _: &mut Context<'_>,
        limit: usize,
        out: &mut Vec<I>,
    ) -> Result<()> {
        let total = out.len().checked_add(rows.len()).ok_or(Error::Limit)?;
        if total > limit {
            return Err(Error::Limit);
        }
        out.extend(rows.keys().copied());
        Ok(())
    }

    fn scan_keys<I: PrimaryKey>(
        rows: &Self::Rows<I>,
        bounds: (Bound<I>, Bound<I>),
        after: Option<I>,
        out: &mut [I],
        _: &mut Context<'_>,
    ) -> Result<usize> {
        if out.is_empty() {
            return Ok(0);
        }
        let bounds = key_bounds(bounds, after);
        if empty_bounds(&bounds) {
            return Ok(0);
        }
        let mut written = 0;
        for (&key, _) in rows.range(bounds).take(out.len()) {
            out[written] = key;
            written += 1;
        }
        Ok(written)
    }

    fn visit_rows<I: PrimaryKey>(
        rows: &Self::Rows<I>,
        bounds: (Bound<I>, Bound<I>),
        after: Option<I>,
        limit: usize,
        context: &mut Context<'_>,
        mut visit: impl FnMut(I, &Self, &mut Context<'_>) -> Result<()>,
    ) -> Result<usize> {
        if limit == 0 {
            return Ok(0);
        }
        let bounds = key_bounds(bounds, after);
        if empty_bounds(&bounds) {
            return Ok(0);
        }
        let mut visited = 0;
        for (&key, row) in rows.range(bounds).take(limit) {
            visit(key, row, context)?;
            visited += 1;
        }
        Ok(visited)
    }

    fn put<'a, I: PrimaryKey>(
        rows: &mut Self::Rows<I>,
        key: I,
        input: Self::Input<'a>,
        _: &mut Context<'_>,
    ) {
        drop(rows.insert(key, input));
    }

    fn retire_rows<I: PrimaryKey>(rows: Self::Rows<I>, _: &mut Context<'_>) -> Result<()> {
        drop(rows);
        Ok(())
    }

    fn edit<I: PrimaryKey>(
        rows: &mut Self::Rows<I>,
        key: I,
        _: &mut Context<'_>,
        edit: impl FnOnce(&mut Self),
    ) {
        edit(rows.get_mut(&key).expect("Ashroot primary missing"));
    }
    fn remove<I: PrimaryKey>(rows: &mut Self::Rows<I>, key: I, _: &mut Context<'_>) {
        crate::invariant(rows.remove(&key).is_some());
    }
}

#[cdk_rsx_store::memory(
    owner = crate::backend,
    data = StoredState<R, I>,
    children = (),
    dependencies = [
        S::POLICY,
        <S::Key as Key>::POLICY,
        <S::Indexes as Indexes<S>>::POLICY,
        <Nyxus as Engine>::POLICY
    ]
)]
pub struct DeclaredMemory<S: TableSpec, R: NyxusData, I: NyxusData>;

// Resolve backend projections through ordinary Rust before reflection sees the
// marker. The pinned reflection MVP does not discover marker implementations
// constrained by associated equality such as TableSpec<Backend = Nyxus>.
pub type Memory<S> = DeclaredMemory<
    S,
    <<S as TableSpec>::Row as RowStorage<Nyxus>>::Rows<<S as TableSpec>::Key>,
    <<S as TableSpec>::Indexes as Indexes<S>>::State,
>;

impl<S: TableSpec<Backend = Nyxus>> super::TableMemory for Memory<S>
where
    S::Row: NyxusData,
    <S::Row as RowStorage<Nyxus>>::Rows<S::Key>: NyxusData,
    <S::Indexes as Indexes<S>>::State: NyxusData,
{
    type Schema = S;
}

// SAFETY: the generated private memory admits the actual retained State. The
// owner-private associated KEY is never exposed. Guards lend only through the
// existing Actor frame and callbacks cannot return references into those guards.
unsafe impl<S: TableSpec<Backend = Nyxus>> Backend<S> for Nyxus
where
    S::Row: NyxusData,
    <S::Row as RowStorage<Nyxus>>::Rows<S::Key>: NyxusData,
    <S::Indexes as Indexes<S>>::State: NyxusData,
{
    type Memory = Memory<S>;

    fn key(_: &Permit) -> &'static MemoryKey<Self::Memory> {
        &Memory::<S>::KEY
    }

    fn into_state(_: &Permit, state: <Self::Memory as ModuleMemory>::Data) -> Result<State<S>> {
        Ok(state)
    }

    fn from_state(_: &Permit, state: State<S>) -> Result<<Self::Memory as ModuleMemory>::Data> {
        Ok(state)
    }

    fn create<'s>(
        _: &Permit,
        scope: &Scope<'s>,
        context: &mut Context<'_>,
    ) -> Result<Detached<'s, Self::Memory>> {
        Ok(scope.create(
            &Memory::<S>::KEY,
            State::<S> {
                rows: <S::Row as RowStorage<Nyxus>>::new(context)?,
                indexes: <S::Indexes as Indexes<S>>::new(),
            },
        )?)
    }

    fn read<A: Access, T>(
        _: &Permit,
        memory: ModuleRef<Self::Memory>,
        access: &A,
        read: impl FnOnce(&State<S>) -> Result<T>,
    ) -> Result<T> {
        let guard = memory.read(access, &Memory::<S>::KEY)?;
        read(&guard)
    }

    fn write<T>(
        _: &Permit,
        memory: ModuleRef<Self::Memory>,
        scope: &Scope<'_>,
        write: impl FnOnce(&mut State<S>) -> Result<T>,
    ) -> Result<T> {
        let mut guard = memory.write(scope, &Memory::<S>::KEY)?;
        write(&mut guard)
    }
}
