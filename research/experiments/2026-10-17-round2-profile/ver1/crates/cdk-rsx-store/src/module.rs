//! Independently versioned owner roots and bounded, explicit conversion jobs.
//!
//! Bind a module once per host lifetime. `update` is the owning component's
//! trusted commit hook; applications should expose domain methods, not the raw
//! hook. It is not a substitute for Rechain dispatch or domain validation.
use crate::codec::MemoryContract;
use crate::memory::Memory;
use crate::object::Object;
use crate::storage::{Read, Write};
use crate::{Error, OwnerId, ResourceId, Result, Storage, Store, StoreId, StoreRead, StoreWrite};
use core::marker::PhantomData;

mod actor;
mod migration;
mod reference;
mod upgrade;
pub use actor::{ActorMemory, initialize_actor, open_actor, upgrade_actor};
pub use migration::{
    Migration, MigrationPhase, MigrationProgress, MigrationWrite, PlanId, Step, WorkBudget,
};
pub use reference::ModuleRef;
pub use upgrade::{CollectionConversion, Upgrade, UpgradeContext, UpgradePlan};

const CATALOG_KIND: u32 = 0x4d4f444c;
const CATALOG_SCHEMA: u64 = 0x434154414c4f4733;
const CATALOG_BYTES: usize = 104;
/// Optional root attachment labels are bounded UTF-8 strings. The empty label
/// is the single default root, independent of its Rust type or schema revision.
const MAX_NAME_BYTES: usize = 256;
const IDENTITY_COLLISION: Error = Error::InvalidInput("module identity hash collision");

fn module_owner(instance: &str) -> Result<OwnerId> {
    if instance.len() > MAX_NAME_BYTES {
        return Err(Error::InvalidInput(
            "module instance exceeds 256 UTF-8 bytes",
        ));
    }
    // The hash is only an index. Binding verifies the complete saved label.
    let mut hash = crate::codec::hash_schema_name("icrustmem.root.attachment.v1");
    for byte in (instance.len() as u64)
        .to_le_bytes()
        .iter()
        .chain(instance.as_bytes())
    {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x100000001b3);
    }
    Ok(OwnerId(hash))
}

/// The attached actor root, with an exact representation and memory revision.
/// `create` and `open` use one fixed attachment per store. Advanced hosts may
/// explicitly name other independent roots; nested modules are ordinary fields
/// and handles, not additional attachments. Bind once per host lifetime.
pub struct Module<R: MemoryContract> {
    owner: OwnerId,
    catalog: ResourceId,
    generation: u64,
    marker: PhantomData<fn() -> R>,
}
impl<R: MemoryContract> Clone for Module<R> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<R: MemoryContract> Copy for Module<R> {}
impl<R: MemoryContract> core::fmt::Debug for Module<R> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("Module")
            .field("owner", &self.owner)
            .field("generation", &self.generation)
            .finish()
    }
}

#[derive(Clone, Debug)]
struct Catalog {
    schema: u64,
    contract: crate::codec::ContractId,
    version: u32,
    generation: u64,
    active: ResourceId,
    job: Option<ResourceId>,
    frozen: bool,
    instance_name_len: usize,
}
fn u64_at(b: &[u8], at: usize) -> u64 {
    u64::from_le_bytes(b[at..at + 8].try_into().unwrap())
}
fn set64(b: &mut [u8], at: usize, v: u64) {
    b[at..at + 8].copy_from_slice(&v.to_le_bytes());
}
fn get_id(b: &[u8], at: usize, store: StoreId) -> ResourceId {
    let slot = u64_at(b, at);
    let serial = u64_at(b, at + 8);
    if slot == 0 && serial == 0 {
        ResourceId::default()
    } else {
        ResourceId::new(store, slot, serial)
    }
}
fn put_id(b: &mut [u8], at: usize, id: ResourceId) {
    set64(b, at, id.slot());
    set64(b, at + 8, id.serial());
}
impl Catalog {
    fn check<R: MemoryContract>(&self, generation: Option<u64>) -> Result<()> {
        if generation.is_some_and(|g| self.generation != g) {
            return Err(Error::StaleHandle);
        }
        if self.schema != R::SCHEMA
            || self.contract != R::OBJECT_CONTRACT
            || self.version != R::VERSION
        {
            return Err(Error::SchemaMismatch);
        }
        Ok(())
    }
    fn load(store: &(impl StoreRead + ?Sized), id: ResourceId) -> Result<Self> {
        let meta = store.meta(id)?;
        if meta.kind != CATALOG_KIND {
            return Err(Error::WrongKind);
        }
        if meta.schema != CATALOG_SCHEMA {
            return Err(Error::SchemaMismatch);
        }
        if !(CATALOG_BYTES as u64..=(CATALOG_BYTES + MAX_NAME_BYTES) as u64).contains(&meta.len) {
            return Err(Error::Corrupt("module catalog length"));
        }
        let mut bytes = [0; CATALOG_BYTES];
        store.read_block(
            id,
            meta.root.ok_or(Error::Corrupt("module catalog root"))?,
            0,
            &mut bytes,
        )?;
        let version =
            u32::try_from(u64_at(&bytes, 8)).map_err(|_| Error::Corrupt("module version"))?;
        let active = get_id(&bytes, 24, store.store_id());
        let job = get_id(&bytes, 40, store.store_id());
        let flags = u64_at(&bytes, 56);
        if flags > 1 || version == 0 || active.serial() == 0 || u64_at(&bytes, 16) == 0 {
            return Err(Error::Corrupt("module catalog fields"));
        }
        let instance_name_len = usize::try_from(u64_at(&bytes, 64))
            .map_err(|_| Error::Corrupt("module instance length"))?;
        if instance_name_len > MAX_NAME_BYTES
            || meta.len != (CATALOG_BYTES + instance_name_len) as u64
        {
            return Err(Error::Corrupt("module identity lengths"));
        }
        Ok(Self {
            schema: u64_at(&bytes, 0),
            contract: bytes[72..104].try_into().unwrap(),
            version,
            generation: u64_at(&bytes, 16),
            active,
            job: (job.serial() != 0).then_some(job),
            frozen: flags == 1,
            instance_name_len,
        })
    }
    fn check_identity(&self, store: &impl StoreRead, id: ResourceId, instance: &str) -> Result<()> {
        if self.instance_name_len != instance.len() {
            return Err(IDENTITY_COLLISION);
        }
        let meta = store.meta(id)?;
        let mut name = vec![0; self.instance_name_len];
        store.read_block(
            id,
            meta.root.ok_or(Error::Corrupt("module catalog root"))?,
            CATALOG_BYTES as u64,
            &mut name,
        )?;
        if name != instance.as_bytes() {
            return Err(IDENTITY_COLLISION);
        }
        Ok(())
    }
    fn save_identity(
        &self,
        store: &mut impl StoreWrite,
        id: ResourceId,
        instance: &str,
    ) -> Result<()> {
        self.save(store, id)?;
        let root = store
            .meta(id)?
            .root
            .ok_or(Error::Corrupt("module catalog root"))?;
        store.write_block(id, root, CATALOG_BYTES as u64, instance.as_bytes())
    }
    fn save(&self, store: &mut impl StoreWrite, id: ResourceId) -> Result<()> {
        let mut meta = store.meta(id)?;
        let root = match meta.root {
            Some(root) => root,
            None => store.alloc(id, (CATALOG_BYTES + self.instance_name_len) as u64)?,
        };
        let mut bytes = [0; CATALOG_BYTES];
        bytes[72..104].copy_from_slice(&self.contract);
        set64(&mut bytes, 0, self.schema);
        set64(&mut bytes, 8, u64::from(self.version));
        set64(&mut bytes, 16, self.generation);
        put_id(&mut bytes, 24, self.active);
        put_id(&mut bytes, 40, self.job.unwrap_or_default());
        set64(&mut bytes, 56, u64::from(self.frozen));
        set64(&mut bytes, 64, self.instance_name_len as u64);
        store.write_block(id, root, 0, &bytes)?;
        meta.root = Some(root);
        meta.len = (CATALOG_BYTES + self.instance_name_len) as u64;
        store.set_meta(id, meta)
    }
}

impl<R: MemoryContract> Module<R> {
    /// Initialize the store's default actor root exactly once.
    /// The initializer and catalog publication share one rollback boundary.
    pub fn create<M: Memory>(
        store: &mut Store<M>,
        init: impl FnOnce(&mut Write<'_, M>) -> Result<R>,
    ) -> Result<Self> {
        Self::create_named(store, "", init)
    }
    /// Initialize the default root and its constructor's resources in selected
    /// storage. Nested `ModuleRef` constructors may choose a different storage.
    pub fn create_in<M: Memory>(
        store: &mut Store<M>,
        storage: Storage,
        init: impl FnOnce(&mut Write<'_, M>) -> Result<R>,
    ) -> Result<Self> {
        Self::create_at(store, module_owner("")?, "", Some(storage), init)
    }
    /// Explicitly initialize an additional root. Labels are global within this
    /// store; an empty label selects the default actor root. A label remains
    /// unchanged across upgrades while representations and revisions may change.
    pub fn create_named<M: Memory>(
        store: &mut Store<M>,
        instance: &str,
        init: impl FnOnce(&mut Write<'_, M>) -> Result<R>,
    ) -> Result<Self> {
        let owner = module_owner(instance)?;
        Self::create_at(store, owner, instance, None, init)
    }
    fn create_at<M: Memory>(
        store: &mut Store<M>,
        owner: OwnerId,
        instance: &str,
        storage: Option<Storage>,
        init: impl FnOnce(&mut Write<'_, M>) -> Result<R>,
    ) -> Result<Self> {
        const {
            assert!(R::VERSION > 0, "memory version must be positive");
        }
        let () = R::VALIDATE;
        if let Some(catalog) = store.find_resource(owner, CATALOG_KIND, CATALOG_SCHEMA)? {
            store.read(owner, |read| {
                Catalog::load(read, catalog)?.check_identity(read, catalog, instance)
            })?;
            return Err(Error::AlreadyExists);
        }
        let catalog = store.write(owner, |write| {
            write.with_storage(storage.unwrap_or(write.current_storage()), |write| {
                let catalog = write.create_owner_root(CATALOG_KIND, CATALOG_SCHEMA)?;
                let root = init(write)?;
                let object = Object::new(write, root)?;
                write.retain(catalog, object.resource())?;
                Catalog {
                    schema: R::SCHEMA,
                    contract: R::OBJECT_CONTRACT,
                    version: R::VERSION,
                    generation: 1,
                    active: object.resource(),
                    job: None,
                    frozen: false,
                    instance_name_len: instance.len(),
                }
                .save_identity(write, catalog, instance)?;
                Ok(catalog)
            })
        })?;
        Ok(Self {
            owner,
            catalog,
            generation: 1,
            marker: PhantomData,
        })
    }
    /// Open the store's default actor root at its exact schema and revision.
    /// Absence never requests an empty replacement root.
    pub fn open<M: Memory>(store: &Store<M>) -> Result<Self> {
        Self::open_named(store, "")
    }
    /// Rebind a named instance after reopening the backing or upgrading code.
    pub fn open_named<M: Memory>(store: &Store<M>, instance: &str) -> Result<Self> {
        const {
            assert!(R::VERSION > 0, "memory version must be positive");
        }
        let () = R::VALIDATE;
        let owner = module_owner(instance)?;
        let catalog = store
            .find_resource(owner, CATALOG_KIND, CATALOG_SCHEMA)?
            .ok_or(Error::NotFound)?;
        if store.owner_root(owner)? != Some(catalog) {
            return Err(Error::Corrupt("module root anchor"));
        }
        let generation = store.read(owner, |read| {
            let saved = Catalog::load(read, catalog)?;
            saved.check_identity(read, catalog, instance)?;
            saved.check::<R>(None)?;
            let _ = Object::<R>::from_resource(saved.active).get(read)?;
            Ok(saved.generation)
        })?;
        Ok(Self {
            owner,
            catalog,
            generation,
            marker: PhantomData,
        })
    }
    /// Low-level maintenance capability for this module's allocation owner.
    pub fn owner(&self) -> OwnerId {
        self.owner
    }
    pub fn generation(&self) -> u64 {
        self.generation
    }
    pub(crate) fn check_access(
        &self,
        read: &(impl StoreRead + ?Sized),
        admitted_revision: Option<u64>,
    ) -> Result<u64> {
        let _profile_span = crate::profile::Span::enter(crate::profile::Phase::ActorAdmission);
        if read.store_id() != self.catalog.store_id() {
            return Err(Error::WrongStore);
        }
        if read.owner() != self.owner {
            return Err(Error::WrongOwner);
        }
        // Safe Store mutations advance this revision before a changed catalog
        // can be observed. Reuse the lifecycle proof only after re-admitting its
        // exact public identity, owner and liveness through the descriptor.
        let revision = read.meta(self.catalog)?.revision;
        if admitted_revision == Some(revision) {
            return Ok(revision);
        }
        let saved = Catalog::load(read, self.catalog)?;
        saved.check::<R>(Some(self.generation))?;
        if saved.frozen || saved.job.is_some() {
            return Err(Error::Busy);
        }
        Ok(revision)
    }
    pub(crate) fn read_record(&self, read: &(impl StoreRead + ?Sized)) -> Result<R> {
        let saved = Catalog::load(read, self.catalog)?;
        saved.check::<R>(Some(self.generation))?;
        Object::<R>::from_resource(saved.active).get(read)
    }
    pub(crate) fn read_projected<T>(
        &self,
        read: &(impl StoreRead + ?Sized),
        decode: impl FnOnce(&[u8]) -> Result<T>,
    ) -> Result<T> {
        let saved = Catalog::load(read, self.catalog)?;
        saved.check::<R>(Some(self.generation))?;
        Object::<R>::from_resource(saved.active).read_with(read, decode)
    }
    pub(crate) fn read_object_field<T: crate::Codec>(
        &self,
        read: &(impl StoreRead + ?Sized),
        offset: usize,
    ) -> Result<T> {
        let saved = Catalog::load(read, self.catalog)?;
        saved.check::<R>(Some(self.generation))?;
        Object::<R>::from_resource(saved.active).read_object_field(read, offset)
    }
    pub(crate) fn write_object_field<T: crate::Codec>(
        &self,
        write: &mut (impl StoreWrite + ?Sized),
        offset: usize,
        value: &T,
    ) -> Result<()> {
        let saved = Catalog::load(write, self.catalog)?;
        saved.check::<R>(Some(self.generation))?;
        Object::<R>::from_resource(saved.active).write_object_field(write, offset, value)
    }
    pub(crate) fn record_storage(&self, read: &(impl StoreRead + ?Sized)) -> Result<Storage> {
        let saved = Catalog::load(read, self.catalog)?;
        saved.check::<R>(Some(self.generation))?;
        read.storage(saved.active)
    }
    pub(crate) fn edit_record<T>(
        &self,
        write: &mut (impl StoreWrite + ?Sized),
        edit: impl FnOnce(&mut R) -> Result<T>,
    ) -> Result<T> {
        let saved = Catalog::load(write, self.catalog)?;
        saved.check::<R>(Some(self.generation))?;
        Object::<R>::from_resource(saved.active).edit(write, edit)
    }
    fn check_store<M: Memory>(&self, store: &Store<M>) -> Result<()> {
        if self.catalog.store_id() != store.store_id() {
            Err(Error::WrongStore)
        } else {
            Ok(())
        }
    }
    /// Persistent roots are decoded owned snapshots scoped to this callback.
    /// A borrowed view cannot escape; a copied durable handle can.
    ///
    /// ```compile_fail
    /// use cdk_rsx_store::{Store, Persistent, VecMemory};
    /// use cdk_rsx_store::module::Module;
    /// #[derive(Persistent)]
    /// struct Root { count: u64 }
    /// impl cdk_rsx_store::MemoryContract for Root { const VERSION: u32 = 1; }
    /// let mut store = Store::format(VecMemory::new()).unwrap();
    /// let module = Module::create(&mut store, |_| Ok(Root { count: 0 })).unwrap();
    /// let escaped = module.read(&store, |_, root| Ok(&root.count)).unwrap();
    /// println!("{escaped}");
    /// ```
    pub fn read<M: Memory, T>(
        &self,
        store: &Store<M>,
        f: impl FnOnce(&Read<'_, M>, &R) -> Result<T>,
    ) -> Result<T> {
        self.check_store(store)?;
        store.read(self.owner, |read| {
            let saved = Catalog::load(read, self.catalog)?;
            saved.check::<R>(Some(self.generation))?;
            let root = Object::<R>::from_resource(saved.active).get(read)?;
            f(read, &root)
        })
    }
    /// Trusted owning-component commit hook. Child writes, root replacement,
    /// are scoped together. A returned `Err` aborts the host execution.
    pub fn update<M: Memory, T>(
        &self,
        store: &mut Store<M>,
        f: impl FnOnce(&mut Write<'_, M>, &mut R) -> Result<T>,
    ) -> Result<T> {
        self.check_store(store)?;
        store.write(self.owner, |write| {
            let saved = Catalog::load(write, self.catalog)?;
            saved.check::<R>(Some(self.generation))?;
            if saved.frozen {
                return Err(Error::Busy);
            }
            // Amortized collection of already-detached graphs; fixed work, no
            // resource scan and no dependency on a host timer or executor.
            write.reclaim_step(8)?;
            let object = Object::<R>::from_resource(saved.active);
            write.with_storage(write.storage(saved.active)?, |write| {
                let mut root = object.get(write)?;
                let original = crate::codec::to_bytes(&root)?;
                let result = f(write, &mut root)?;
                // Child-only updates do not dirty the module root. Exact bounded
                // encodings are authoritative; runtime Rust layout is irrelevant.
                if crate::codec::to_bytes(&root)? != original {
                    object.set(write, root)?;
                }
                Ok(result)
            })
        })
    }
    pub fn migration_pending<M: Memory>(&self, store: &Store<M>) -> Result<bool> {
        self.check_store(store)?;
        store.read(self.owner, |read| {
            let saved = Catalog::load(read, self.catalog)?;
            saved.check::<R>(Some(self.generation))?;
            Ok(saved.job.is_some())
        })
    }
}

#[cfg(all(test, feature = "derive"))]
mod tests {
    use super::*;
    use crate::{Persistent, VecMemory};

    #[derive(Persistent)]
    struct Root {
        value: u64,
    }
    impl cdk_rsx_store::MemoryContract for Root {
        const VERSION: u32 = 1;
    }

    #[derive(Persistent)]
    struct OtherRoot {
        flag: bool,
    }
    impl cdk_rsx_store::MemoryContract for OtherRoot {
        const VERSION: u32 = 1;
    }

    #[derive(Persistent)]
    struct RenamedRoot {
        value: u64,
    }
    impl cdk_rsx_store::MemoryContract for RenamedRoot {
        const VERSION: u32 = 1;
    }

    #[test]
    fn forced_name_hash_collision_never_binds_or_overwrites_another_instance() {
        let mut store = Store::format(VecMemory::new()).unwrap();
        let index = module_owner("alpha").unwrap();
        // Force the otherwise impractical hash collision through the private
        // constructor, then use only the normal public binding entry points.
        let beta =
            Module::<Root>::create_at(&mut store, index, "beta", None, |_| Ok(Root { value: 73 }))
                .unwrap();
        let before = store.memory().as_bytes().to_vec();
        assert_eq!(
            Module::<Root>::open_named(&store, "alpha").unwrap_err(),
            IDENTITY_COLLISION
        );
        assert_eq!(
            Module::<Root>::create_named(&mut store, "alpha", |_| panic!("must not initialize"))
                .unwrap_err(),
            IDENTITY_COLLISION
        );
        assert_eq!(store.memory().as_bytes(), before);
        assert_eq!(beta.read(&store, |_, root| Ok(root.value)), Ok(73));
    }

    #[test]
    fn default_root_attachment_is_independent_of_representation_and_type_name() {
        let mut store = Store::format(VecMemory::new()).unwrap();
        let root = Module::<Root>::create(&mut store, |_| Ok(Root { value: 91 })).unwrap();
        assert_eq!(
            Module::<OtherRoot>::open(&store).unwrap_err(),
            Error::SchemaMismatch
        );
        assert_eq!(
            Module::<OtherRoot>::create(&mut store, |_| panic!("must not initialize")).unwrap_err(),
            Error::AlreadyExists
        );
        let renamed = Module::<RenamedRoot>::open(&store).unwrap();
        assert_eq!(renamed.owner(), root.owner());
        assert_eq!(renamed.read(&store, |_, root| Ok(root.value)), Ok(91));
    }
}
