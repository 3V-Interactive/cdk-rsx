//! Typed, replayable upgrade declarations and collection-independent traversal.
//!
//! A converter constructs the new root and declares changed collections through
//! statically compiled [`CollectionConversion`] adapters. It is replayed on each
//! copy turn; it must be deterministic, bounded, and free of external effects.
//! This is not a suspended Rust stack.
use super::migration::BirthWrite;
use super::*;
use crate::Codec;
use crate::codec::to_bytes;
use crate::object::Object;
use crate::storage::with_storage;
use std::collections::{BTreeMap, BTreeSet};

mod atomic;
mod engine;
mod tasks;
use engine::{Alias, Engine, Operation};
use tasks::{CollectionTask, RebuildCollection};

const DECLARATIONS_CHANGED: Error = Error::InvalidInput("upgrade declarations changed");

type Converter<S, T> = fn(&mut UpgradeContext<'_>, &S) -> Result<T>;

/// Statically compiled traversal adapter for an independently implemented
/// collection. This is a trusted storage implementation boundary, like
/// [`StoreWrite`], rather than a runtime plugin registry.
///
/// Source and target are copyable handles rooted at one resource each. The
/// target handle must be completely reconstructible from its resource identity;
/// any additional state belongs in that resource's persisted data. `create`
/// creates an empty target in the placement selected by the engine and validates
/// the source's collection contract. Source methods never mutate stored state.
///
/// A cursor identifies one source entry. `resume` opens a bounded transient
/// source scan and target builder after the saved cursor. `next` advances in a
/// deterministic order and returns a read capability without decoding a value.
/// After charging its static bound, `read` uses that capability; replay passes
/// `None` and must retrieve the same entry by its durable cursor. `insert`
/// preserves unique entry order and normal reference accounting. `finish`
/// flushes the builder before every bounded return. `validate` verifies completion (for
/// example equal source/target cardinality). Each method must do bounded work;
/// the Store charges the declared maximum cursor and value sizes per entry.
///
/// Nested conversions use the same allowance and persisted continuation engine.
/// Ordinary collection operations incur no adapter or scheduling overhead.
pub trait CollectionConversion: 'static {
    type Source: Codec + Copy + 'static;
    type Target: Codec + Copy + 'static;
    type Cursor: Codec;
    type Old: Codec;
    type New: Codec;
    type Session;
    type Entry;

    fn source_id(source: Self::Source) -> ResourceId;
    fn target_id(target: Self::Target) -> ResourceId;
    fn target_from_id(id: ResourceId) -> Self::Target;
    fn create(source: Self::Source, write: &mut dyn StoreWrite) -> Result<Self::Target>;
    fn resume(
        source: Self::Source,
        target: Self::Target,
        write: &mut dyn StoreWrite,
        after: Option<&Self::Cursor>,
    ) -> Result<Self::Session>;
    fn next(
        session: &mut Self::Session,
        read: &dyn StoreRead,
    ) -> Result<Option<(Self::Cursor, Self::Entry)>>;
    fn read(
        source: Self::Source,
        read: &dyn StoreRead,
        cursor: &Self::Cursor,
        entry: Option<Self::Entry>,
    ) -> Result<Self::Old>;
    fn insert(
        session: &mut Self::Session,
        write: &mut dyn StoreWrite,
        cursor: Self::Cursor,
        value: Self::New,
    ) -> Result<()>;
    fn finish(session: Self::Session, write: &mut dyn StoreWrite) -> Result<()>;
    fn validate(source: Self::Source, target: Self::Target, read: &dyn StoreRead) -> Result<()>;
}

/// A frozen, typed root converter. Prefer `upgrade_plan!` to generate the
/// identity from its source dependencies at build time. The raw constructor is
/// for generated tooling and hosts that already have a content fingerprint.
///
/// The identity must cover converter semantics and configuration, including
/// helpers outside the listed root file. Schema fingerprints alone are not a
/// converter identity. The store cannot prove a supplied fingerprint truthful.
pub struct UpgradePlan<S: MemoryContract, T: MemoryContract> {
    identity: PlanId,
    converter: Converter<S, T>,
}
impl<S: MemoryContract, T: MemoryContract> Copy for UpgradePlan<S, T> {}
impl<S: MemoryContract, T: MemoryContract> Clone for UpgradePlan<S, T> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<S: MemoryContract, T: MemoryContract> UpgradePlan<S, T> {
    pub const fn new(identity: PlanId, converter: Converter<S, T>) -> Self {
        const {
            let _ = S::OBJECT_CONTRACT;
            let _ = T::OBJECT_CONTRACT;
            assert!(
                S::VERSION > 0 && T::VERSION > S::VERSION,
                "migration target version must advance"
            );
            let () = S::VALIDATE;
            let () = T::VALIDATE;
        }
        Self {
            identity,
            converter,
        }
    }

    /// Stage a replacement root and freeze ordinary updates. Collection contents are
    /// copied by subsequent bounded [`Upgrade::step`] calls. Initialization and
    /// declaration failures roll back this entire command.
    pub fn begin<M: Memory>(
        &self,
        source: &Module<S>,
        store: &mut Store<M>,
    ) -> Result<Upgrade<S, T>> {
        let inner = Migration::begin_with_cursor(source, store, self.identity, |write, source| {
            let engine = Engine::create(write)?;
            let mut context = UpgradeContext::declaration(write, engine);
            let target = (self.converter)(&mut context, source)?;
            let declarations = context.finish()?;
            check_target(&declarations, &target)?;
            engine.save_root(write, &declarations.operations)?;
            Ok((target, Cursor::new(engine.id).encode()?))
        })?;
        Ok(Upgrade { inner, plan: *self })
    }

    pub fn open<M: Memory>(&self, store: &Store<M>) -> Result<Upgrade<S, T>> {
        self.open_named(store, "")
    }

    pub fn open_named<M: Memory>(&self, store: &Store<M>, instance: &str) -> Result<Upgrade<S, T>> {
        Ok(Upgrade {
            inner: Migration::open_named(store, instance, self.identity)?,
            plan: *self,
        })
    }
}

/// A resumable root upgrade. The library owns traversal cursors, cutover,
/// retirement bookkeeping, and abort. Host drain/admission policy remains the
/// application's responsibility, as with the low-level [`Migration`] API.
pub struct Upgrade<S: MemoryContract, T: MemoryContract> {
    inner: Migration<S, T>,
    plan: UpgradePlan<S, T>,
}
impl<S: MemoryContract, T: MemoryContract> Upgrade<S, T> {
    pub fn owner(&self) -> OwnerId {
        self.inner.owner()
    }

    pub fn progress<M: Memory>(&self, store: &Store<M>) -> Result<MigrationProgress> {
        self.inner.progress(store)
    }

    /// Perform one bounded host turn. During copying, each item charges the
    /// maximum cursor + old value + new value encoding sizes before reading the
    /// value. This is a cooperative logical-work bound, not an IC instruction
    /// bound. Cleanup uses the item allowance for the existing bounded ledger
    /// and reclaimer. At Ready the next call publishes the target root.
    ///
    /// No second semantic scan is required: the helper checks completion and
    /// target cardinality and writes each result through the target codec.
    pub fn step<M: Memory>(
        &self,
        store: &mut Store<M>,
        budget: WorkBudget,
    ) -> Result<MigrationProgress> {
        store.operation(|store| {
            if budget.remaining_items() == 0 {
                return Err(Error::BudgetExceeded);
            }
            match self.progress(store)?.phase {
                MigrationPhase::Copying => {
                    let progress = self.inner.step(
                        store,
                        budget,
                        |write, source, target, bytes, budget| {
                            let initial_items = budget.remaining_items();
                            let mut cursor = Cursor::decode(bytes)?;
                            let engine = Engine::open(write, cursor.registry)?;
                            let operations = engine.root(write)?;
                            let mut context = UpgradeContext::replay(
                                &operations,
                                write,
                                engine,
                                write.current_storage(),
                            );
                            let declared = (self.plan.converter)(&mut context, source)?;
                            let Declarations { mut tasks, .. } = context.finish()?;
                            if to_bytes(&declared)? != to_bytes(target)? {
                                return Err(Error::InvalidInput("upgrade target record changed"));
                            }
                            if cursor.task > tasks.len() {
                                return Err(Error::Corrupt("upgrade task cursor"));
                            }
                            while cursor.task < tasks.len() {
                                if !tasks[cursor.task].copy(write, engine, budget)? {
                                    if budget.remaining_items() == initial_items {
                                        return Err(Error::BudgetExceeded);
                                    }
                                    *bytes = cursor.encode()?;
                                    return Ok(Step::Continue);
                                }
                                cursor.task += 1;
                                if cursor.task < tasks.len() && budget.remaining_items() == 0 {
                                    *bytes = cursor.encode()?;
                                    return Ok(Step::Continue);
                                }
                            }
                            Ok(Step::Done)
                        },
                    )?;
                    if progress.phase == MigrationPhase::Validating {
                        // Structural checks are part of the typed helper. Custom
                        // semantic validation belongs in the low-level API.
                        self.inner
                            .validate_step(store, WorkBudget::new(1, 0), |_, _, _, _, _| {
                                Ok(Step::Done)
                            })
                    } else {
                        Ok(progress)
                    }
                }
                // A restart between the copy and the empty validation command is
                // supported even though ordinary callers never see this phase.
                MigrationPhase::Validating => {
                    self.inner
                        .validate_step(store, WorkBudget::new(1, 0), |_, _, _, _, _| Ok(Step::Done))
                }
                MigrationPhase::Ready => {
                    self.inner.activate(store)?;
                    self.progress(store)
                }
                MigrationPhase::Cleanup | MigrationPhase::Aborting => self
                    .inner
                    .cleanup_step(store, budget.remaining_items() as usize),
                MigrationPhase::Complete => Err(Error::StaleHandle),
            }
        })
    }

    /// Abandon a preactivation target. Continue calling `step` to perform
    /// bounded cleanup; the unchanged source becomes writable afterward.
    pub fn abort<M: Memory>(&self, store: &mut Store<M>) -> Result<()> {
        self.inner.abort(store)
    }
}

trait PlanningWrite: StoreWrite {
    fn supersede(&mut self, id: ResourceId) -> Result<()>;
    fn dispose_later(&mut self, id: ResourceId) -> Result<()>;
}
impl<W: StoreWrite> PlanningWrite for MigrationWrite<'_, W> {
    fn supersede(&mut self, id: ResourceId) -> Result<()> {
        self.retire_after_cutover(id)
    }
    fn dispose_later(&mut self, id: ResourceId) -> Result<()> {
        self.dispose_after_cutover(id)
    }
}

enum ContextMode<'a> {
    Create(&'a mut dyn PlanningWrite),
    Replay(&'a [Operation], &'a dyn StoreRead),
}

/// Deterministic, replayable conversion capability. Source access is read-only;
/// constructors can mutate only resources born in that constructor invocation.
///
/// Root/child converters describe bounded records. Collection adapters run the
/// same API per entry and persist a continuation for nested work. Previously
/// converted entries are never replayed. A shared source collection, child, or
/// object converts once: its first conversion determines the replacement, which
/// later aliases reuse after checking its source and target contracts.
pub struct UpgradeContext<'a> {
    mode: ContextMode<'a>,
    engine: Engine,
    storage: Storage,
    operations: Vec<Operation>,
    tasks: Vec<Box<dyn CollectionTask>>,
    failure: Option<Error>,
}
impl<'a> UpgradeContext<'a> {
    fn declaration(write: &'a mut dyn PlanningWrite, engine: Engine) -> Self {
        let storage = write.current_storage();
        Self {
            mode: ContextMode::Create(write),
            engine,
            storage,
            operations: Vec::new(),
            tasks: Vec::new(),
            failure: None,
        }
    }
    fn replay(
        operations: &'a [Operation],
        read: &'a dyn StoreRead,
        engine: Engine,
        storage: Storage,
    ) -> Self {
        Self {
            mode: ContextMode::Replay(operations, read),
            engine,
            storage,
            operations: Vec::new(),
            tasks: Vec::new(),
            failure: None,
        }
    }
    /// Read frozen source records and collection contents. No write capability
    /// is exposed, including when this declaration is replayed after reopening.
    pub fn read(&self) -> &dyn StoreRead {
        match &self.mode {
            ContextMode::Create(write) => *write,
            ContextMode::Replay(_, read) => *read,
        }
    }
    /// Construct a new persistent value once. The returned codec bytes and
    /// resource identities are saved and reused on subsequent conversion turns.
    /// Every live allocation must be reachable from the returned value.
    /// Initialization is application-authored bounded work, not a suspended task.
    pub fn create<H: Codec>(
        &mut self,
        init: impl FnOnce(&mut dyn StoreWrite) -> Result<H>,
    ) -> Result<H> {
        self.create_in(self.storage, init)
    }
    /// As `create`, with an explicit storage choice for this constructor.
    pub fn create_in<H: Codec>(
        &mut self,
        storage: Storage,
        init: impl FnOnce(&mut dyn StoreWrite) -> Result<H>,
    ) -> Result<H> {
        let result = self.create_inner(storage, init);
        self.remember_failure(result)
    }
    fn create_inner<H: Codec>(
        &mut self,
        storage: Storage,
        init: impl FnOnce(&mut dyn StoreWrite) -> Result<H>,
    ) -> Result<H> {
        let (value, operation) = match &mut self.mode {
            ContextMode::Create(write) => {
                let (value, graph) = with_storage(*write, storage, |write| {
                    let mut birth = BirthWrite::new(write);
                    let value = init(&mut birth)?;
                    birth.validate_result(&value)?;
                    Ok((value, birth.reference_graph()))
                })?;
                let mut operation = Operation::new(
                    4,
                    ResourceId::default(),
                    ResourceId::default(),
                    storage as u64,
                    H::SCHEMA,
                );
                operation.value = to_bytes(&value)?;
                operation.graph = graph;
                value.visit_references(&mut |id| {
                    operation.required.insert(id);
                });
                (value, operation)
            }
            ContextMode::Replay(saved, _) => {
                let operation = saved
                    .get(self.operations.len())
                    .ok_or(DECLARATIONS_CHANGED)?
                    .clone();
                if operation.kind != 4
                    || operation.source_schema != storage as u64
                    || operation.target_schema != H::SCHEMA
                {
                    return Err(DECLARATIONS_CHANGED);
                }
                (H::decode(&operation.value)?, operation)
            }
        };
        self.record(operation)?;
        Ok(value)
    }
    /// Declare a collection conversion using a statically compiled adapter.
    ///
    /// The Store owns alias reuse, placement, budgets, nested conversions and
    /// durable continuations. The adapter supplies only the collection's typed
    /// traversal and insertion operations. Collection crates normally expose a
    /// domain-named extension method that delegates here. Continuation frames use
    /// the cursor codec's compiled maximum; the complete frame must fit one Store
    /// allocation, which is checked during compilation.
    pub fn rebuild_collection<C: CollectionConversion>(
        &mut self,
        previous: C::Source,
        convert: impl Fn(&mut UpgradeContext<'_>, C::Old) -> Result<C::New> + 'static,
    ) -> Result<C::Target> {
        const {
            let _ = engine::Frame::size::<C::Cursor>();
            crate::codec::validate_codec::<C::Source>();
            crate::codec::validate_codec::<C::Target>();
            crate::codec::validate_codec::<C::Cursor>();
            crate::codec::validate_codec::<C::Old>();
            crate::codec::validate_codec::<C::New>();
            let _ = C::Source::CONTRACT;
            let _ = C::Target::CONTRACT;
            let _ = C::Cursor::CONTRACT;
            let _ = C::Old::CONTRACT;
            let _ = C::New::CONTRACT;
        }
        let result = self.rebuild_collection_inner::<C, _>(previous, convert);
        self.remember_failure(result)
    }
    fn rebuild_collection_inner<C, F>(
        &mut self,
        previous: C::Source,
        convert: F,
    ) -> Result<C::Target>
    where
        C: CollectionConversion,
        F: Fn(&mut UpgradeContext<'_>, C::Old) -> Result<C::New> + 'static,
    {
        let source = C::source_id(previous);
        if let Some(target) = self.reuse_alias(1, source, C::Source::SCHEMA, C::Target::SCHEMA)? {
            return Ok(C::target_from_id(target));
        }
        let operation = match &mut self.mode {
            ContextMode::Create(write) => {
                let storage = write.storage(source)?;
                let target = with_storage(*write, storage, |write| C::create(previous, write))?;
                let target = C::target_id(target);
                write.dispose_later(source)?;
                let mut operation =
                    Operation::new(1, source, target, C::Source::SCHEMA, C::Target::SCHEMA);
                operation.frame = Some(self.engine.new_frame::<C::Cursor>(*write)?);
                operation.required.insert(target);
                self.engine.set_alias(
                    *write,
                    source,
                    Alias {
                        kind: 1,
                        source_schema: C::Source::SCHEMA,
                        target_schema: C::Target::SCHEMA,
                        target,
                    },
                )?;
                operation
            }
            ContextMode::Replay(saved, _) => saved
                .get(self.operations.len())
                .ok_or(DECLARATIONS_CHANGED)?
                .clone(),
        };
        if operation.kind != 1
            || operation.source != source
            || operation.source_schema != C::Source::SCHEMA
            || operation.target_schema != C::Target::SCHEMA
        {
            return Err(DECLARATIONS_CHANGED);
        }
        let target = C::target_from_id(operation.target);
        let frame = operation
            .frame
            .ok_or(Error::Corrupt("upgrade collection continuation"))?;
        self.record(operation)?;
        self.tasks.push(Box::new(RebuildCollection::<C, F> {
            source: previous,
            target,
            convert,
            frame,
        }));
        Ok(target)
    }
    /// Convert a child module through its own memory version. Child constructors
    /// inherit its saved storage. Shared aliases reuse the first conversion;
    /// incompatible conversions of the same source identity are rejected.
    pub fn upgrade_module<S: MemoryContract, T: MemoryContract>(
        &mut self,
        previous: ModuleRef<S>,
        convert: impl FnOnce(&mut Self, &S) -> Result<T>,
    ) -> Result<ModuleRef<T>> {
        const {
            assert!(
                S::VERSION > 0 && T::VERSION > S::VERSION,
                "migration target version must advance"
            );
        }
        let result = self.upgrade_module_inner(previous, convert);
        self.remember_failure(result)
    }
    fn upgrade_module_inner<S: MemoryContract, T: MemoryContract>(
        &mut self,
        previous: ModuleRef<S>,
        convert: impl FnOnce(&mut Self, &S) -> Result<T>,
    ) -> Result<ModuleRef<T>> {
        let source = previous.resource();
        if let Some(target) =
            self.reuse_alias(3, source, ModuleRef::<S>::SCHEMA, ModuleRef::<T>::SCHEMA)?
        {
            return Ok(ModuleRef::from_resource(target));
        }
        let index = self.start_record(3, source, ModuleRef::<S>::SCHEMA, ModuleRef::<T>::SCHEMA)?;
        let old = previous.get(self.read())?;
        let placement = previous.storage(self.read())?;
        let outer = core::mem::replace(&mut self.storage, placement);
        let converted = convert(self, &old);
        self.storage = outer;
        let value = converted?;
        let mut references = BTreeSet::new();
        value.visit_references(&mut |id| {
            references.insert(id);
        });
        let target = match &mut self.mode {
            ContextMode::Create(write) => {
                let target = ModuleRef::new_in(*write, placement, |_| Ok(value))?;
                write.dispose_later(source)?;
                target
            }
            ContextMode::Replay(saved, read) => {
                let target = ModuleRef::<T>::from_resource(saved[index].target);
                if to_bytes(&target.get(*read)?)? != to_bytes(&value)? {
                    return Err(Error::InvalidInput("upgrade target module changed"));
                }
                target
            }
        };
        self.finish_record(index, target.resource(), references)?;
        Ok(target)
    }
    /// Convert an ordinary object while preserving alias identity and placement.
    /// The value converter has read-only source access and tracked constructors.
    pub fn convert_object<S: Codec, T: Codec>(
        &mut self,
        previous: Object<S>,
        convert: impl FnOnce(&mut Self, &S) -> Result<T>,
    ) -> Result<Object<T>> {
        let result = self.convert_object_inner(previous, convert);
        self.remember_failure(result)
    }
    fn convert_object_inner<S: Codec, T: Codec>(
        &mut self,
        previous: Object<S>,
        convert: impl FnOnce(&mut Self, &S) -> Result<T>,
    ) -> Result<Object<T>> {
        let source = previous.resource();
        if let Some(target) =
            self.reuse_alias(5, source, Object::<S>::SCHEMA, Object::<T>::SCHEMA)?
        {
            return Ok(Object::from_resource(target));
        }
        let index = self.start_record(5, source, Object::<S>::SCHEMA, Object::<T>::SCHEMA)?;
        let old = previous.get(self.read())?;
        let placement = self.read().storage(source)?;
        let outer = core::mem::replace(&mut self.storage, placement);
        let converted = convert(self, &old);
        self.storage = outer;
        let value = converted?;
        let mut references = BTreeSet::new();
        value.visit_references(&mut |id| {
            references.insert(id);
        });
        let target = match &mut self.mode {
            ContextMode::Create(write) => {
                let target = with_storage(*write, placement, |write| Object::new(write, value))?;
                write.dispose_later(source)?;
                target
            }
            ContextMode::Replay(saved, read) => {
                let target = Object::<T>::from_resource(saved[index].target);
                if to_bytes(&target.get(*read)?)? != to_bytes(&value)? {
                    return Err(Error::InvalidInput("upgrade target object changed"));
                }
                target
            }
        };
        self.finish_record(index, target.resource(), references)?;
        Ok(target)
    }
    fn reuse_alias(
        &mut self,
        kind: u64,
        source: ResourceId,
        source_schema: u64,
        target_schema: u64,
    ) -> Result<Option<ResourceId>> {
        let alias = match &self.mode {
            ContextMode::Create(write) => self.engine.alias(*write, source)?,
            ContextMode::Replay(saved, _) => {
                let op = saved
                    .get(self.operations.len())
                    .ok_or(DECLARATIONS_CHANGED)?;
                if op.kind == 6 {
                    Some(Alias {
                        kind: op.value.first().copied().unwrap_or(0) as u64,
                        source_schema: op.source_schema,
                        target_schema: op.target_schema,
                        target: op.target,
                    })
                } else {
                    None
                }
            }
        };
        let Some(alias) = alias else {
            return Ok(None);
        };
        if alias.kind != kind
            || alias.source_schema != source_schema
            || alias.target_schema != target_schema
        {
            return Err(Error::InvalidInput(
                "shared upgrade source has incompatible target",
            ));
        }
        let mut operation = Operation::new(6, source, alias.target, source_schema, target_schema);
        operation.value.push(kind as u8);
        operation.required.insert(alias.target);
        self.record(operation)?;
        Ok(Some(alias.target))
    }
    fn start_record(
        &mut self,
        kind: u64,
        source: ResourceId,
        source_schema: u64,
        target_schema: u64,
    ) -> Result<usize> {
        let index = self.operations.len();
        if let ContextMode::Replay(saved, _) = self.mode {
            let operation = saved.get(index).ok_or(DECLARATIONS_CHANGED)?;
            if operation.kind != kind
                || operation.source != source
                || operation.source_schema != source_schema
                || operation.target_schema != target_schema
            {
                return Err(DECLARATIONS_CHANGED);
            }
        }
        self.operations.push(Operation::new(
            kind,
            source,
            ResourceId::default(),
            source_schema,
            target_schema,
        ));
        Ok(index)
    }
    fn finish_record(
        &mut self,
        index: usize,
        target: ResourceId,
        references: BTreeSet<ResourceId>,
    ) -> Result<()> {
        let operation = &mut self.operations[index];
        operation.target = target;
        operation.graph.insert(target, references);
        operation.required.insert(target);
        match &mut self.mode {
            ContextMode::Create(write) => self.engine.set_alias(
                *write,
                operation.source,
                Alias {
                    kind: operation.kind,
                    source_schema: operation.source_schema,
                    target_schema: operation.target_schema,
                    target,
                },
            )?,
            ContextMode::Replay(saved, _) if saved.get(index) != Some(operation) => {
                return Err(DECLARATIONS_CHANGED);
            }
            _ => {}
        }
        Ok(())
    }
    /// Dispose an omitted subtree after activation, preserving descendants held
    /// by the target or another live alias. The obsolete actor root is disposed
    /// automatically; explicit discard is needed only for detached resources.
    pub fn discard(&mut self, resource: ResourceId) -> Result<()> {
        let result = self.discard_inner(resource);
        self.remember_failure(result)
    }
    fn discard_inner(&mut self, resource: ResourceId) -> Result<()> {
        if self.operations.iter().any(|op| op.source == resource) {
            return Err(Error::InvalidInput(
                "upgrade source declared more than once",
            ));
        }
        if let ContextMode::Create(write) = &mut self.mode {
            write.dispose_later(resource)?;
        }
        self.record(Operation::new(2, resource, ResourceId::default(), 0, 0))
    }
    fn remember_failure<T>(&mut self, result: Result<T>) -> Result<T> {
        if let Err(error) = &result {
            self.failure.get_or_insert_with(|| error.clone());
            if let ContextMode::Create(write) = &mut self.mode {
                write.abort(error.clone());
            }
        }
        result
    }
    fn record(&mut self, operation: Operation) -> Result<()> {
        if let ContextMode::Replay(saved, _) = self.mode
            && saved.get(self.operations.len()) != Some(&operation)
        {
            return Err(DECLARATIONS_CHANGED);
        }
        self.operations.push(operation);
        Ok(())
    }
    fn finish(self) -> Result<Declarations> {
        if let Some(error) = self.failure {
            return Err(error);
        }
        if let ContextMode::Replay(saved, _) = self.mode
            && saved.len() != self.operations.len()
        {
            return Err(DECLARATIONS_CHANGED);
        }
        Ok(Declarations {
            operations: self.operations,
            tasks: self.tasks,
        })
    }
}

struct Declarations {
    operations: Vec<Operation>,
    tasks: Vec<Box<dyn CollectionTask>>,
}
fn check_target(declarations: &Declarations, target: &impl Codec) -> Result<()> {
    let mut references = BTreeSet::new();
    target.visit_references(&mut |id| {
        references.insert(id);
    });
    let graph = declarations
        .operations
        .iter()
        .flat_map(|op| op.graph.iter())
        .collect::<BTreeMap<_, _>>();
    let mut pending = references.iter().copied().collect::<Vec<_>>();
    while let Some(id) = pending.pop() {
        if let Some(children) = graph.get(&id) {
            for child in *children {
                if references.insert(*child) {
                    pending.push(*child);
                }
            }
        }
    }
    for operation in &declarations.operations {
        if !operation.required.is_subset(&references) {
            return Err(Error::InvalidInput(
                "upgraded root omits a replacement resource",
            ));
        }
        if operation.source != ResourceId::default() && references.contains(&operation.source) {
            return Err(Error::InvalidInput(
                "upgraded root retains a discarded resource",
            ));
        }
    }
    Ok(())
}
struct Cursor {
    registry: ResourceId,
    task: usize,
}
impl Cursor {
    fn new(registry: ResourceId) -> Self {
        Self { registry, task: 0 }
    }
    fn encode(&self) -> Result<Vec<u8>> {
        let mut bytes = to_bytes(&self.registry)?;
        (self.task as u64).encode(&mut bytes)?;
        Ok(bytes)
    }
    fn decode(bytes: &[u8]) -> Result<Self> {
        if bytes.len() != 40 {
            return Err(Error::Corrupt("upgrade cursor length"));
        }
        Ok(Self {
            registry: ResourceId::decode(&bytes[..32])?,
            task: u64_at(bytes, 32) as usize,
        })
    }
}
