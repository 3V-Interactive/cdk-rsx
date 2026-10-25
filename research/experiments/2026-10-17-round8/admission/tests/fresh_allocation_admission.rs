//! Fresh allocation facts remain local to one Write and revoke on lifecycle changes.
mod support;

use cdk_rsx_store::storage::{AllocationRole, read_block_with};
use cdk_rsx_store::{
    BlockId, Error, HybridMemory, Memory, OwnerId, Result, Storage, Store, StoreRead, StoreWrite,
    VecMemory,
};
use std::{cell::RefCell, rc::Rc};

const OWNER: OwnerId = OwnerId(18_101);
type Events = Rc<RefCell<Vec<(u64, usize)>>>;

struct Observed {
    memory: VecMemory,
    storage: Storage,
    events: Events,
}
impl Memory for Observed {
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
type Image = HybridMemory<Observed, Observed>;

fn fixture() -> Result<(Store<Image>, Events)> {
    let events = Events::default();
    let memory = |storage| Observed {
        memory: VecMemory::new(),
        storage,
        events: events.clone(),
    };
    Ok((
        Store::format(HybridMemory::new(
            memory(Storage::Retained),
            memory(Storage::Stable),
        ))?,
        events,
    ))
}

#[test]
fn fresh_publication_reuses_admission_but_a_new_scope_admits_again() -> Result<()> {
    for storage in [Storage::Retained, Storage::Stable] {
        let (mut store, events) = fixture()?;
        let (resource, block) = store.write(OWNER, |write| {
            write.set_storage(storage)?;
            let resource = write.create(18_101, 1)?;
            let block = write.alloc_initialized(resource, 24, b"fresh")?;
            let mut meta = write.meta(resource)?;
            meta.root = Some(block);
            meta.len = 24;
            events.borrow_mut().clear();
            write.set_meta(resource, meta)?;
            assert!(
                events.borrow().is_empty(),
                "publication reread: {:?}",
                events.borrow()
            );
            let bytes = read_block_with(write, resource, block, 0, 24, |bytes| {
                assert_eq!(&bytes[..5], b"fresh");
                assert!(bytes[5..].iter().all(|byte| *byte == 0));
                // No cache borrow or scratch window may leak into this callback.
                read_block_with(write, resource, block, 0, 5, |inner| {
                    assert_eq!(inner, b"fresh");
                    Ok(bytes.to_vec())
                })
            })?;
            assert_eq!(bytes.len(), 24);
            assert_eq!(
                *events.borrow(),
                [
                    (block.payload_address()?, 24),
                    (block.payload_address()?, 5)
                ],
                "fresh reads should request only their payload windows"
            );
            events.borrow_mut().clear();
            write.write_block(resource, block, 0, b"new")?;
            assert!(
                events.borrow().is_empty(),
                "fresh write reread: {:?}",
                events.borrow()
            );
            Ok((resource, block))
        })?;
        let store = Store::open(store.into_memory())?;
        store.read(OWNER, |read| {
            read.meta(resource)?;
            events.borrow_mut().clear();
            assert_eq!(read.block_len(resource, block)?, 24);
            let reads = events.borrow().clone();
            assert!(
                reads
                    .iter()
                    .any(|(offset, len)| *offset == block.offset && *len >= 64)
            );
            let mut bytes = [0; 5];
            read.read_block(resource, block, 0, &mut bytes)?;
            assert_eq!(&bytes, b"newsh");
            Ok(())
        })?;
    }
    Ok(())
}

#[test]
fn fresh_authority_rejects_wrong_resource_bounds_free_reuse_and_retirement() -> Result<()> {
    for storage in [Storage::Retained, Storage::Stable] {
        let (mut store, _) = fixture()?;
        let (resource, replacement) = store.write(OWNER, |write| {
            write.set_storage(storage)?;
            let resource = write.create(18_101, 1)?;
            let other = write.create(18_101, 1)?;
            let old = write.alloc_initialized(resource, 24, &[0xa1; 24])?;
            assert_eq!(write.block_len(other, old), Err(Error::WrongOwner));
            assert_eq!(
                write.read_block(resource, old, 24, &mut [0; 1]),
                Err(Error::Bounds)
            );
            write.free(resource, old)?;
            assert_eq!(write.block_len(resource, old), Err(Error::StaleHandle));
            let replacement = write.alloc_initialized(resource, 24, b"replacement")?;
            assert_eq!(
                replacement.offset, old.offset,
                "fixture must reuse the freed extent"
            );
            assert_ne!(replacement.incarnation, old.incarnation);
            assert_eq!(write.block_len(resource, old), Err(Error::StaleHandle));
            assert_eq!(write.block_len(resource, replacement)?, 24);
            Ok((resource, replacement))
        })?;
        store.read(OwnerId(OWNER.0 + 1), |read| {
            assert_eq!(
                read.block_len(resource, replacement),
                Err(Error::WrongOwner)
            );
            Ok(())
        })?;
        store.write(OWNER, |write| {
            let fresh = write.alloc(resource, 24)?;
            write.retire(resource)?;
            assert_eq!(write.block_len(resource, fresh), Err(Error::Retired));
            assert_eq!(write.block_len(resource, replacement), Err(Error::Retired));
            Ok(())
        })?;
    }
    Ok(())
}

#[test]
fn fresh_working_set_can_exceed_cache_capacity_and_then_release_every_block() -> Result<()> {
    for storage in [Storage::Retained, Storage::Stable] {
        let (mut store, _) = fixture()?;
        store.write(OWNER, |write| {
            write.set_storage(storage)?;
            let resource = write.create(18_101, 1)?;
            let blocks: Vec<_> = (0..140u64)
                .map(|value| write.alloc_initialized(resource, 24, &value.to_le_bytes()))
                .collect::<Result<_>>()?;
            for (value, block) in blocks.iter().enumerate().rev() {
                let mut bytes = [0; 8];
                write.read_block(resource, *block, 0, &mut bytes)?;
                assert_eq!(u64::from_le_bytes(bytes), value as u64);
            }
            for block in blocks {
                write.free(resource, block)?;
                assert_eq!(write.block_len(resource, block), Err(Error::StaleHandle));
            }
            Ok(())
        })?;
    }
    Ok(())
}

#[test]
fn same_scope_group_promotion_revokes_fresh_payload_permission() -> Result<()> {
    for storage in [Storage::Retained, Storage::Stable] {
        let mut store = Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new()))?;
        let resource = store.write(OWNER, |write| {
            write.set_storage(storage)?;
            write.create(18_101, 1)
        })?;
        let original = store.stats()?;
        assert_eq!(
            support::write(&mut store, OWNER, |write| {
                let group = write.new_group(resource, AllocationRole::Index)?;
                let [offset, incarnation] = group.to_words();
                let control = BlockId {
                    offset,
                    incarnation,
                };
                let mut meta = write.meta(resource)?;
                meta.root = Some(control);
                write.set_meta(resource, meta)
            }),
            Err(Error::WrongKind)
        );
        assert_eq!(store.stats()?, original);
        store.write(OWNER, |write| {
            let block = write.alloc_initialized(resource, 8, b"retry")?;
            let mut meta = write.meta(resource)?;
            meta.root = Some(block);
            write.set_meta(resource, meta)
        })?;
    }
    Ok(())
}
