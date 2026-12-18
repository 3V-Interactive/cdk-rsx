//! Storage adapters. Their privileged entry points require a library-issued permit.
use crate::{Key, PrimaryKey, Result, index::Indexes, schema::TableSpec};
use cdk_rsx_store::{Access, Detached, MemoryKey, ModuleMemory, ModuleRef, Scope};
use core::ops::Bound;

mod native;
pub use native::Nyxus;
#[cfg(feature = "hylix")]
mod stable;
#[cfg(feature = "hylix")]
pub use stable::Hylix;
#[cfg(feature = "hylix")]
pub(crate) use stable::StableRows;
#[cfg(feature = "hylix")]
pub(crate) use stable::transform_values as stable_transform_values;
#[cfg(feature = "minima")]
mod minima;
#[cfg(feature = "minima")]
pub use minima::Minima;

// ThinLTO can inline every SlotArena operation into its callers. Keep a
// reference to the Minima object until the linker picks up its policy section.
// The linker can then discard the pointer without adding a runtime call.
#[cfg(all(feature = "minima", target_family = "wasm"))]
#[used(compiler)]
static MINIMA_POLICIES: fn(&cdk_rsx_collections_minima::SlotId, &mut [u8]) =
    <cdk_rsx_collections_minima::SlotId as cdk_rsx_engine_minima::Fixed>::encode;

/// Unforgeable authority for infrastructure operations; applications use Database.
pub struct Permit(());
pub(crate) const PERMIT: Permit = Permit(());

/// Optional transient resources. No byte provider or workspace is persisted.
#[derive(Clone, Default)]
pub struct Resources {
    #[cfg(feature = "minima")]
    pub(crate) minima: Option<MinimaResources>,
}
#[cfg(feature = "minima")]
#[derive(Clone)]
pub(crate) struct MinimaResources {
    pub root: cdk_rsx_engine_minima::Root,
    pub storage: std::rc::Rc<std::cell::RefCell<dyn cdk_rsx_engine_minima::Storage>>,
    pub buffer: std::rc::Rc<std::cell::RefCell<cdk_rsx_engine_minima::NodeBuffer>>,
}
impl Resources {
    #[cfg(feature = "minima")]
    pub fn minima<T: cdk_rsx_engine_minima::Storage + 'static>(
        root: cdk_rsx_engine_minima::Root,
        storage: std::rc::Rc<std::cell::RefCell<T>>,
    ) -> Result<Self> {
        if !storage
            .try_borrow()
            .map_err(|_| crate::Error::Resource)?
            .same_root(&root)
        {
            return Err(crate::Error::Resource);
        }
        Ok(Self {
            minima: Some(MinimaResources {
                root,
                storage,
                buffer: std::rc::Rc::new(std::cell::RefCell::new(
                    cdk_rsx_engine_minima::NodeBuffer::new(),
                )),
            }),
        })
    }
}

/// One operation reuses its initialized Minima workspace. Ordinary engines do
/// not initialize it or acquire a Minima provider.
pub struct Context<'a> {
    #[cfg_attr(not(feature = "minima"), allow(dead_code))]
    pub(crate) resources: &'a Resources,
    #[cfg(feature = "minima")]
    pub(crate) buffer: Option<std::cell::RefMut<'a, cdk_rsx_engine_minima::NodeBuffer>>,
}
impl<'a> Context<'a> {
    pub(crate) fn new(resources: &'a Resources) -> Self {
        Self {
            resources,
            #[cfg(feature = "minima")]
            buffer: None,
        }
    }
}

/// Exact mutable ordered entries. Keys are immutable resource-free values.
/// Implementations must preserve every entry, perform exact removal and trap on
/// storage failure after mutation. Read methods never change logical contents.
pub trait OrderedStorage<K: Key, I: PrimaryKey>: 'static {
    const POLICY: [u8; 32];
    fn new() -> Self;
    fn len(&self) -> usize;
    fn insert(&mut self, key: K, id: I);
    fn remove(&mut self, key: K, id: I);
    fn clear(&mut self);
    fn conflict(&self, key: K, skip: Option<I>) -> Option<I>;
    fn equal(&self, key: K, visit: impl FnMut(I) -> Result<()>) -> Result<()>;
    fn scan(
        &self,
        bounds: (Bound<K>, Bound<K>),
        after: Option<(K, I)>,
        out: &mut [(K, I)],
    ) -> Result<usize>;
    /// Seek once, then lazily read exact ordered entries without a result array.
    fn entries(
        &self,
        bounds: (Bound<K>, Bound<K>),
        after: Option<(K, I)>,
    ) -> Result<impl Iterator<Item = Result<(K, I)>> + '_>;
}

/// Complete private state of one table memory. No mutable reference is exposed
/// through the application-facing API. Only reviewed adapters receive a permit.
#[doc(hidden)]
pub type State<S> = StoredState<
    <<S as TableSpec>::Row as RowStorage<<S as TableSpec>::Backend>>::Rows<<S as TableSpec>::Key>,
    <<S as TableSpec>::Indexes as Indexes<S>>::State,
>;

/// Concrete field carriers keep compiler reflection free of unresolved schema
/// associated projections. Schema semantics live in the enclosing Memory.
#[doc(hidden)]
pub struct StoredState<R, I> {
    pub(crate) rows: R,
    pub(crate) indexes: I,
}
impl<R, I> StoredState<R, I> {
    /// Construct fresh private state inside a trusted backend implementation.
    pub fn new(_: &Permit, rows: R, indexes: I) -> Self {
        Self { rows, indexes }
    }

    /// Transfer state components during a trusted representation conversion.
    pub fn into_parts(self, _: &Permit) -> (R, I) {
        (self.rows, self.indexes)
    }
}
// SAFETY: both actual fields recursively own only admitted retained data.
unsafe impl<R: cdk_rsx_engine_nyxus::NyxusData, I: cdk_rsx_engine_nyxus::NyxusData>
    cdk_rsx_engine_nyxus::NyxusData for StoredState<R, I>
{
    const __NYXUS_POLICY: [u8; 32] = crate::POLICY;
}
#[cfg(feature = "hylix")]
impl<R: cdk_rsx_engine_hylix::HylixValue, I: cdk_rsx_engine_hylix::HylixValue>
    cdk_rsx_engine_hylix::Codec for StoredState<R, I>
{
    const __CODEC_POLICY: [u8; 32] = crate::POLICY;
    const SIZE: usize = R::SIZE + I::SIZE;
    fn encode(&self, out: &mut [u8]) {
        self.rows.encode(&mut out[..R::SIZE]);
        self.indexes.encode(&mut out[R::SIZE..]);
    }
    fn decode(bytes: &[u8]) -> cdk_rsx_engine_hylix::Result<Self> {
        if bytes.len() != Self::SIZE {
            return Err(cdk_rsx_engine_hylix::Error::Bounds);
        }
        Ok(Self {
            rows: R::decode(&bytes[..R::SIZE])?,
            indexes: I::decode(&bytes[R::SIZE..])?,
        })
    }
}
#[cfg(feature = "hylix")]
// SAFETY: fieldwise stable ownership; decoded Drop remains inert.
unsafe impl<R: cdk_rsx_engine_hylix::HylixValue, I: cdk_rsx_engine_hylix::HylixValue>
    cdk_rsx_engine_hylix::HylixValue for StoredState<R, I>
{
    fn retire(
        self,
        storage: &mut dyn cdk_rsx_engine_hylix::Storage,
    ) -> cdk_rsx_engine_hylix::Result<()> {
        self.rows.retire(storage)?;
        self.indexes.retire(storage)
    }
}

/// Storage family independent of a schema marker, keeping collection algorithms
/// monomorphized only for the actual stored key and row types.
pub trait Engine: Sized + 'static {
    type Ordered<K: Key, I: PrimaryKey>: OrderedStorage<K, I>;
    const POLICY: [u8; 32];
}

/// Actual schema association of a private table module, used by closed owning
/// child groups without unresolved associated fields in physical reflection.
#[doc(hidden)]
pub trait TableMemory: ModuleMemory {
    type Schema: TableSpec;
}

/// A synchronous lending cursor: only mapped application values can leave its
/// callback, while the current borrowed row remains inside that read operation.
pub trait RowCursor<R, I: PrimaryKey> {
    fn read_next<T>(
        &mut self,
        context: &mut Context<'_>,
        read: impl FnOnce(I, &R, &mut Context<'_>) -> Result<T>,
    ) -> Result<Option<T>>;
}

/// Primary-presence policy for privileged backend row edits.
#[doc(hidden)]
#[derive(Clone, Copy)]
pub enum WriteMode {
    Insert,
    Replace,
    Upsert,
}
impl WriteMode {
    pub fn check(self, present: bool) -> Result<()> {
        match (self, present) {
            (Self::Insert, true) => Err(crate::Error::DuplicatePrimary),
            (Self::Replace, false) => Err(crate::Error::MissingRow),
            _ => Ok(()),
        }
    }
}

/// Engine-specific row ownership and primary storage. These operations manipulate
/// only caller-owned storage; Ashroot never exposes its private stored Rows.
pub trait RowStorage<E: Engine>: Sized + 'static {
    type Rows<I: PrimaryKey>: 'static;
    type Input<'a>;
    fn candidate<'a, 's>(input: &'a Self::Input<'s>) -> &'a Self;
    fn new<I: PrimaryKey>(context: &mut Context<'_>) -> Result<Self::Rows<I>>;
    fn get<I: PrimaryKey, R>(
        rows: &Self::Rows<I>,
        key: I,
        context: &mut Context<'_>,
        read: impl FnOnce(Option<&Self>, &mut Context<'_>) -> Result<R>,
    ) -> Result<R>;
    /// Prepare one replacement from immutable current data, then install its
    /// actual owning input. Mode checks precede the callback. A callback error
    /// changes nothing; after callback success every installation failure traps,
    /// because the callback may already have committed approved index changes.
    /// Provider/workspace views end before callbacks; Context may retain its
    /// reusable buffer until the database releases it for an application factory.
    fn edit_with<'a, I: PrimaryKey, T>(
        rows: &mut Self::Rows<I>,
        key: I,
        mode: WriteMode,
        context: &mut Context<'_>,
        prepare: impl FnOnce(Option<&Self>, &mut Context<'_>) -> Result<(Self::Input<'a>, T)>,
    ) -> Result<T> {
        let (input, output) = Self::get(rows, key, context, |old, context| {
            mode.check(old.is_some())?;
            prepare(old, context)
        })?;
        Self::put(rows, key, input, context);
        Ok(output)
    }
    /// Test primary identity without decoding its payload. Live address and
    /// ownership checks remain part of each backend's presence operation.
    fn contains<I: PrimaryKey>(
        rows: &Self::Rows<I>,
        key: I,
        context: &mut Context<'_>,
    ) -> Result<bool>;
    fn len<I: PrimaryKey>(rows: &Self::Rows<I>) -> usize;
    /// Construct an ordered cursor. Mapping starts only when it advances.
    fn cursor<I: PrimaryKey>(
        rows: &Self::Rows<I>,
        bounds: (Bound<I>, Bound<I>),
        after: Option<I>,
    ) -> impl RowCursor<Self, I> + '_;
    fn keys<I: PrimaryKey>(
        rows: &Self::Rows<I>,
        context: &mut Context<'_>,
        limit: usize,
        out: &mut Vec<I>,
    ) -> Result<()>;
    fn scan_keys<I: PrimaryKey>(
        rows: &Self::Rows<I>,
        bounds: (Bound<I>, Bound<I>),
        after: Option<I>,
        out: &mut [I],
        context: &mut Context<'_>,
    ) -> Result<usize>;
    fn visit_rows<I: PrimaryKey>(
        rows: &Self::Rows<I>,
        bounds: (Bound<I>, Bound<I>),
        after: Option<I>,
        limit: usize,
        context: &mut Context<'_>,
        visit: impl FnMut(I, &Self, &mut Context<'_>) -> Result<()>,
    ) -> Result<usize>;
    fn put<'a, I: PrimaryKey>(
        rows: &mut Self::Rows<I>,
        key: I,
        input: Self::Input<'a>,
        context: &mut Context<'_>,
    );
    /// Consume actual private primary ownership during an owner conversion.
    /// Decoded aliases must never be passed to this operation.
    fn retire_rows<I: PrimaryKey>(rows: Self::Rows<I>, context: &mut Context<'_>) -> Result<()>;
    /// Reset the actual private primary owner, retiring every displaced value.
    /// No borrowed/decoded descriptor may be supplied as `rows`.
    fn clear<I: PrimaryKey>(rows: &mut Self::Rows<I>, context: &mut Context<'_>) -> Result<()> {
        let empty = Self::new::<I>(context)?;
        Self::retire_rows::<I>(core::mem::replace(rows, empty), context)
    }

    fn edit<I: PrimaryKey>(
        rows: &mut Self::Rows<I>,
        key: I,
        context: &mut Context<'_>,
        edit: impl FnOnce(&mut Self),
    );
    fn remove<I: PrimaryKey>(rows: &mut Self::Rows<I>, key: I, context: &mut Context<'_>);
    /// Lend the current row to fallible preflight, then remove its actual owner.
    /// Missing rows and callback errors precede mutation. Once the callback
    /// succeeds, removal/retirement failures must trap rather than return Err.
    fn remove_with<I: PrimaryKey, T>(
        rows: &mut Self::Rows<I>,
        key: I,
        context: &mut Context<'_>,
        before_remove: impl FnOnce(&Self, &mut Context<'_>) -> Result<T>,
    ) -> Result<T> {
        let output = Self::get(rows, key, context, |old, context| {
            before_remove(old.ok_or(crate::Error::MissingRow)?, context)
        })?;
        Self::remove(rows, key, context);
        Ok(output)
    }
}

/// Backend contract for a private table module.
///
/// # Safety
/// Memory must admit the complete State representation and ownership. Privileged
/// methods must honor the supplied permit and existing Store frame. Input moves
/// each owner exactly once; discarded/replaced/deleted owners retire exactly once.
/// Read callbacks lend immutable snapshots and cannot create owners. Never expose
/// Data, keys or raw module construction through another safe public surface.
pub unsafe trait Backend<S: TableSpec<Backend = Self>>: Engine {
    type Memory: ModuleMemory<Children = ()>
        + TableMemory<Schema = S>
        + cdk_rsx_memory_abi::CatalogSpec;
    /// Opt into fallible preparation under a native module write loan. Acquiring
    /// that loan and returning a preflight error must publish no logical change.
    /// After a successful callback, installation/publication failures must trap.
    /// Stable record adapters that eagerly mark writes dirty retain the default.
    const PREPARE_IN_WRITE: bool = false;
    fn key(permit: &Permit) -> &'static MemoryKey<Self::Memory>;
    fn into_state(permit: &Permit, data: <Self::Memory as ModuleMemory>::Data) -> Result<State<S>>;
    fn from_state(permit: &Permit, state: State<S>)
    -> Result<<Self::Memory as ModuleMemory>::Data>;
    fn create<'s>(
        permit: &Permit,
        scope: &Scope<'s>,
        context: &mut Context<'_>,
    ) -> Result<Detached<'s, Self::Memory>>;
    fn read<A: Access, R>(
        permit: &Permit,
        memory: ModuleRef<Self::Memory>,
        access: &A,
        read: impl FnOnce(&State<S>) -> Result<R>,
    ) -> Result<R>;
    fn write<R>(
        permit: &Permit,
        memory: ModuleRef<Self::Memory>,
        scope: &Scope<'_>,
        write: impl FnOnce(&mut State<S>) -> Result<R>,
    ) -> Result<R>;
}

pub(crate) fn entry_bounds<K: Key, I: PrimaryKey>(
    bounds: (Bound<K>, Bound<K>),
    after: Option<(K, I)>,
) -> Result<(Bound<(K, I)>, Bound<(K, I)>)> {
    let lower = match bounds.0 {
        Bound::Unbounded => Bound::Unbounded,
        Bound::Included(k) => Bound::Included((k, I::MIN)),
        Bound::Excluded(k) => Bound::Excluded((k, I::MAX)),
    };
    let upper = match bounds.1 {
        Bound::Unbounded => Bound::Unbounded,
        Bound::Included(k) => Bound::Included((k, I::MAX)),
        Bound::Excluded(k) => Bound::Excluded((k, I::MIN)),
    };
    let lower = match (lower, after) {
        (b, None) => b,
        (Bound::Unbounded, Some(a)) => Bound::Excluded(a),
        (Bound::Included(b), Some(a)) if a >= b => Bound::Excluded(a),
        (Bound::Excluded(b), Some(a)) if a > b => Bound::Excluded(a),
        (b, _) => b,
    };
    // Invalid or empty ranges are handled by each adapter before B-tree range().
    Ok((lower, upper))
}
pub(crate) fn empty_bounds<K: Ord>(bounds: &(Bound<K>, Bound<K>)) -> bool {
    match (&bounds.0, &bounds.1) {
        (Bound::Included(a), Bound::Included(b)) => a > b,
        (Bound::Included(a) | Bound::Excluded(a), Bound::Included(b) | Bound::Excluded(b)) => {
            a >= b
        }
        _ => false,
    }
}

pub(crate) fn key_bounds<K: Key>(
    bounds: (Bound<K>, Bound<K>),
    after: Option<K>,
) -> (Bound<K>, Bound<K>) {
    let lower = match (bounds.0, after) {
        (bound, None) => bound,
        (Bound::Unbounded, Some(after)) => Bound::Excluded(after),
        (Bound::Included(key), Some(after)) if after >= key => Bound::Excluded(after),
        (Bound::Excluded(key), Some(after)) if after > key => Bound::Excluded(after),
        (bound, _) => bound,
    };
    (lower, bounds.1)
}
