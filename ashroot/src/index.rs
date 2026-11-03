//! Statically maintained indexes with independent storage and read capabilities.
use crate::{
    DeleteRule, Error, Key, PrimaryKey, Result,
    backend::{Engine, OrderedStorage},
    schema::{Cons, I0, List, MetaNode, Next, Nil, Position, TableSpec},
};
use core::{any::TypeId, marker::PhantomData, ops::Bound};

mod sealed {
    pub trait Tuple<S> {}
    pub trait At<S, P> {}
    pub trait Policy {}
    pub trait Action<S, P> {}
    pub trait Chain<S> {}
    pub trait Lookup<S, P> {}
}

/// Pure bounded projection. Capture its implementation/helpers in POLICY.
pub trait Projection<S: TableSpec>: 'static {
    type Key: Key;
    type Position: Position;
    const POLICY: [u8; 32];
    fn project(row: &S::Row) -> Result<Option<Self::Key>>;
}

pub struct Ordered<P>(PhantomData<P>);
pub struct Unique<P>(PhantomData<P>);
pub struct Descending<P>(PhantomData<P>);
pub struct Foreign<P, Target, Rule>(PhantomData<(P, Target, Rule)>);
pub struct Cascade;
pub struct Restrict;
pub struct SetNull;
impl sealed::Policy for Cascade {}
impl sealed::Policy for Restrict {}
impl sealed::Policy for SetNull {}

/// A reference that can be cleared without altering other logical fields/owners.
/// # Safety
/// preview lends a complete valid candidate with this reference absent, without
/// mutating or retiring the source. clear changes only resource-free reference
/// fields and must produce exactly that candidate's logical value. Both are pure
/// and their complete implementation/helper meaning is included in POLICY.
pub unsafe trait NullableProjection<S: TableSpec>: Projection<S, Key = S::Key> {
    fn preview<R>(row: &S::Row, read: impl FnOnce(&S::Row) -> Result<R>) -> Result<R>;
    fn clear(row: &mut S::Row);
}
#[doc(hidden)]
pub trait DeleteAction<S: TableSpec, P: Projection<S, Key = S::Key>>:
    OnDelete + sealed::Action<S, P>
{
    fn preview<R>(_: &S::Row, _: impl FnOnce(&S::Row) -> Result<R>) -> Result<R> {
        Err(Error::Corrupt)
    }
    fn clear(_: &mut S::Row) {
        panic!("Ashroot non-nullable reference action")
    }
}
impl<S: TableSpec, P: Projection<S, Key = S::Key>> sealed::Action<S, P> for Cascade {}
impl<S: TableSpec, P: Projection<S, Key = S::Key>> DeleteAction<S, P> for Cascade {}
impl<S: TableSpec, P: Projection<S, Key = S::Key>> sealed::Action<S, P> for Restrict {}
impl<S: TableSpec, P: Projection<S, Key = S::Key>> DeleteAction<S, P> for Restrict {}
impl<S: TableSpec, P: NullableProjection<S>> sealed::Action<S, P> for SetNull {}
impl<S: TableSpec, P: NullableProjection<S>> DeleteAction<S, P> for SetNull {
    fn preview<R>(row: &S::Row, read: impl FnOnce(&S::Row) -> Result<R>) -> Result<R> {
        P::preview(row, read)
    }
    fn clear(row: &mut S::Row) {
        P::clear(row)
    }
}
pub trait OnDelete: sealed::Policy + 'static {
    const RULE: DeleteRule;
}
impl OnDelete for Cascade {
    const RULE: DeleteRule = DeleteRule::Cascade;
}
impl OnDelete for Restrict {
    const RULE: DeleteRule = DeleteRule::Restrict;
}
impl OnDelete for SetNull {
    const RULE: DeleteRule = DeleteRule::SetNull;
}

#[derive(Clone, Copy)]
pub struct Target {
    pub type_id: TypeId,
    pub position: usize,
    pub rule: DeleteRule,
}
#[derive(Clone, Copy)]
pub struct IndexMeta {
    pub position: usize,
    pub target: Option<Target>,
}
#[derive(Clone, Copy)]
pub struct Change<K> {
    old: Option<K>,
    new: Option<K>,
}
impl<K: Copy + Eq> Change<K> {
    fn changed(self) -> bool {
        self.old != self.new
    }
}

/// A statically maintained index, independent of ordered-map operations.
///
/// The owning table's engine must admit Storage's actual representation. Query
/// is a read capability with the operations that this index really supports;
/// no range, equality or spatial operation is imposed on other index families.
///
/// # Safety
/// Storage owns every derived entry and no hidden table/module owner. prepare,
/// query, incoming and reference are pure, deterministic reads. Query cannot
/// expose mutable storage, interior writes or manufacture owning aliases. commit
/// must apply precisely its approved delta, clear must remove every entry, and
/// mutation/storage failures must trap. Include projection, validation, query,
/// comparison, disposal and helper/configuration semantics in POLICY and the
/// owning memory's recipe. TARGET/incoming/reference must describe the complete
/// same relationship; None means no strong relational edge is implemented.
/// For its single declared TARGET, prepare may request at most one parent check,
/// matching the new row's reference fact; a nonforeign definition requests none.
/// prepare_batch and validate_batch are pure and together certify the complete
/// final candidate set, including collisions between new values. A constrained
/// custom index must supply those cross-row checks. preview_null/clear_reference
/// obey the NullableProjection ownership and exact-value contract. The batch
/// commit phases first remove old entries across all rows, then add new entries;
/// their combined result must equal ordinary exact maintenance. Defaults are
/// suitable only when these operations introduce no additional constraints.
/// No callback may reenter mutation or perform external effects.
pub unsafe trait Definition<S: TableSpec>: 'static {
    type Storage: 'static;
    type Delta: Copy;
    type Position: Position;
    type Query<'a>
    where
        Self: 'a;
    const POLICY: [u8; 32];
    const TARGET: Option<Target> = None;
    /// Certify that clear has exactly the logical/query result of deleting all
    /// valid stored rows through ordinary deltas, with no deletion refusal.
    /// This extends the unsafe implementation's proof and captured POLICY;
    /// custom constraints or auxiliary query state must not be bypassed.
    const BULK_CLEAR: bool = false;
    fn new() -> Self::Storage;
    fn prepare(
        storage: &Self::Storage,
        id: S::Key,
        old: Option<&S::Row>,
        new: Option<&S::Row>,
        check: &mut impl FnMut(usize, S::Key) -> Result<bool>,
    ) -> Result<Self::Delta>;
    fn commit(storage: &mut Self::Storage, id: S::Key, delta: Self::Delta);
    fn clear(storage: &mut Self::Storage);
    fn query(storage: &Self::Storage) -> Self::Query<'_>;
    /// Prepare within a coordinated change. affected contains old identities
    /// whose index entries will be removed/replaced before publication.
    fn prepare_batch(
        storage: &Self::Storage,
        id: S::Key,
        old: Option<&S::Row>,
        new: Option<&S::Row>,
        check: &mut impl FnMut(usize, S::Key) -> Result<bool>,
        _: &std::collections::BTreeSet<S::Key>,
    ) -> Result<Self::Delta> {
        Self::prepare(storage, id, old, new, check)
    }
    /// Certify constraints between all new deltas, in addition to old storage.
    /// A constrained custom definition must implement its cross-row checks.
    fn validate_batch(
        _: &Self::Storage,
        _: impl Iterator<Item = (S::Key, Self::Delta)> + Clone,
    ) -> Result<()> {
        Ok(())
    }
    fn preview_null<R>(_: &S::Row, _: impl FnOnce(&S::Row) -> Result<R>) -> Result<R> {
        Err(Error::Corrupt)
    }
    fn clear_reference(_: &mut S::Row) {
        panic!("Ashroot index is not nullable")
    }
    fn remove_batch_old(_: &mut Self::Storage, _: S::Key, _: Self::Delta) {}
    fn commit_batch_new(storage: &mut Self::Storage, id: S::Key, delta: Self::Delta) {
        Self::commit(storage, id, delta)
    }

    fn incoming(_: &Self::Storage, _: S::Key, _: impl FnMut(S::Key) -> Result<()>) -> Result<()> {
        Err(Error::Corrupt)
    }
    fn reference(_: &S::Row) -> Result<Option<(usize, DeleteRule, S::Key)>> {
        Ok(None)
    }
}

/// Optional ordered read capability used by the built-in index<P>() surface.
/// A custom index need not implement this trait or any ordered storage API.
pub trait OrderedDefinition<S: TableSpec>: Definition<S> {
    type Projector: Projection<S>;
    type Key: Key;
    type Ordered: OrderedStorage<Self::Key, S::Key>;
    fn ordered(storage: &Self::Storage) -> &Self::Ordered;
}

fn project<S: TableSpec, P: Projection<S>>(row: Option<&S::Row>) -> Result<Option<P::Key>> {
    match row {
        Some(row) => P::project(row),
        None => Ok(None),
    }
}
// Keep prepared old/new key facts visible at the commit site.
#[inline(always)]
fn apply<K: Key, I: PrimaryKey>(storage: &mut impl OrderedStorage<K, I>, id: I, delta: Change<K>) {
    if delta.changed() {
        if let Some(key) = delta.old {
            storage.remove(key, id);
        }
        if let Some(key) = delta.new {
            storage.insert(key, id);
        }
    }
}
macro_rules! ordered {
    ($kind:ident, $unique:expr) => {
        // SAFETY: pure fixed projections and preflight; commit applies only exact
        // changed keys using the engine's admitted complete ordered storage.
        unsafe impl<S: TableSpec, P: Projection<S>> Definition<S> for $kind<P> {
            type Storage = <S::Backend as Engine>::Ordered<P::Key, S::Key>;
            type Delta = Change<P::Key>;
            type Position = P::Position;
            type Query<'a> = IndexView<'a, S, Self>;
            const BULK_CLEAR: bool = true;
            const POLICY: [u8; 32] = cdk_rsx_memory_abi::semantic_contract(
                stringify!($kind),
                &[include_str!("index.rs")],
                &[
                    P::POLICY,
                    P::Key::POLICY,
                    <Self::Storage as OrderedStorage<P::Key, S::Key>>::POLICY,
                ],
            );
            fn new() -> Self::Storage {
                Self::Storage::new()
            }
            fn prepare(
                storage: &Self::Storage,
                id: S::Key,
                old: Option<&S::Row>,
                new: Option<&S::Row>,
                _: &mut impl FnMut(usize, S::Key) -> Result<bool>,
            ) -> Result<Self::Delta> {
                let delta = Change {
                    old: project::<S, P>(old)?,
                    new: project::<S, P>(new)?,
                };
                if $unique
                    && delta.changed()
                    && let Some(key) = delta.new
                    && storage.conflict(key, Some(id)).is_some()
                {
                    return Err(Error::Unique {
                        index: P::Position::INDEX,
                    });
                }
                Ok(delta)
            }
            fn prepare_batch(
                storage: &Self::Storage,
                id: S::Key,
                old: Option<&S::Row>,
                new: Option<&S::Row>,
                _: &mut impl FnMut(usize, S::Key) -> Result<bool>,
                affected: &std::collections::BTreeSet<S::Key>,
            ) -> Result<Self::Delta> {
                let delta = Change {
                    old: project::<S, P>(old)?,
                    new: project::<S, P>(new)?,
                };
                if $unique
                    && let Some(key) = delta.new
                    && let Some(owner) = storage.conflict(key, Some(id))
                    && !affected.contains(&owner)
                {
                    return Err(Error::Unique {
                        index: P::Position::INDEX,
                    });
                }
                Ok(delta)
            }
            fn validate_batch(
                _: &Self::Storage,
                changes: impl Iterator<Item = (S::Key, Self::Delta)> + Clone,
            ) -> Result<()> {
                if $unique {
                    let mut keys = std::collections::BTreeMap::new();
                    for (id, delta) in changes {
                        if let Some(key) = delta.new
                            && let Some(previous) = keys.insert(key, id)
                            && previous != id
                        {
                            return Err(Error::Unique {
                                index: P::Position::INDEX,
                            });
                        }
                    }
                }
                Ok(())
            }
            fn remove_batch_old(storage: &mut Self::Storage, id: S::Key, delta: Self::Delta) {
                if delta.changed()
                    && let Some(key) = delta.old
                {
                    storage.remove(key, id);
                }
            }
            fn commit_batch_new(storage: &mut Self::Storage, id: S::Key, delta: Self::Delta) {
                if delta.changed()
                    && let Some(key) = delta.new
                {
                    storage.insert(key, id);
                }
            }
            fn commit(storage: &mut Self::Storage, id: S::Key, delta: Self::Delta) {
                apply(storage, id, delta);
            }
            fn clear(storage: &mut Self::Storage) {
                storage.clear();
            }
            fn query(storage: &Self::Storage) -> Self::Query<'_> {
                IndexView::new(storage)
            }
        }
        impl<S: TableSpec, P: Projection<S>> OrderedDefinition<S> for $kind<P> {
            type Projector = P;
            type Key = P::Key;
            type Ordered = Self::Storage;
            fn ordered(storage: &Self::Storage) -> &Self::Ordered {
                storage
            }
        }
    };
}
ordered!(Ordered, false);
ordered!(Unique, true);

// SAFETY: reversing a pure key order changes no ownership; all mutation goes
// through the exact old/new ordered delta and the read view is immutable.
unsafe impl<S: TableSpec, P: Projection<S>> Definition<S> for Descending<P> {
    type Storage = <S::Backend as Engine>::Ordered<crate::key::Desc<P::Key>, S::Key>;
    type Delta = Change<crate::key::Desc<P::Key>>;
    type Position = P::Position;
    type Query<'a> = IndexView<'a, S, Self>;
    const BULK_CLEAR: bool = true;
    const POLICY: [u8; 32] = cdk_rsx_memory_abi::semantic_contract(
        "descending",
        &[include_str!("index.rs")],
        &[
            P::POLICY,
            <Self::Storage as OrderedStorage<crate::key::Desc<P::Key>, S::Key>>::POLICY,
        ],
    );
    fn new() -> Self::Storage {
        Self::Storage::new()
    }
    fn prepare(
        _: &Self::Storage,
        _: S::Key,
        old: Option<&S::Row>,
        new: Option<&S::Row>,
        _: &mut impl FnMut(usize, S::Key) -> Result<bool>,
    ) -> Result<Self::Delta> {
        Ok(Change {
            old: project::<S, P>(old)?.map(crate::key::Desc),
            new: project::<S, P>(new)?.map(crate::key::Desc),
        })
    }
    fn remove_batch_old(storage: &mut Self::Storage, id: S::Key, delta: Self::Delta) {
        if delta.changed()
            && let Some(key) = delta.old
        {
            storage.remove(key, id);
        }
    }
    fn commit_batch_new(storage: &mut Self::Storage, id: S::Key, delta: Self::Delta) {
        if delta.changed()
            && let Some(key) = delta.new
        {
            storage.insert(key, id);
        }
    }
    fn commit(storage: &mut Self::Storage, id: S::Key, delta: Self::Delta) {
        apply(storage, id, delta)
    }
    fn clear(storage: &mut Self::Storage) {
        storage.clear()
    }
    fn query(storage: &Self::Storage) -> Self::Query<'_> {
        IndexView::new(storage)
    }
}
impl<S: TableSpec, P: Projection<S>> OrderedDefinition<S> for Descending<P> {
    type Projector = P;
    type Key = crate::key::Desc<P::Key>;
    type Ordered = Self::Storage;
    fn ordered(storage: &Self::Storage) -> &Self::Ordered {
        storage
    }
}

// SAFETY: parent validation, reverse lookup and row reference facts all use the
// same single pure projection and statically checked target/rule metadata.
unsafe impl<S, P, T, R> Definition<S> for Foreign<P, T, R>
where
    S: TableSpec,
    P: Projection<S, Key = S::Key>,
    T: TableSpec<Key = S::Key>,
    R: DeleteAction<S, P>,
{
    type Storage = <S::Backend as Engine>::Ordered<S::Key, S::Key>;
    type Delta = Change<S::Key>;
    type Position = P::Position;
    type Query<'a> = IndexView<'a, S, Self>;
    const BULK_CLEAR: bool = true;
    const POLICY: [u8; 32] = cdk_rsx_memory_abi::semantic_contract(
        "foreign",
        &[
            include_str!("index.rs"),
            match R::RULE {
                DeleteRule::Cascade => "cascade",
                DeleteRule::Restrict => "restrict",
                DeleteRule::SetNull => "set-null",
            },
        ],
        &[
            P::POLICY,
            T::POLICY,
            <Self::Storage as OrderedStorage<S::Key, S::Key>>::POLICY,
        ],
    );
    const TARGET: Option<Target> = Some(Target {
        type_id: TypeId::of::<T>(),
        position: T::Position::INDEX,
        rule: R::RULE,
    });
    fn new() -> Self::Storage {
        Self::Storage::new()
    }
    fn prepare(
        _: &Self::Storage,
        _: S::Key,
        old: Option<&S::Row>,
        new: Option<&S::Row>,
        check: &mut impl FnMut(usize, S::Key) -> Result<bool>,
    ) -> Result<Self::Delta> {
        let delta = Change {
            old: project::<S, P>(old)?,
            new: project::<S, P>(new)?,
        };
        if delta.changed()
            && let Some(key) = delta.new
            && !check(T::Position::INDEX, key)?
        {
            return Err(Error::MissingParent {
                table: T::Position::INDEX,
            });
        }
        Ok(delta)
    }
    fn remove_batch_old(storage: &mut Self::Storage, id: S::Key, delta: Self::Delta) {
        if delta.changed()
            && let Some(key) = delta.old
        {
            storage.remove(key, id);
        }
    }
    fn commit_batch_new(storage: &mut Self::Storage, id: S::Key, delta: Self::Delta) {
        if delta.changed()
            && let Some(key) = delta.new
        {
            storage.insert(key, id);
        }
    }
    fn commit(storage: &mut Self::Storage, id: S::Key, delta: Self::Delta) {
        apply(storage, id, delta)
    }
    fn clear(storage: &mut Self::Storage) {
        storage.clear()
    }
    fn query(storage: &Self::Storage) -> Self::Query<'_> {
        IndexView::new(storage)
    }
    fn incoming(
        storage: &Self::Storage,
        key: S::Key,
        visit: impl FnMut(S::Key) -> Result<()>,
    ) -> Result<()> {
        storage.equal(key, visit)
    }
    fn reference(row: &S::Row) -> Result<Option<(usize, DeleteRule, S::Key)>> {
        Ok(P::project(row)?.map(|key| (T::Position::INDEX, R::RULE, key)))
    }
    fn preview_null<V>(row: &S::Row, read: impl FnOnce(&S::Row) -> Result<V>) -> Result<V> {
        R::preview(row, read)
    }
    fn clear_reference(row: &mut S::Row) {
        R::clear(row)
    }
}
impl<S, P, T, R> OrderedDefinition<S> for Foreign<P, T, R>
where
    S: TableSpec,
    P: Projection<S, Key = S::Key>,
    T: TableSpec<Key = S::Key>,
    R: DeleteAction<S, P>,
{
    type Projector = P;
    type Key = S::Key;
    type Ordered = Self::Storage;
    fn ordered(storage: &Self::Storage) -> &Self::Ordered {
        storage
    }
}

/// Closed structural-list dispatch. Each independent definition owns its storage/delta.
pub trait Indexes<S: TableSpec>: sealed::Tuple<S> + 'static {
    type State: 'static;
    type Delta: Copy;
    const BULK_CLEAR: bool;
    const POLICY: [u8; 32];
    const METADATA: &'static [IndexMeta];
    fn new() -> Self::State;
    fn prepare(
        state: &Self::State,
        id: S::Key,
        old: Option<&S::Row>,
        new: Option<&S::Row>,
        check: &mut impl FnMut(usize, S::Key) -> Result<bool>,
    ) -> Result<Self::Delta>;
    fn prepare_batch(
        state: &Self::State,
        id: S::Key,
        old: Option<&S::Row>,
        new: Option<&S::Row>,
        check: &mut impl FnMut(usize, S::Key) -> Result<bool>,
        affected: &std::collections::BTreeSet<S::Key>,
    ) -> Result<Self::Delta>;
    fn validate_batch(
        state: &Self::State,
        changes: impl Iterator<Item = (S::Key, Self::Delta)> + Clone,
    ) -> Result<()>;
    fn preview_nulls<R>(
        row: &S::Row,
        indices: &[usize],
        read: impl FnOnce(&S::Row) -> Result<R>,
    ) -> Result<R>;
    fn clear_nulls(row: &mut S::Row, indices: &[usize]);
    fn remove_batch_old(state: &mut Self::State, id: S::Key, delta: Self::Delta);
    fn commit_batch_new(state: &mut Self::State, id: S::Key, delta: Self::Delta);

    fn commit(state: &mut Self::State, id: S::Key, delta: Self::Delta);
    fn incoming(
        state: &Self::State,
        index: usize,
        key: S::Key,
        visit: impl FnMut(S::Key) -> Result<()>,
    ) -> Result<()>;
    fn clear(state: &mut Self::State);
    fn visit_references(
        row: &S::Row,
        visit: &mut impl FnMut(usize, S::Key) -> Result<()>,
    ) -> Result<()>;
}
#[doc(hidden)]
pub trait IndexChain<S: TableSpec>: sealed::Chain<S> + 'static {
    type State: 'static;
    type Delta: Copy;
    const BULK_CLEAR: bool;
    const LEN: usize;
    const POLICY: [u8; 32];
    const META: &'static MetaNode<IndexMeta>;
    fn new() -> Self::State;
    fn prepare(
        state: &Self::State,
        id: S::Key,
        old: Option<&S::Row>,
        new: Option<&S::Row>,
        check: &mut impl FnMut(usize, S::Key) -> Result<bool>,
    ) -> Result<Self::Delta>;
    fn prepare_batch(
        state: &Self::State,
        id: S::Key,
        old: Option<&S::Row>,
        new: Option<&S::Row>,
        check: &mut impl FnMut(usize, S::Key) -> Result<bool>,
        affected: &std::collections::BTreeSet<S::Key>,
    ) -> Result<Self::Delta>;
    fn validate_batch(
        state: &Self::State,
        changes: impl Iterator<Item = (S::Key, Self::Delta)> + Clone,
    ) -> Result<()>;
    fn preview_nulls<R>(
        row: &S::Row,
        indices: &[usize],
        read: impl FnOnce(&S::Row) -> Result<R>,
    ) -> Result<R>;
    fn clear_nulls(row: &mut S::Row, indices: &[usize]);
    fn remove_batch_old(state: &mut Self::State, id: S::Key, delta: Self::Delta);
    fn commit_batch_new(state: &mut Self::State, id: S::Key, delta: Self::Delta);

    fn commit(state: &mut Self::State, id: S::Key, delta: Self::Delta);
    fn incoming(
        state: &Self::State,
        index: usize,
        key: S::Key,
        visit: impl FnMut(S::Key) -> Result<()>,
    ) -> Result<()>;
    fn clear(state: &mut Self::State);
    fn visit_references(
        row: &S::Row,
        visit: &mut impl FnMut(usize, S::Key) -> Result<()>,
    ) -> Result<()>;
}
impl<S: TableSpec> sealed::Chain<S> for Nil {}
impl<S: TableSpec> IndexChain<S> for Nil {
    type State = ();
    type Delta = ();
    const BULK_CLEAR: bool = true;
    const LEN: usize = 0;
    const POLICY: [u8; 32] = [0; 32];
    const META: &'static MetaNode<IndexMeta> = &MetaNode::Nil;
    fn new() {}
    fn prepare(
        _: &(),
        _: S::Key,
        _: Option<&S::Row>,
        _: Option<&S::Row>,
        _: &mut impl FnMut(usize, S::Key) -> Result<bool>,
    ) -> Result<()> {
        Ok(())
    }
    fn prepare_batch(
        _: &(),
        _: S::Key,
        _: Option<&S::Row>,
        _: Option<&S::Row>,
        _: &mut impl FnMut(usize, S::Key) -> Result<bool>,
        _: &std::collections::BTreeSet<S::Key>,
    ) -> Result<()> {
        Ok(())
    }
    fn validate_batch(_: &(), _: impl Iterator<Item = (S::Key, ())> + Clone) -> Result<()> {
        Ok(())
    }
    fn preview_nulls<R>(
        row: &S::Row,
        _: &[usize],
        read: impl FnOnce(&S::Row) -> Result<R>,
    ) -> Result<R> {
        read(row)
    }
    fn clear_nulls(_: &mut S::Row, _: &[usize]) {}
    fn remove_batch_old(_: &mut (), _: S::Key, _: ()) {}
    fn commit_batch_new(_: &mut (), _: S::Key, _: ()) {}

    fn commit(_: &mut (), _: S::Key, _: ()) {}
    fn incoming(_: &(), _: usize, _: S::Key, _: impl FnMut(S::Key) -> Result<()>) -> Result<()> {
        Err(Error::Corrupt)
    }
    fn clear(_: &mut ()) {}
    fn visit_references(_: &S::Row, _: &mut impl FnMut(usize, S::Key) -> Result<()>) -> Result<()> {
        Ok(())
    }
}
impl<S, H, T> sealed::Chain<S> for Cons<H, T>
where
    S: TableSpec,
    H: Definition<S>,
    T: IndexChain<S>,
{
}
impl<S, H, T> IndexChain<S> for Cons<H, T>
where
    S: TableSpec,
    H: Definition<S>,
    T: IndexChain<S>,
{
    type State = (H::Storage, T::State);
    type Delta = (H::Delta, T::Delta);
    const BULK_CLEAR: bool = H::BULK_CLEAR && T::BULK_CLEAR;
    const LEN: usize = 1usize.checked_add(T::LEN).expect("index count overflow");
    const POLICY: [u8; 32] = cdk_rsx_memory_abi::semantic_contract(
        "ashroot-index-cons-v1",
        &[],
        &[H::POLICY, T::POLICY],
    );
    const META: &'static MetaNode<IndexMeta> = &MetaNode::Cons {
        head: IndexMeta {
            position: H::Position::INDEX,
            target: H::TARGET,
        },
        tail: T::META,
    };
    fn new() -> Self::State {
        (H::new(), T::new())
    }
    fn prepare(
        state: &Self::State,
        id: S::Key,
        old: Option<&S::Row>,
        new: Option<&S::Row>,
        check: &mut impl FnMut(usize, S::Key) -> Result<bool>,
    ) -> Result<Self::Delta> {
        Ok((
            H::prepare(&state.0, id, old, new, check)?,
            T::prepare(&state.1, id, old, new, check)?,
        ))
    }
    fn prepare_batch(
        state: &Self::State,
        id: S::Key,
        old: Option<&S::Row>,
        new: Option<&S::Row>,
        check: &mut impl FnMut(usize, S::Key) -> Result<bool>,
        affected: &std::collections::BTreeSet<S::Key>,
    ) -> Result<Self::Delta> {
        Ok((
            H::prepare_batch(&state.0, id, old, new, check, affected)?,
            T::prepare_batch(&state.1, id, old, new, check, affected)?,
        ))
    }
    fn validate_batch(
        state: &Self::State,
        changes: impl Iterator<Item = (S::Key, Self::Delta)> + Clone,
    ) -> Result<()> {
        H::validate_batch(&state.0, changes.clone().map(|(id, delta)| (id, delta.0)))?;
        T::validate_batch(&state.1, changes.map(|(id, delta)| (id, delta.1)))
    }
    fn preview_nulls<R>(
        row: &S::Row,
        indices: &[usize],
        read: impl FnOnce(&S::Row) -> Result<R>,
    ) -> Result<R> {
        if indices.binary_search(&H::Position::INDEX).is_ok() {
            H::preview_null(row, |row| T::preview_nulls(row, indices, read))
        } else {
            T::preview_nulls(row, indices, read)
        }
    }
    fn clear_nulls(row: &mut S::Row, indices: &[usize]) {
        if indices.binary_search(&H::Position::INDEX).is_ok() {
            H::clear_reference(row);
        }
        T::clear_nulls(row, indices);
    }
    fn remove_batch_old(state: &mut Self::State, id: S::Key, delta: Self::Delta) {
        H::remove_batch_old(&mut state.0, id, delta.0);
        T::remove_batch_old(&mut state.1, id, delta.1);
    }
    fn commit_batch_new(state: &mut Self::State, id: S::Key, delta: Self::Delta) {
        H::commit_batch_new(&mut state.0, id, delta.0);
        T::commit_batch_new(&mut state.1, id, delta.1);
    }

    #[inline(always)]
    fn commit(state: &mut Self::State, id: S::Key, delta: Self::Delta) {
        H::commit(&mut state.0, id, delta.0);
        T::commit(&mut state.1, id, delta.1);
    }
    fn incoming(
        state: &Self::State,
        index: usize,
        key: S::Key,
        visit: impl FnMut(S::Key) -> Result<()>,
    ) -> Result<()> {
        if index == 0 {
            H::incoming(&state.0, key, visit)
        } else {
            T::incoming(&state.1, index - 1, key, visit)
        }
    }
    fn clear(state: &mut Self::State) {
        H::clear(&mut state.0);
        T::clear(&mut state.1);
    }
    fn visit_references(
        row: &S::Row,
        visit: &mut impl FnMut(usize, S::Key) -> Result<()>,
    ) -> Result<()> {
        if let Some((table, _, key)) = H::reference(row)? {
            visit(table, key)?;
        }
        T::visit_references(row, visit)
    }
}
const fn flatten_indexes<const N: usize>(mut node: &MetaNode<IndexMeta>) -> [IndexMeta; N] {
    let mut out = [IndexMeta {
        position: 0,
        target: None,
    }; N];
    let mut count = 0;
    while let MetaNode::Cons { head, tail } = node {
        assert!(count < N, "index list count mismatch");
        out[count] = *head;
        count += 1;
        node = tail;
    }
    assert!(count == N, "index list count mismatch");
    out
}
impl<S: TableSpec, L: IndexChain<S>, const N: usize> sealed::Tuple<S> for List<L, N> {}
impl<S: TableSpec, L: IndexChain<S>, const N: usize> Indexes<S> for List<L, N> {
    type State = L::State;
    type Delta = L::Delta;
    const BULK_CLEAR: bool = L::BULK_CLEAR;
    const POLICY: [u8; 32] = L::POLICY;
    const METADATA: &'static [IndexMeta] = &flatten_indexes::<N>(L::META);
    fn new() -> Self::State {
        let () = const {
            assert!(L::LEN == N, "index list count mismatch");
        };
        L::new()
    }
    fn prepare(
        state: &Self::State,
        id: S::Key,
        old: Option<&S::Row>,
        new: Option<&S::Row>,
        check: &mut impl FnMut(usize, S::Key) -> Result<bool>,
    ) -> Result<Self::Delta> {
        L::prepare(state, id, old, new, check)
    }
    fn prepare_batch(
        state: &Self::State,
        id: S::Key,
        old: Option<&S::Row>,
        new: Option<&S::Row>,
        check: &mut impl FnMut(usize, S::Key) -> Result<bool>,
        affected: &std::collections::BTreeSet<S::Key>,
    ) -> Result<Self::Delta> {
        L::prepare_batch(state, id, old, new, check, affected)
    }
    fn validate_batch(
        state: &Self::State,
        changes: impl Iterator<Item = (S::Key, Self::Delta)> + Clone,
    ) -> Result<()> {
        L::validate_batch(state, changes)
    }
    fn preview_nulls<R>(
        row: &S::Row,
        indices: &[usize],
        read: impl FnOnce(&S::Row) -> Result<R>,
    ) -> Result<R> {
        L::preview_nulls(row, indices, read)
    }
    fn clear_nulls(row: &mut S::Row, indices: &[usize]) {
        L::clear_nulls(row, indices)
    }
    fn remove_batch_old(state: &mut Self::State, id: S::Key, delta: Self::Delta) {
        L::remove_batch_old(state, id, delta)
    }
    fn commit_batch_new(state: &mut Self::State, id: S::Key, delta: Self::Delta) {
        L::commit_batch_new(state, id, delta)
    }

    fn commit(state: &mut Self::State, id: S::Key, delta: Self::Delta) {
        L::commit(state, id, delta)
    }
    fn incoming(
        state: &Self::State,
        index: usize,
        key: S::Key,
        visit: impl FnMut(S::Key) -> Result<()>,
    ) -> Result<()> {
        L::incoming(state, index, key, visit)
    }
    fn clear(state: &mut Self::State) {
        L::clear(state)
    }
    fn visit_references(
        row: &S::Row,
        visit: &mut impl FnMut(usize, S::Key) -> Result<()>,
    ) -> Result<()> {
        L::visit_references(row, visit)
    }
}
pub trait IndexAt<S: TableSpec, P: Position>: Indexes<S> + sealed::At<S, P> {
    type Definition: Definition<S>;
    fn storage(state: &Self::State) -> &<Self::Definition as Definition<S>>::Storage;
}
#[doc(hidden)]
pub trait IndexLookup<S: TableSpec, P: Position>: IndexChain<S> + sealed::Lookup<S, P> {
    type Definition: Definition<S>;
    fn storage(state: &Self::State) -> &<Self::Definition as Definition<S>>::Storage;
}
impl<S, H, T> sealed::Lookup<S, I0> for Cons<H, T>
where
    S: TableSpec,
    H: Definition<S>,
    T: IndexChain<S>,
{
}
impl<S, H, T> IndexLookup<S, I0> for Cons<H, T>
where
    S: TableSpec,
    H: Definition<S>,
    T: IndexChain<S>,
{
    type Definition = H;
    fn storage(state: &Self::State) -> &H::Storage {
        &state.0
    }
}
impl<S, H, T, P> sealed::Lookup<S, Next<P>> for Cons<H, T>
where
    S: TableSpec,
    H: Definition<S>,
    T: IndexChain<S> + IndexLookup<S, P>,
    P: Position,
{
}
impl<S, H, T, P> IndexLookup<S, Next<P>> for Cons<H, T>
where
    S: TableSpec,
    H: Definition<S>,
    T: IndexChain<S> + IndexLookup<S, P>,
    P: Position,
{
    type Definition = T::Definition;
    fn storage(state: &Self::State) -> &<Self::Definition as Definition<S>>::Storage {
        T::storage(&state.1)
    }
}
impl<S: TableSpec, L: IndexLookup<S, P>, P: Position, const N: usize> sealed::At<S, P>
    for List<L, N>
{
}
impl<S: TableSpec, L: IndexLookup<S, P>, P: Position, const N: usize> IndexAt<S, P> for List<L, N> {
    type Definition = L::Definition;
    fn storage(state: &Self::State) -> &<Self::Definition as Definition<S>>::Storage {
        L::storage(state)
    }
}

pub struct IndexView<'a, S: TableSpec, D: OrderedDefinition<S>> {
    pub(crate) storage: &'a D::Storage,
    marker: PhantomData<S>,
}
impl<'a, S: TableSpec, D: OrderedDefinition<S>> IndexView<'a, S, D> {
    pub(crate) fn new(storage: &'a D::Storage) -> Self {
        Self {
            storage,
            marker: PhantomData,
        }
    }
    pub fn len(&self) -> usize {
        D::ordered(self.storage).len()
    }
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
    pub fn scan(
        &self,
        bounds: (Bound<D::Key>, Bound<D::Key>),
        after: Option<(D::Key, S::Key)>,
        out: &mut [(D::Key, S::Key)],
    ) -> Result<usize> {
        D::ordered(self.storage).scan(bounds, after, out)
    }
    pub fn first(&self, key: D::Key) -> Option<S::Key> {
        D::ordered(self.storage).conflict(key, None)
    }
    /// Consume this lightweight view into a bounded lazy entry iterator. The
    /// visit bound applies before caller filter/take combinators.
    pub fn entries(
        self,
        bounds: (Bound<D::Key>, Bound<D::Key>),
        after: Option<(D::Key, S::Key)>,
        max_visits: usize,
    ) -> Result<impl Iterator<Item = Result<(D::Key, S::Key)>> + 'a> {
        let cursor = if max_visits == 0 {
            None
        } else {
            Some(D::ordered(self.storage).entries(bounds, after)?)
        };
        Ok(crate::query::Entries::new(cursor, max_visits))
    }
}
