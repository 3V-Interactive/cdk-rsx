//! Hybrid Minima storage: actual stable fixed-width slots, with a retained
//! primary directory and retained ordered indexes. No frozen index is rebuilt
//! on ordinary mutation, and row payloads do not live in the retained directory.
use super::{
    Backend, Context, Engine, Permit, RowCursor, RowStorage, State, StoredState, WriteMode,
    empty_bounds, key_bounds,
};
use crate::{Error, Key, PrimaryKey, Result, index::Indexes, schema::TableSpec};
use cdk_rsx_collections::nyxus::{Map, NyxusData};
use cdk_rsx_collections_minima::{SlotArena, SlotId};
use cdk_rsx_engine_minima::{Fixed, Storage, Workspace};
use cdk_rsx_store::{Access, Detached, MemoryKey, ModuleMemory, ModuleRef, Scope};
use core::ops::Bound;

const MINIMA_POLICY: [u8; 32] = cdk_rsx_source_policy::source_policy!("minima.rs");

// ThinLTO can inline every SlotArena operation into its callers. Keep a
// reference to the Minima object until the linker picks up its policy section.
// The linker can then discard the pointer without adding a runtime call.
#[cfg(target_family = "wasm")]
#[used(compiler)]
static MINIMA_POLICIES: fn(&SlotId, &mut [u8]) = <SlotId as Fixed>::encode;

/// Fixed rows in Minima SlotArena, with exact native PK and ordered indexes.
/// Minima's Fixed contract requires Clone for decoded values; neither Nyxus nor
/// Hylix rows acquire that requirement through this adapter.
pub struct Minima;

impl Engine for Minima {
    type Ordered<K: Key, I: PrimaryKey> = super::native::NativeOrdered<K, I>;
    const POLICY: [u8; 32] = cdk_rsx_memory_abi::semantic_contract(
        "ashroot-minima-native-directory-v1",
        &[],
        &[MINIMA_POLICY, cdk_rsx_engine_minima::MINIMA_POLICY],
    );
}

impl<'a> Context<'a> {
    /// Borrow the provider for one primitive operation, reusing the operation's
    /// single workspace loan. The closure cannot retain storage or workspace;
    /// callers decode their row before invoking higher-level callbacks.
    pub(crate) fn with_minima<T>(
        &mut self,
        visit: impl FnOnce(&mut dyn Storage, &mut Workspace<'_>) -> Result<T>,
    ) -> Result<T> {
        let mut storage = self.minima_storage()?;
        if self.buffer.is_none() {
            self.buffer = Some(
                self.resources
                    .minima
                    .as_ref()
                    .ok_or(Error::Resource)?
                    .buffer
                    .try_borrow_mut()
                    .map_err(|_| Error::Resource)?,
            );
        }
        let mut workspace = self
            .buffer
            .as_mut()
            .expect("Minima workspace loan")
            .workspace();
        visit(&mut *storage, &mut workspace)
    }

    /// Presence reads need the provider but no node workspace loan.
    fn minima_storage(&self) -> Result<std::cell::RefMut<'a, dyn Storage>> {
        let resources: &'a super::MinimaResources =
            self.resources.minima.as_ref().ok_or(Error::Resource)?;
        let storage = resources
            .storage
            .try_borrow_mut()
            .map_err(|_| Error::Resource)?;
        // A caller may replace an externally shared provider between calls.
        if !storage.same_root(&resources.root) {
            return Err(Error::Resource);
        }
        Ok(storage)
    }
}

// Slot IO depends only on its Fixed payload, not the calling table, key or
// callback type. Keep those instantiations shared across the fused hooks.
fn read_slot<R: Fixed>(slots: &SlotArena<R>, id: SlotId, context: &mut Context<'_>) -> Result<R> {
    context.with_minima(|storage, workspace| {
        slots
            .get(storage, id, workspace)
            .map_err(|_| Error::Corrupt)?
            .ok_or(Error::Corrupt)
    })
}
fn replace_slot<R: Fixed>(
    slots: &mut SlotArena<R>,
    id: SlotId,
    input: &R,
    context: &mut Context<'_>,
) {
    let live = context
        .with_minima(|storage, workspace| {
            slots
                .set(storage, id, input, workspace)
                .map_err(|_| Error::Corrupt)
        })
        .expect("Ashroot Minima approved replacement");
    crate::invariant(live);
}
fn allocate_slot<R: Fixed>(
    slots: &mut SlotArena<R>,
    input: &R,
    context: &mut Context<'_>,
) -> SlotId {
    context
        .with_minima(|storage, workspace| {
            slots
                .allocate(storage, input, workspace)
                .map_err(|_| Error::Corrupt)
        })
        .expect("Ashroot Minima approved insertion")
}
fn remove_slot<R: Fixed>(slots: &mut SlotArena<R>, id: SlotId, context: &mut Context<'_>) {
    let mut storage = context
        .minima_storage()
        .expect("Ashroot Minima removal provider");
    let removed = slots
        .remove_discard(&mut *storage, id)
        .map_err(|_| Error::Corrupt)
        .expect("Ashroot Minima approved removal");
    crate::invariant(removed);
}

/// A collection owns its rooted authority once. Each directory payload therefore
/// stores only slot index and generation; the collection identity is reconstructed
/// on access rather than repeated in every primary entry.
#[repr(C)]
pub struct MinimaRows<I: PrimaryKey, R: Fixed> {
    slots: SlotArena<R>,
    primary: Map<I, (u64, u64)>,
}

// SAFETY: SlotArena owns only its reviewed rooted collection descriptor; R is
// its separately encoded Fixed payload, never native retained decoded data.
// The native map owns resource-free keys and two scalar identity words.
unsafe impl<I: PrimaryKey, R: Fixed> NyxusData for MinimaRows<I, R> {
    const __NYXUS_POLICY: [u8; 32] = cdk_rsx_memory_abi::semantic_contract(
        "ashroot-minima-rows-v1",
        &[],
        &[
            MINIMA_POLICY,
            I::POLICY,
            SlotArena::<R>::CONTRACT,
            R::CONTRACT,
        ],
    );
}

struct MinimaRowCursor<'a, I: PrimaryKey, R: Fixed> {
    slots: &'a SlotArena<R>,
    primary: Option<std::collections::btree_map::Range<'a, I, (u64, u64)>>,
}
impl<I: PrimaryKey, R: Fixed> RowCursor<R, I> for MinimaRowCursor<'_, I, R> {
    fn read_next<T>(
        &mut self,
        context: &mut Context<'_>,
        read: impl FnOnce(I, &R, &mut Context<'_>) -> Result<T>,
    ) -> Result<Option<T>> {
        let Some((&key, &(index, generation))) = self.primary.as_mut().and_then(Iterator::next)
        else {
            return Ok(None);
        };
        let id =
            SlotId::new(self.slots.identity(), index, generation).map_err(|_| Error::Corrupt)?;
        let row = context.with_minima(|storage, workspace| {
            self.slots
                .get(storage, id, workspace)
                .map_err(|_| Error::Corrupt)?
                .ok_or(Error::Corrupt)
        })?;
        read(key, &row, context).map(Some)
    }
}

impl<R: Fixed> RowStorage<Minima> for R {
    type Rows<I: PrimaryKey> = MinimaRows<I, R>;
    type Input<'a> = R;
    fn cursor<I: PrimaryKey>(
        rows: &Self::Rows<I>,
        bounds: (Bound<I>, Bound<I>),
        after: Option<I>,
    ) -> impl RowCursor<Self, I> + '_ {
        let bounds = key_bounds(bounds, after);
        MinimaRowCursor {
            slots: &rows.slots,
            primary: if empty_bounds(&bounds) {
                None
            } else {
                Some(rows.primary.range(bounds))
            },
        }
    }
    fn candidate<'a, 's>(input: &'a Self::Input<'s>) -> &'a Self {
        input
    }
    fn new<I: PrimaryKey>(context: &mut Context<'_>) -> Result<Self::Rows<I>> {
        context.with_minima(|storage, _| {
            Ok(MinimaRows {
                slots: SlotArena::new(storage).map_err(|_| Error::Resource)?,
                primary: Map::new(),
            })
        })
    }
    fn get<I: PrimaryKey, T>(
        rows: &Self::Rows<I>,
        key: I,
        context: &mut Context<'_>,
        read: impl FnOnce(Option<&Self>, &mut Context<'_>) -> Result<T>,
    ) -> Result<T> {
        let Some(&(index, generation)) = rows.primary.get(&key) else {
            return read(None, context);
        };
        let id =
            SlotId::new(rows.slots.identity(), index, generation).map_err(|_| Error::Corrupt)?;
        let row = context.with_minima(|storage, workspace| {
            rows.slots
                .get(storage, id, workspace)
                .map_err(|_| Error::Corrupt)?
                .ok_or(Error::Corrupt)
        })?;
        // A Fixed decode owns ordinary transient data. End provider/workspace
        // loans before the callback, allowing source-to-target migration writes
        // to reuse this same Context without a second workspace borrow.
        read(Some(&row), context)
    }
    fn edit_with<'a, I: PrimaryKey, T>(
        rows: &mut Self::Rows<I>,
        key: I,
        mode: WriteMode,
        context: &mut Context<'_>,
        prepare: impl FnOnce(Option<&Self>, &mut Context<'_>) -> Result<(Self::Input<'a>, T)>,
    ) -> Result<T> {
        use std::collections::btree_map::Entry;
        match rows.primary.entry(key) {
            Entry::Occupied(entry) => {
                let &(index, generation) = entry.get();
                let id = SlotId::new(rows.slots.identity(), index, generation)
                    .map_err(|_| Error::Corrupt)?;
                if matches!(mode, WriteMode::Insert) {
                    let storage = context.minima_storage()?;
                    if !rows
                        .slots
                        .contains(&*storage, id)
                        .map_err(|_| Error::Corrupt)?
                    {
                        return Err(Error::Corrupt);
                    }
                    return Err(Error::DuplicatePrimary);
                }
                let old = read_slot(&rows.slots, id, context)?;
                let (input, output) = prepare(Some(&old), context)?;
                drop(old);
                replace_slot(&mut rows.slots, id, &input, context);
                drop(entry);
                Ok(output)
            }
            Entry::Vacant(entry) => {
                mode.check(false)?;
                let (input, output) = prepare(None, context)?;
                let id = allocate_slot(&mut rows.slots, &input, context);
                entry.insert((id.index(), id.generation()));
                Ok(output)
            }
        }
    }
    fn contains<I: PrimaryKey>(
        rows: &Self::Rows<I>,
        key: I,
        context: &mut Context<'_>,
    ) -> Result<bool> {
        let Some(&(index, generation)) = rows.primary.get(&key) else {
            return Ok(false);
        };
        let id =
            SlotId::new(rows.slots.identity(), index, generation).map_err(|_| Error::Corrupt)?;
        let storage = context.minima_storage()?;
        if !rows
            .slots
            .contains(&*storage, id)
            .map_err(|_| Error::Corrupt)?
        {
            return Err(Error::Corrupt);
        }
        Ok(true)
    }
    fn len<I: PrimaryKey>(rows: &Self::Rows<I>) -> usize {
        rows.primary.len()
    }
    fn keys<I: PrimaryKey>(
        rows: &Self::Rows<I>,
        _: &mut Context<'_>,
        limit: usize,
        out: &mut Vec<I>,
    ) -> Result<()> {
        let total = out
            .len()
            .checked_add(rows.primary.len())
            .ok_or(Error::Limit)?;
        if total > limit {
            return Err(Error::Limit);
        }
        out.extend(rows.primary.keys().copied());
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
        // The retained directory is authoritative for PK ordering; fetching
        // fixed row payloads or acquiring workspace would add unrelated work.
        for (&key, _) in rows.primary.range(bounds).take(out.len()) {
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
        for (&key, &(index, generation)) in rows.primary.range(bounds).take(limit) {
            let id = SlotId::new(rows.slots.identity(), index, generation)
                .map_err(|_| Error::Corrupt)?;
            let row = context.with_minima(|storage, workspace| {
                rows.slots
                    .get(storage, id, workspace)
                    .map_err(|_| Error::Corrupt)?
                    .ok_or(Error::Corrupt)
            })?;
            // Provider and temporary Workspace have ended. The public wrapper
            // also releases the reusable buffer loan before its user callback.
            visit(key, &row, context)?;
            visited += 1;
        }
        Ok(visited)
    }

    fn put<'a, I: PrimaryKey>(
        rows: &mut Self::Rows<I>,
        key: I,
        input: Self::Input<'a>,
        context: &mut Context<'_>,
    ) {
        if let Some(&(index, generation)) = rows.primary.get(&key) {
            let id = SlotId::new(rows.slots.identity(), index, generation)
                .expect("Ashroot Minima slot identity");
            let live = context
                .with_minima(|storage, workspace| {
                    rows.slots
                        .set(storage, id, &input, workspace)
                        .map_err(|_| Error::Corrupt)
                })
                .expect("Ashroot Minima row replacement");
            crate::invariant(live);
        } else {
            let id = context
                .with_minima(|storage, workspace| {
                    rows.slots
                        .allocate(storage, &input, workspace)
                        .map_err(|_| Error::Corrupt)
                })
                .expect("Ashroot Minima row allocation");
            crate::invariant(
                rows.primary
                    .insert(key, (id.index(), id.generation()))
                    .is_none(),
            );
        }
    }
    fn retire_rows<I: PrimaryKey>(rows: Self::Rows<I>, _: &mut Context<'_>) -> Result<()> {
        // SlotArena's Collection descriptor releases its rooted block owners
        // on Drop; Fixed payloads contain encoded values, not Hylix edges.
        drop(rows);
        Ok(())
    }

    fn edit<I: PrimaryKey>(
        rows: &mut Self::Rows<I>,
        key: I,
        context: &mut Context<'_>,
        edit: impl FnOnce(&mut Self),
    ) {
        let &(index, generation) = rows
            .primary
            .get(&key)
            .expect("Ashroot Minima primary missing");
        let id =
            SlotId::new(rows.slots.identity(), index, generation).expect("Ashroot Minima identity");
        context
            .with_minima(|storage, workspace| {
                let mut row = rows
                    .slots
                    .get(storage, id, workspace)
                    .map_err(|_| Error::Corrupt)?
                    .ok_or(Error::Corrupt)?;
                edit(&mut row);
                crate::invariant(
                    rows.slots
                        .set(storage, id, &row, workspace)
                        .map_err(|_| Error::Corrupt)?,
                );
                Ok(())
            })
            .expect("Ashroot Minima reference edit");
    }
    fn remove<I: PrimaryKey>(rows: &mut Self::Rows<I>, key: I, context: &mut Context<'_>) {
        let &(index, generation) = rows
            .primary
            .get(&key)
            .expect("Ashroot Minima primary missing");
        let id = SlotId::new(rows.slots.identity(), index, generation)
            .expect("Ashroot Minima slot identity");
        remove_slot(&mut rows.slots, id, context);
        crate::invariant(rows.primary.remove(&key).is_some());
    }
    fn remove_with<I: PrimaryKey, T>(
        rows: &mut Self::Rows<I>,
        key: I,
        context: &mut Context<'_>,
        before_remove: impl FnOnce(&Self, &mut Context<'_>) -> Result<T>,
    ) -> Result<T> {
        use std::collections::btree_map::Entry;
        let Entry::Occupied(entry) = rows.primary.entry(key) else {
            return Err(Error::MissingRow);
        };
        let &(index, generation) = entry.get();
        let id =
            SlotId::new(rows.slots.identity(), index, generation).map_err(|_| Error::Corrupt)?;
        let old = read_slot(&rows.slots, id, context)?;
        let output = before_remove(&old, context)?;
        drop(old);
        remove_slot(&mut rows.slots, id, context);
        entry.remove();
        Ok(output)
    }
}

#[cdk_rsx_store::memory(
    owner = crate::backend,
    data = StoredState<R, I>,
    children = (),
    dependencies = [S::POLICY, <S::Key as Key>::POLICY, <S::Indexes as Indexes<S>>::POLICY, <Minima as Engine>::POLICY]
)]
pub struct DeclaredMemory<S: TableSpec, R: NyxusData, I: NyxusData>;

// Keep schema-associated projections out of the actual reflected declaration.
// MinimaRows' own recipe includes the exact Fixed row/SlotArena contracts.
pub type Memory<S> = DeclaredMemory<
    S,
    <<S as TableSpec>::Row as RowStorage<Minima>>::Rows<<S as TableSpec>::Key>,
    <<S as TableSpec>::Indexes as Indexes<S>>::State,
>;

impl<S: TableSpec, R: NyxusData, I: NyxusData> super::TableMemory for DeclaredMemory<S, R, I> {
    type Schema = S;
}

// SAFETY: the private generated native Memory admits the complete rooted slot
// descriptor, native directory and indexes. Fixed row bytes are covered by the
// SlotArena/row contracts. Provider capabilities and workspace stay transient.
unsafe impl<S: TableSpec<Backend = Minima>> Backend<S> for Minima
where
    S::Row: Fixed,
    <S::Row as RowStorage<Minima>>::Rows<S::Key>: NyxusData,
    <S::Indexes as Indexes<S>>::State: NyxusData,
{
    type Memory = Memory<S>;
    const PREPARE_IN_WRITE: bool = true;
    fn key(_: &Permit) -> &'static MemoryKey<Self::Memory> {
        &Memory::<S>::KEY
    }
    fn into_state(_: &Permit, data: <Self::Memory as ModuleMemory>::Data) -> Result<State<S>> {
        Ok(data)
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
                rows: <S::Row as RowStorage<Minima>>::new(context)?,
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

#[cfg(test)]
mod tests {
    use super::*;
    use cdk_rsx_engine_minima::Arena;
    use cdk_rsx_platform::memory::VecMemory;
    use cdk_rsx_store::Store;
    use std::{cell::RefCell, rc::Rc};

    thread_local! { static DECODES: core::cell::Cell<usize> = const { core::cell::Cell::new(0) }; }
    #[derive(Clone, Debug, PartialEq, Eq)]
    struct Payload(u64);
    impl Fixed for Payload {
        const WIDTH: usize = 8;
        const CONTRACT: [u8; 32] = MINIMA_POLICY;
        fn encode(&self, out: &mut [u8]) {
            <u64 as Fixed>::encode(&self.0, out)
        }
        fn decode(bytes: &[u8]) -> cdk_rsx_engine_minima::Result<Self> {
            DECODES.with(|n| n.set(n.get() + 1));
            <u64 as Fixed>::decode(bytes).map(Self)
        }
    }
    fn resources() -> super::super::Resources {
        let arena = Arena::format(VecMemory::new()).unwrap();
        super::super::Resources::minima(arena.root(), Rc::new(RefCell::new(arena))).unwrap()
    }
    fn frame(run: impl FnOnce() -> Result<()>) {
        Store::default().with(|_| Ok(run())).unwrap().unwrap();
    }

    #[test]
    fn fused_insert_rejects_live_duplicates_without_payload_decode() {
        let resources = resources();
        frame(|| {
            let mut context = Context::new(&resources);
            let mut rows = <Payload as RowStorage<Minima>>::new::<u64>(&mut context)?;
            <Payload as RowStorage<Minima>>::put(&mut rows, 7, Payload(42), &mut context);
            DECODES.with(|n| n.set(0));
            assert_eq!(
                <Payload as RowStorage<Minima>>::edit_with::<_, ()>(
                    &mut rows,
                    7,
                    WriteMode::Insert,
                    &mut context,
                    |_, _| panic!("duplicate factory called")
                ),
                Err(Error::DuplicatePrimary)
            );
            assert_eq!(DECODES.with(core::cell::Cell::get), 0);
            assert_eq!(
                <Payload as RowStorage<Minima>>::edit_with::<_, ()>(
                    &mut rows,
                    8,
                    WriteMode::Replace,
                    &mut context,
                    |_, _| panic!("missing factory called")
                ),
                Err(Error::MissingRow)
            );
            let &(index, generation) = rows.primary.get(&7).unwrap();
            rows.primary.insert(7, (index, generation + 1));
            assert_eq!(
                <Payload as RowStorage<Minima>>::edit_with::<_, ()>(
                    &mut rows,
                    7,
                    WriteMode::Insert,
                    &mut context,
                    |_, _| panic!("stale factory called")
                ),
                Err(Error::Corrupt)
            );
            <Payload as RowStorage<Minima>>::retire_rows(rows, &mut context)?;
            Ok(())
        });
    }

    #[test]
    fn fused_callbacks_preserve_workspace_reuse_and_factory_release() {
        let resources = resources();
        frame(|| {
            let mut context = Context::new(&resources);
            let mut rows = <Payload as RowStorage<Minima>>::new::<u64>(&mut context)?;
            let mut other = <Payload as RowStorage<Minima>>::new::<u64>(&mut context)?;
            <Payload as RowStorage<Minima>>::put(&mut rows, 7, Payload(42), &mut context);
            <Payload as RowStorage<Minima>>::put(&mut other, 9, Payload(88), &mut context);
            assert_eq!(
                <Payload as RowStorage<Minima>>::edit_with::<_, ()>(
                    &mut rows,
                    7,
                    WriteMode::Replace,
                    &mut context,
                    |old, context| {
                        assert_eq!(old, Some(&Payload(42)));
                        assert!(context.buffer.is_some());
                        Err(Error::InvalidKey)
                    }
                ),
                Err(Error::InvalidKey)
            );
            <Payload as RowStorage<Minima>>::edit_with(
                &mut rows,
                7,
                WriteMode::Replace,
                &mut context,
                |old, context| {
                    assert_eq!(old, Some(&Payload(42)));
                    // Database::update_with explicitly releases the cached buffer
                    // before invoking application code, while ordinary callbacks
                    // retain it for reuse within this same Context.
                    drop(context.buffer.take());
                    let mut nested = Context::new(&resources);
                    assert_eq!(
                        <Payload as RowStorage<Minima>>::get(&other, 9, &mut nested, |row, _| Ok(
                            row.cloned()
                        ))?,
                        Some(Payload(88))
                    );
                    Ok((Payload(43), ()))
                },
            )?;
            assert_eq!(
                <Payload as RowStorage<Minima>>::remove_with::<_, ()>(
                    &mut rows,
                    7,
                    &mut context,
                    |_, _| Err(Error::InvalidKey)
                ),
                Err(Error::InvalidKey)
            );
            DECODES.with(|n| n.set(0));
            assert_eq!(
                <Payload as RowStorage<Minima>>::remove_with(
                    &mut rows,
                    7,
                    &mut context,
                    |row, context| {
                        assert!(context.buffer.is_some());
                        Ok(row.0)
                    }
                )?,
                43
            );
            assert_eq!(
                DECODES.with(core::cell::Cell::get),
                1,
                "preflight decodes once; committed discard does not decode again"
            );
            assert_eq!(
                <Payload as RowStorage<Minima>>::remove_with::<_, ()>(
                    &mut rows,
                    7,
                    &mut context,
                    |_, _| panic!("missing remove callback")
                ),
                Err(Error::MissingRow)
            );
            <Payload as RowStorage<Minima>>::retire_rows(rows, &mut context)?;
            <Payload as RowStorage<Minima>>::retire_rows(other, &mut context)?;
            Ok(())
        });
    }

    #[test]
    fn approved_installation_failure_traps_instead_of_returning_error() {
        let arena = Arena::format(VecMemory::new()).unwrap();
        let provider = Rc::new(RefCell::new(arena));
        let resources =
            super::super::Resources::minima(provider.borrow().root(), provider.clone()).unwrap();
        let committed = core::cell::Cell::new(false);
        let failure = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            Store::default()
                .with(|_| {
                    Ok((|| -> Result<()> {
                        let mut context = Context::new(&resources);
                        let mut rows = <Payload as RowStorage<Minima>>::new::<u64>(&mut context)?;
                        <Payload as RowStorage<Minima>>::put(
                            &mut rows,
                            7,
                            Payload(42),
                            &mut context,
                        );
                        <Payload as RowStorage<Minima>>::edit_with(
                            &mut rows,
                            7,
                            WriteMode::Replace,
                            &mut context,
                            |_, _| {
                                committed.set(true);
                                // Inject a live-provider mismatch after approved changes,
                                // simulating a commit-time resource failure.
                                *provider.borrow_mut() = Arena::format(VecMemory::new()).unwrap();
                                Ok((Payload(43), ()))
                            },
                        )
                    })())
                })
                .unwrap()
        }));
        assert!(committed.get());
        let panic = failure.expect_err("commit failure returned normally");
        let message = panic
            .downcast_ref::<String>()
            .map(String::as_str)
            .or_else(|| panic.downcast_ref::<&str>().copied())
            .unwrap_or("");
        assert!(
            message.contains("Ashroot Minima approved replacement"),
            "{message}"
        );
    }

    #[test]
    fn stale_directory_entry_is_corruption_in_key_only_presence() {
        let arena = Arena::format(VecMemory::new()).unwrap();
        let resources =
            super::super::Resources::minima(arena.root(), Rc::new(RefCell::new(arena))).unwrap();
        Store::default()
            .with(|_| {
                let mut context = Context::new(&resources);
                let mut rows = <u64 as RowStorage<Minima>>::new::<u64>(&mut context).unwrap();
                <u64 as RowStorage<Minima>>::put(&mut rows, 7, 42, &mut context);
                let &(index, generation) = rows.primary.get(&7).unwrap();
                let id = SlotId::new(rows.slots.identity(), index, generation).unwrap();
                context
                    .with_minima(|storage, workspace| {
                        assert_eq!(rows.slots.remove(storage, id, workspace).unwrap(), Some(42));
                        Ok(())
                    })
                    .unwrap();
                assert_eq!(
                    <u64 as RowStorage<Minima>>::contains(&rows, 7, &mut context),
                    Err(Error::Corrupt)
                );
                assert_eq!(
                    <u64 as RowStorage<Minima>>::contains(&rows, 8, &mut context),
                    Ok(false)
                );
                <u64 as RowStorage<Minima>>::retire_rows(rows, &mut context).unwrap();
                Ok(())
            })
            .unwrap();
    }
}
