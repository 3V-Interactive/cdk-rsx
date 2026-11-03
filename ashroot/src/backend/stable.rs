//! Hylix rows and indexes with explicit stable ownership.
use super::{
    Backend, Context, Engine, OrderedStorage, Permit, RowCursor, RowStorage, State, StoredState,
    empty_bounds, entry_bounds, key_bounds,
};
use crate::{Error, Key, PrimaryKey, Result, index::Indexes, key::Encoded, schema::TableSpec};
use cdk_rsx_collections::hylix::{Map, Set, ownership::Owned};
use cdk_rsx_engine_hylix::{Codec, HylixValue, Storage};
use cdk_rsx_store::{Access, Detached, MemoryKey, ModuleMemory, ModuleRef, Scope, hylix};
use core::ops::Bound;

const STABLE_POLICY: [u8; 32] = cdk_rsx_source_policy::source_policy!("stable.rs");

/// Positional stable rows and stable ordered indexes.
pub struct Hylix;

impl Engine for Hylix {
    type Ordered<K: Key, I: PrimaryKey> = StableOrdered<K, I>;
    const POLICY: [u8; 32] = STABLE_POLICY;
}

/// Owning stable index; ordinary decoded Drop is inert.
pub struct StableOrdered<K: Key, I: PrimaryKey> {
    entries: Set<Encoded<(K, I)>>,
}

impl<K: Key, I: PrimaryKey> Codec for StableOrdered<K, I> {
    const SIZE: usize = Set::<Encoded<(K, I)>>::SIZE;
    const __CODEC_POLICY: [u8; 32] = cdk_rsx_memory_abi::semantic_contract(
        "ashroot-stable-ordered-v1",
        &[],
        &[STABLE_POLICY, K::POLICY, I::POLICY],
    );
    fn encode(&self, out: &mut [u8]) {
        self.entries.encode(out);
    }
    fn decode(bytes: &[u8]) -> cdk_rsx_engine_hylix::Result<Self> {
        Ok(Self {
            entries: Set::decode(bytes)?,
        })
    }
}
// SAFETY: exactly the sole Set's stable ownership; decoded snapshots never
// acquire an edge and no Rust Drop implementation disposes them.
unsafe impl<K: Key, I: PrimaryKey> HylixValue for StableOrdered<K, I> {
    fn retire(self, storage: &mut dyn Storage) -> cdk_rsx_engine_hylix::Result<()> {
        self.entries.retire(storage)
    }
}

impl<K: Key, I: PrimaryKey> OrderedStorage<K, I> for StableOrdered<K, I> {
    const POLICY: [u8; 32] = <Self as Codec>::__CODEC_POLICY;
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
            Some(
                self.entries
                    .range((bounds.0.map(Encoded), bounds.1.map(Encoded))),
            )
        };
        Ok(range.into_iter().flatten().map(|entry| Ok(entry.0)))
    }
    fn insert(&mut self, key: K, id: I) {
        crate::invariant(self.entries.insert(Encoded((key, id))));
    }
    fn remove(&mut self, key: K, id: I) {
        crate::invariant(self.entries.remove(&Encoded((key, id))));
    }
    fn clear(&mut self) {
        self.entries.clear();
    }
    fn conflict(&self, key: K, skip: Option<I>) -> Option<I> {
        self.entries
            .range((
                Bound::Included(Encoded((key, I::MIN))),
                Bound::Included(Encoded((key, I::MAX))),
            ))
            .find_map(|entry| (Some(entry.0.1) != skip).then_some(entry.0.1))
    }
    fn equal(&self, key: K, mut visit: impl FnMut(I) -> Result<()>) -> Result<()> {
        for entry in self.entries.range((
            Bound::Included(Encoded((key, I::MIN))),
            Bound::Included(Encoded((key, I::MAX))),
        )) {
            visit(entry.0.1)?;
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
        let bounds = (bounds.0.map(Encoded), bounds.1.map(Encoded));
        let mut written = 0;
        for entry in self.entries.range(bounds).take(out.len()) {
            out[written] = entry.0;
            written += 1;
        }
        Ok(written)
    }
}

/// Private primary-map carrier. Public naming permits it in RowStorage's
/// associated type without exposing the raw encoded key adapter or mutation.
pub struct StableRows<I: PrimaryKey, R: HylixValue> {
    entries: Map<Encoded<I>, R>,
}
impl<I: PrimaryKey, R: HylixValue> Codec for StableRows<I, R> {
    const SIZE: usize = Map::<Encoded<I>, R>::SIZE;
    const __CODEC_POLICY: [u8; 32] = cdk_rsx_memory_abi::semantic_contract(
        "ashroot-stable-rows-v1",
        &[],
        &[STABLE_POLICY, I::POLICY, R::__CODEC_POLICY],
    );
    fn encode(&self, out: &mut [u8]) {
        self.entries.encode(out);
    }
    fn decode(bytes: &[u8]) -> cdk_rsx_engine_hylix::Result<Self> {
        Ok(Self {
            entries: Map::decode(bytes)?,
        })
    }
}
// SAFETY: primary keys have no resource edges; the sole map owns each complete
// row exactly once. Snapshot destruction remains inert.
unsafe impl<I: PrimaryKey, R: HylixValue> HylixValue for StableRows<I, R> {
    fn retire(self, storage: &mut dyn Storage) -> cdk_rsx_engine_hylix::Result<()> {
        self.entries.retire(storage)
    }
}

struct StableRowCursor<C> {
    rows: C,
}
impl<'a, I: PrimaryKey, R: HylixValue, C> RowCursor<R, I> for StableRowCursor<C>
where
    C: Iterator<
        Item = (
            cdk_rsx_collections::hylix::Read<'a, Encoded<I>>,
            cdk_rsx_collections::hylix::Read<'a, R>,
        ),
    >,
{
    fn read_next<T>(
        &mut self,
        context: &mut Context<'_>,
        read: impl FnOnce(I, &R, &mut Context<'_>) -> Result<T>,
    ) -> Result<Option<T>> {
        match self.rows.next() {
            Some((key, row)) => read(key.0, &row, context).map(Some),
            None => Ok(None),
        }
    }
}

impl<R: HylixValue> RowStorage<Hylix> for R {
    type Rows<I: PrimaryKey> = StableRows<I, R>;
    type Input<'a> = Owned<'a, R>;
    fn cursor<I: PrimaryKey>(
        rows: &Self::Rows<I>,
        bounds: (Bound<I>, Bound<I>),
        after: Option<I>,
    ) -> impl RowCursor<Self, I> + '_ {
        let bounds = key_bounds(bounds, after);
        let range = if empty_bounds(&bounds) {
            None
        } else {
            Some(
                rows.entries
                    .range((bounds.0.map(Encoded), bounds.1.map(Encoded))),
            )
        };
        StableRowCursor {
            rows: range.into_iter().flatten(),
        }
    }
    fn candidate<'a, 's>(input: &'a Self::Input<'s>) -> &'a Self {
        input
    }
    fn new<I: PrimaryKey>(_: &mut Context<'_>) -> Result<Self::Rows<I>> {
        Ok(StableRows {
            entries: Map::new(),
        })
    }
    fn get<I: PrimaryKey, T>(
        rows: &Self::Rows<I>,
        key: I,
        context: &mut Context<'_>,
        read: impl FnOnce(Option<&Self>, &mut Context<'_>) -> Result<T>,
    ) -> Result<T> {
        let row = rows.entries.get(&Encoded(key));
        read(row.as_deref(), context)
    }
    fn contains<I: PrimaryKey>(rows: &Self::Rows<I>, key: I, _: &mut Context<'_>) -> Result<bool> {
        Ok(rows.entries.contains_by(|saved| saved.0.cmp(&key)))
    }
    fn len<I: PrimaryKey>(rows: &Self::Rows<I>) -> usize {
        rows.entries.len()
    }
    fn keys<I: PrimaryKey>(
        rows: &Self::Rows<I>,
        _: &mut Context<'_>,
        limit: usize,
        out: &mut Vec<I>,
    ) -> Result<()> {
        let total = out
            .len()
            .checked_add(rows.entries.len())
            .ok_or(Error::Limit)?;
        if total > limit {
            return Err(Error::Limit);
        }
        out.extend(rows.entries.range_keys(..).map(|key| key.0));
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
        let bounds = (bounds.0.map(Encoded), bounds.1.map(Encoded));
        let mut written = 0;
        // Key-only traversal retains checked node access without decoding the
        // selected row values or their nested stable payload descriptors.
        for key in rows.entries.range_keys(bounds).take(out.len()) {
            out[written] = key.0;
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
        let bounds = (bounds.0.map(Encoded), bounds.1.map(Encoded));
        let mut visited = 0;
        for (key, row) in rows.entries.range(bounds).take(limit) {
            visit(key.0, &row, context)?;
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
        // SAFETY: input is an actual branded owner, not decoded or adopted data.
        // The closure transfers the complete row into the actual private map
        // before the loan ends, and retires a displaced actual row exactly once.
        // No raw owner or partial field escapes this structural transfer.
        unsafe {
            input.__transfer(|row, _| {
                if let Some(old) = rows.entries.insert(Encoded(key), row) {
                    cdk_rsx_collections::hylix::retire(old);
                }
            })
        }
    }
    fn retire_rows<I: PrimaryKey>(rows: Self::Rows<I>, _: &mut Context<'_>) -> Result<()> {
        cdk_rsx_collections::hylix::retire(rows);
        Ok(())
    }

    fn edit<I: PrimaryKey>(
        rows: &mut Self::Rows<I>,
        key: I,
        _: &mut Context<'_>,
        edit: impl FnOnce(&mut Self),
    ) {
        let mut row = rows
            .entries
            .get_mut(&Encoded(key))
            .expect("Ashroot stable primary missing");
        edit(&mut row);
    }
    fn remove<I: PrimaryKey>(rows: &mut Self::Rows<I>, key: I, _: &mut Context<'_>) {
        let row = rows
            .entries
            .remove(&Encoded(key))
            .expect("Ashroot stable primary missing");
        cdk_rsx_collections::hylix::retire(row);
    }
}

/// Move unchanged child edges while rebuilding primary nodes in one linear pass.
/// Only the migration owner may hand over this actual complete map owner.
pub(crate) fn transform_values<I, R, N, F>(
    mut source: StableRows<I, R>,
    mut convert: F,
) -> Result<StableRows<I, N>>
where
    I: PrimaryKey,
    R: HylixValue,
    N: HylixValue,
    F: for<'s> FnMut(
        &'s cdk_rsx_collections::hylix::ownership::Owners,
        Owned<'s, R>,
    ) -> Result<Owned<'s, N>>,
{
    cdk_rsx_collections::hylix::ownership::scope(|owners| {
        let source = owners.take(&mut source.entries);
        let target = cdk_rsx_collections::hylix::transform::values(owners, source, |row| {
            convert(owners, row)
                .unwrap_or_else(|error| panic!("Ashroot owned stable conversion failed: {error:?}"))
        });
        // SAFETY: transfer the complete resulting map once into its actual
        // private target owner. No decoded alias or unprotected field escapes.
        unsafe { target.__transfer(|entries, _| Ok(StableRows { entries })) }
    })
}

#[cdk_rsx_store::memory(
    owner = crate::backend,
    data = StoredState<R, I>,
    children = (),
    hylix,
    dependencies = [S::POLICY, <S::Key as Key>::POLICY, <S::Indexes as Indexes<S>>::POLICY, <Hylix as Engine>::POLICY]
)]
pub struct DeclaredMemory<S: TableSpec, R: HylixValue, I: HylixValue>;

// Resolve backend projections before compiler reflection inspects the marker.
// The actual declared marker has only plain trait bounds; the pinned reflection
// MVP does not discover catalogs constrained by associated equality.
pub type Memory<S> = DeclaredMemory<
    S,
    <<S as TableSpec>::Row as RowStorage<Hylix>>::Rows<<S as TableSpec>::Key>,
    <<S as TableSpec>::Indexes as Indexes<S>>::State,
>;

impl<S: TableSpec, R: HylixValue, I: HylixValue> super::TableMemory for DeclaredMemory<S, R, I> {
    type Schema = S;
}

// SAFETY: generated memory owns a checked Hylix Record<State<S>>. The private
// key is accessible only through an unforgeable library permit; all accesses
// retain the SDK module/frame loans and the explicit row ownership above.
unsafe impl<S: TableSpec<Backend = Hylix>> Backend<S> for Hylix
where
    S::Row: HylixValue,
    <S::Row as RowStorage<Hylix>>::Rows<S::Key>: HylixValue,
    <S::Indexes as Indexes<S>>::State: HylixValue,
{
    type Memory = Memory<S>;
    fn key(_: &Permit) -> &'static MemoryKey<Self::Memory> {
        &Memory::<S>::KEY
    }
    fn into_state(_: &Permit, data: <Self::Memory as ModuleMemory>::Data) -> Result<State<S>> {
        Ok(data.into_value()?)
    }
    fn from_state(_: &Permit, state: State<S>) -> Result<<Self::Memory as ModuleMemory>::Data> {
        Ok(hylix::Record::new(state)?)
    }
    fn create<'s>(
        _: &Permit,
        scope: &Scope<'s>,
        context: &mut Context<'_>,
    ) -> Result<Detached<'s, Self::Memory>> {
        Ok(hylix::create(
            scope,
            &Memory::<S>::KEY,
            State::<S> {
                rows: <S::Row as RowStorage<Hylix>>::new(context)?,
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
        let guard = hylix::read(memory, access, &Memory::<S>::KEY)?;
        read(&guard)
    }
    fn write<T>(
        _: &Permit,
        memory: ModuleRef<Self::Memory>,
        scope: &Scope<'_>,
        write: impl FnOnce(&mut State<S>) -> Result<T>,
    ) -> Result<T> {
        let mut guard = hylix::write(memory, scope, &Memory::<S>::KEY)?;
        write(&mut guard)
    }
}
