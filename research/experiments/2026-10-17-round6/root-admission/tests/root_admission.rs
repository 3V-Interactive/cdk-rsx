//! Current-root admission never grants authority to a former root or another owner.
use cdk_rsx_store::storage::{ObjectType, read_block_with, read_bounded_block_with};
use cdk_rsx_store::{
    BlockId, Error, HybridMemory, Memory, OwnerId, ResourceId, Result, Storage, Store, StoreRead,
    StoreWrite, VecMemory,
};
use std::{cell::RefCell, rc::Rc};

const OWNER: OwnerId = OwnerId(17_602);
const OBJECT: ObjectType = ObjectType {
    kind: 17_602,
    schema: 17_602,
    size: 24,
};
type Events = Rc<RefCell<Vec<(u64, usize)>>>;

struct Copying {
    memory: VecMemory,
    storage: Storage,
    events: Events,
}
// Inherit the production default copying window implementation.
impl Memory for Copying {
    fn len(&self) -> u64 {
        self.memory.len()
    }
    fn grow_to(&mut self, len: u64) -> Result<()> {
        self.memory.grow_to(len)
    }
    fn read(&self, offset: u64, out: &mut [u8]) -> Result<()> {
        self.events
            .borrow_mut()
            .push((self.storage as u64 | offset, out.len()));
        self.memory.read(offset, out)
    }
    fn write(&mut self, offset: u64, bytes: &[u8]) -> Result<()> {
        self.memory.write(offset, bytes)
    }
}
type Image = HybridMemory<Copying, Copying>;

fn fresh() -> Result<(Store<Image>, Events)> {
    let events = Events::default();
    let backing = |storage| Copying {
        memory: VecMemory::new(),
        storage,
        events: events.clone(),
    };
    Ok((
        Store::format(HybridMemory::new(
            backing(Storage::Retained),
            backing(Storage::Stable),
        ))?,
        events,
    ))
}

fn create(write: &mut impl StoreWrite, storage: Storage) -> Result<(ResourceId, [BlockId; 2])> {
    write.set_storage(storage)?;
    let resource = write.create(OBJECT.kind, OBJECT.schema)?;
    let a = write.alloc_initialized(resource, 24, &[0xa1; 24])?;
    let b = write.alloc_initialized(resource, 24, &[0xb2; 24])?;
    let mut meta = write.meta(resource)?;
    meta.root = Some(a);
    meta.len = 24;
    write.set_meta(resource, meta)?;
    Ok((resource, [a, b]))
}

fn bytes(read: &impl StoreRead, resource: ResourceId, block: BlockId, path: u8) -> Result<Vec<u8>> {
    match path {
        0 => read_block_with(read, resource, block, 0, 24, |bytes| Ok(bytes.to_vec())),
        1 => read_bounded_block_with(read, resource, block, 24, 24, |bytes| Ok(bytes.to_vec())),
        _ => {
            let mut value = Vec::new();
            read.with_object_bytes(resource, OBJECT, 0, 24, &mut |bytes| {
                value.extend_from_slice(bytes);
                Ok(())
            })?;
            Ok(value)
        }
    }
}

fn trace(
    read: &impl StoreRead,
    resource: ResourceId,
    root: BlockId,
    sibling: BlockId,
    expected: [u8; 2],
    path: u8,
    events: &Events,
) -> Result<()> {
    assert_eq!(read.meta(resource)?.root, Some(root));
    events.borrow_mut().clear();
    assert_eq!(bytes(read, resource, root, path)?, [expected[0]; 24]);
    let current = events.borrow().clone();
    assert!(
        !current.iter().any(|(_, len)| *len == 1),
        "current root still read liveness bitmap: {current:?}"
    );
    assert!(
        current
            .iter()
            .any(|(offset, len)| *offset == root.offset && *len >= 64),
        "root header admission was omitted: {current:?}"
    );
    events.borrow_mut().clear();
    assert_eq!(
        bytes(read, resource, sibling, path.min(1))?,
        [expected[1]; 24]
    );
    let ordinary = events.borrow();
    assert!(
        ordinary.iter().any(|(_, len)| *len == 1),
        "nonroot skipped bitmap admission: {ordinary:?}"
    );
    assert!(
        ordinary
            .iter()
            .any(|(offset, len)| *offset == sibling.offset && *len >= 64)
    );
    Ok(())
}

#[test]
fn only_the_current_root_skips_bitmap_admission_in_cold_read_and_write_paths() -> Result<()> {
    for storage in [Storage::Retained, Storage::Stable] {
        let (mut store, events) = fresh()?;
        let (resource, [a, b]) = store.write(OWNER, |write| create(write, storage))?;
        for (root, sibling, expected) in [(a, b, [0xa1, 0xb2]), (b, a, [0xb2, 0xa1])] {
            store.write(OWNER, |write| {
                let mut meta = write.meta(resource)?;
                meta.root = Some(root);
                write.set_meta(resource, meta)
            })?;
            store = Store::open(store.into_memory())?;
            for path in 0..3 {
                store.read(OWNER, |read| {
                    trace(read, resource, root, sibling, expected, path, &events)
                })?;
                store.write(OWNER, |write| {
                    trace(write, resource, root, sibling, expected, path, &events)
                })?;
            }
        }
    }
    Ok(())
}

fn rejected(read: &impl StoreRead, resource: ResourceId, block: BlockId, error: Error) {
    assert_eq!(
        read_bounded_block_with(read, resource, block, 24, 24, |_| {
            panic!("rejected root reached its decoder")
        }),
        Err::<(), _>(error)
    );
}

#[test]
fn freeing_current_root_revokes_saved_block_identity_before_same_scope_reuse() -> Result<()> {
    for storage in [Storage::Retained, Storage::Stable] {
        let (mut store, _) = fresh()?;
        let (resource, [old, sibling]) = store.write(OWNER, |write| create(write, storage))?;
        let replacement = store.write(OWNER, |write| {
            let alias = resource;
            assert_eq!(bytes(write, alias, old, 2)?, [0xa1; 24]);
            write.free(resource, old)?;
            assert_eq!(write.meta(alias)?.root, None);
            rejected(write, alias, old, Error::StaleHandle);
            assert_eq!(
                bytes(write, alias, old, 2),
                Err(Error::Corrupt("object root missing"))
            );
            let replacement = write.alloc_initialized(resource, 24, &[0xc3; 24])?;
            assert_eq!(
                replacement.offset, old.offset,
                "fixture must exercise reuse"
            );
            assert_ne!(replacement.incarnation, old.incarnation);
            let mut meta = write.meta(resource)?;
            meta.root = Some(replacement);
            write.set_meta(resource, meta)?;
            rejected(write, alias, old, Error::StaleHandle);
            assert_eq!(bytes(write, alias, replacement, 2)?, [0xc3; 24]);
            assert_eq!(bytes(write, alias, sibling, 0)?, [0xb2; 24]);
            Ok(replacement)
        })?;
        let store = Store::open(store.into_memory())?;
        store.read(OWNER, |read| {
            rejected(read, resource, old, Error::StaleHandle);
            assert_eq!(bytes(read, resource, replacement, 2)?, [0xc3; 24]);
            Ok(())
        })?;
    }
    Ok(())
}

#[test]
fn root_authority_still_requires_current_owner_and_live_resource_incarnation() -> Result<()> {
    for storage in [Storage::Retained, Storage::Stable] {
        let (mut store, _) = fresh()?;
        let (resource, [root, _]) = store.write(OWNER, |write| create(write, storage))?;
        let (other, _) = store.write(OWNER, |write| create(write, storage))?;
        store.read(OwnerId(OWNER.0 + 1), |read| {
            rejected(read, resource, root, Error::WrongOwner);
            Ok(())
        })?;
        store.read(OWNER, |read| {
            rejected(read, other, root, Error::WrongOwner);
            Ok(())
        })?;
        store.write(OWNER, |write| {
            assert_eq!(bytes(write, resource, root, 2)?, [0xa1; 24]);
            write.retire(resource)?;
            rejected(write, resource, root, Error::Retired);
            Ok(())
        })?;
        store.read(OWNER, |read| {
            rejected(read, resource, root, Error::Retired);
            Ok(())
        })?;
        store.write(OWNER, |write| {
            while write.reclaim_step(16)? != 0 {}
            Ok(())
        })?;
        let (new, [new_root, _]) = store.write(OWNER, |write| create(write, storage))?;
        assert_eq!(
            new.slot(),
            resource.slot(),
            "fixture must reuse descriptor slot"
        );
        assert_ne!(new.serial(), resource.serial());
        let store = Store::open(store.into_memory())?;
        store.read(OWNER, |read| {
            rejected(read, resource, root, Error::StaleHandle);
            assert_eq!(bytes(read, new, new_root, 2)?, [0xa1; 24]);
            Ok(())
        })?;
    }
    Ok(())
}
