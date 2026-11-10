//! Statically closed recursive schema lists and typed positions.
//!
//! Ordinary Rust implements these declarations. No external schema generator or
//! runtime registration is required. `Tables::CHECK` must be evaluated before
//! construction or binding; it checks only newly compiled schema metadata.
use crate::{
    PrimaryKey, Result,
    backend::{Backend, RowStorage},
    database::{ChildList, Children, End},
    index::{IndexMeta, Indexes},
};
use core::{any::TypeId, marker::PhantomData};

mod sealed {
    pub trait Position {}
    pub trait Tables<D> {}
    pub trait TableAt<D, P> {}
    pub trait Chain<D> {}
    pub trait Lookup<D, P> {}
}

/// A compile-time list position. Only the library's recursive positions exist.
pub trait Position: sealed::Position + 'static {
    const INDEX: usize;
}

/// The first table or index position.
#[derive(Clone, Copy, Debug, Default)]
pub struct I0;
impl sealed::Position for I0 {}
impl Position for I0 {
    const INDEX: usize = 0;
}

/// The position immediately following `P`; carries no runtime state.
#[derive(Clone, Copy, Debug, Default)]
pub struct Next<P: Position>(PhantomData<fn() -> P>);
impl<P: Position> sealed::Position for Next<P> {}
impl<P: Position> Position for Next<P> {
    const INDEX: usize = P::INDEX.checked_add(1).expect("schema position overflow");
}
pub type I1 = Next<I0>;
pub type I2 = Next<I1>;
pub type I3 = Next<I2>;
pub type I4 = Next<I3>;
pub type I5 = Next<I4>;
pub type I6 = Next<I5>;
pub type I7 = Next<I6>;

/// One reusable table declaration; storage and row ownership stay explicit.
///
/// `POLICY` must cover row validity, field interpretation and any custom helpers
/// or configuration. Index and backend policies are separate compiled inputs.
///
/// # Safety
/// Shared row access and any aliases must not mutate logical row contents or
/// projected keys. In particular, mutable stable cells cannot back indexed or
/// referenced values through an independently writable alias. Validation and
/// projections are pure, deterministic functions of the row's immutable value;
/// their complete helper/configuration meaning is included in POLICY. Every
/// selected custom index obeys its exact maintenance and ownership contract.
/// NyxusData or HylixValue alone does not prove these stronger row invariants.
pub unsafe trait TableSpec: Sized + 'static {
    type Key: PrimaryKey;
    type Row: RowStorage<Self::Backend>;
    type Backend: Backend<Self>;
    type Indexes: Indexes<Self>;
    type Position: Position;
    const POLICY: [u8; 32];

    /// Pure business validation, called before any table/index mutation.
    /// Validation must not perform external effects or reenter table mutation.
    fn validate(_: &Self::Row) -> Result<()> {
        Ok(())
    }
}

/// A complete connected ownership domain, including every relationship target.
///
/// Public table IDs retain their table-specific API context; a shared resource-
/// free key representation keeps bounded relationship planning compact.
pub trait DatabaseSpec: Sized + 'static {
    type Key: PrimaryKey;
    type Tables: Tables<Self>;
    const POLICY: [u8; 32];
}

/// Fresh compiler metadata. No TypeId or schema pointer is persisted.
#[derive(Clone, Copy)]
pub struct TableMeta {
    pub type_id: TypeId,
    pub position: usize,
    pub indexes: &'static [IndexMeta],
}

/// Empty tail of a structural schema list.
pub struct Nil;
/// One schema element and its remaining structural list; no values are stored.
pub struct Cons<H, T>(PhantomData<fn() -> (H, T)>);
/// Exact source count supplied by list!. The checked chain owns the metadata;
/// an incorrect explicit N is rejected during const flattening.
pub struct List<L, const N: usize>(PhantomData<fn() -> L>);

#[doc(hidden)]
pub enum MetaNode<T: 'static> {
    Nil,
    Cons { head: T, tail: &'static MetaNode<T> },
}

/// A closed finite database list. Metadata arrays have exactly the source count;
/// there is no product arity limit or external metadata implementation.
pub trait Tables<D: DatabaseSpec>: sealed::Tables<D> + 'static {
    #[doc(hidden)]
    type Children: ChildList<D>;
    const METADATA: &'static [TableMeta];
    const CHECK: ();
}
// Evaluate only compiler-produced metadata, never saved state or live rows.
pub(crate) const fn has_target(indexes: &[IndexMeta], position: usize) -> bool {
    let mut index = 0;
    while index < indexes.len() {
        if let Some(target) = indexes[index].target
            && target.position == position
        {
            return true;
        }
        index += 1;
    }
    false
}

pub(crate) const fn has_incoming(tables: &[TableMeta], position: usize) -> bool {
    let mut table = 0;
    while table < tables.len() {
        if has_target(tables[table].indexes, position) {
            return true;
        }
        table += 1;
    }
    false
}

pub(crate) const fn has_null_target(indexes: &[IndexMeta]) -> bool {
    let mut index = 0;
    while index < indexes.len() {
        if let Some(target) = indexes[index].target
            && matches!(target.rule, crate::DeleteRule::SetNull)
        {
            return true;
        }
        index += 1;
    }
    false
}

pub(crate) const fn has_set_null(tables: &[TableMeta]) -> bool {
    let mut table = 0;
    while table < tables.len() {
        if has_null_target(tables[table].indexes) {
            return true;
        }
        table += 1;
    }
    false
}

/// Select the actual schema at a recursive position in a checked database list.
pub trait TableAt<D: DatabaseSpec, P: Position>: Tables<D> + sealed::TableAt<D, P> {
    type Table: TableSpec<Key = D::Key>;
}

#[doc(hidden)]
pub trait TableChain<D: DatabaseSpec>: sealed::Chain<D> + 'static {
    type Children: ChildList<D>;
    const LEN: usize;
    const META: &'static MetaNode<TableMeta>;
}
impl<D: DatabaseSpec> sealed::Chain<D> for Nil {}
impl<D: DatabaseSpec> TableChain<D> for Nil {
    type Children = End;
    const LEN: usize = 0;
    const META: &'static MetaNode<TableMeta> = &MetaNode::Nil;
}
impl<D, H, T> sealed::Chain<D> for Cons<H, T>
where
    D: DatabaseSpec,
    H: TableSpec<Key = D::Key>,
    T: TableChain<D>,
{
}
impl<D, H, T> TableChain<D> for Cons<H, T>
where
    D: DatabaseSpec,
    H: TableSpec<Key = D::Key>,
    T: TableChain<D>,
{
    type Children = Children<H, T::Children>;
    const LEN: usize = 1usize.checked_add(T::LEN).expect("schema count overflow");
    const META: &'static MetaNode<TableMeta> = &MetaNode::Cons {
        head: TableMeta {
            type_id: TypeId::of::<H>(),
            position: H::Position::INDEX,
            indexes: H::Indexes::METADATA,
        },
        tail: T::META,
    };
}
const fn flatten_tables<const N: usize>(mut node: &MetaNode<TableMeta>) -> [TableMeta; N] {
    let mut out = [TableMeta {
        type_id: TypeId::of::<()>(),
        position: 0,
        indexes: &[],
    }; N];
    let mut count = 0;
    while let MetaNode::Cons { head, tail } = node {
        assert!(count < N, "schema list count mismatch");
        out[count] = *head;
        count += 1;
        node = tail;
    }
    assert!(count == N, "schema list count mismatch");
    out
}

const fn validate_tables<const N: usize>(tables: &[TableMeta]) {
    assert!(tables.len() == N, "schema list count mismatch");
    let mut table = 0;
    while table < N {
        assert!(
            tables[table].position == table,
            "table position must match its list position"
        );
        let mut prior = 0;
        while prior < table {
            assert!(
                !core::intrinsics::reflection::type_id_eq(
                    tables[prior].type_id,
                    tables[table].type_id
                ),
                "a database cannot repeat a table declaration"
            );
            prior += 1;
        }
        let indexes = tables[table].indexes;
        let mut index = 0;
        while index < indexes.len() {
            assert!(
                indexes[index].position == index,
                "index position must match its list position"
            );
            if let Some(target) = indexes[index].target {
                assert!(
                    target.position < N,
                    "foreign target is missing from the database"
                );
                assert!(
                    core::intrinsics::reflection::type_id_eq(
                        target.type_id,
                        tables[target.position].type_id
                    ),
                    "foreign target type does not match its database position"
                );
            }
            index += 1;
        }
        table += 1;
    }
    // Cyclic cascade relationships are permitted. Actual deletion is a bounded
    // graph plan with identity deduplication; outcome depends on live rows and
    // policies, not schema topology alone.
}

impl<D: DatabaseSpec, L: TableChain<D>, const N: usize> sealed::Tables<D> for List<L, N> {}
impl<D: DatabaseSpec, L: TableChain<D>, const N: usize> Tables<D> for List<L, N> {
    type Children = L::Children;
    const METADATA: &'static [TableMeta] = &flatten_tables::<N>(L::META);
    const CHECK: () = {
        assert!(L::LEN == N, "schema list count mismatch");
        validate_tables::<N>(Self::METADATA);
    };
}

#[doc(hidden)]
pub trait TableLookup<D: DatabaseSpec, P: Position>: TableChain<D> + sealed::Lookup<D, P> {
    type Table: TableSpec<Key = D::Key>;
}
impl<D, H, T> sealed::Lookup<D, I0> for Cons<H, T>
where
    D: DatabaseSpec,
    H: TableSpec<Key = D::Key>,
    T: TableChain<D>,
{
}
impl<D, H, T> TableLookup<D, I0> for Cons<H, T>
where
    D: DatabaseSpec,
    H: TableSpec<Key = D::Key>,
    T: TableChain<D>,
{
    type Table = H;
}
impl<D, H, T, P> sealed::Lookup<D, Next<P>> for Cons<H, T>
where
    D: DatabaseSpec,
    H: TableSpec<Key = D::Key>,
    T: TableChain<D> + TableLookup<D, P>,
    P: Position,
{
}
impl<D, H, T, P> TableLookup<D, Next<P>> for Cons<H, T>
where
    D: DatabaseSpec,
    H: TableSpec<Key = D::Key>,
    T: TableChain<D> + TableLookup<D, P>,
    P: Position,
{
    type Table = T::Table;
}
impl<D: DatabaseSpec, L: TableLookup<D, P>, P: Position, const N: usize> sealed::TableAt<D, P>
    for List<L, N>
{
}
impl<D: DatabaseSpec, L: TableLookup<D, P>, P: Position, const N: usize> TableAt<D, P>
    for List<L, N>
{
    type Table = L::Table;
}
