//! Admission authority must survive unrelated changes, never identity changes.
use cdk_rsx_store::storage::{BlockWrite, ObjectType};
use cdk_rsx_store::{
    BlockId, Error, HybridMemory, Memory, OwnerId, ResourceId, Result, Storage, Store, StoreRead,
    StoreWrite, VecMemory,
};

const OWNER: OwnerId = OwnerId(925);
const OBJECT: ObjectType = ObjectType {
    kind: 925,
    schema: 0x925,
    size: 8,
};
const TIERS: [Storage; 2] = [Storage::Retained, Storage::Stable];

/// Exercise the copying path even though the native stable backing is a Vec.
#[derive(Default)]
struct CopyMemory(VecMemory);
impl Memory for CopyMemory {
    fn len(&self) -> u64 {
        self.0.len()
    }
    fn grow_to(&mut self, len: u64) -> Result<()> {
        self.0.grow_to(len)
    }
    fn read(&self, offset: u64, out: &mut [u8]) -> Result<()> {
        self.0.read(offset, out)
    }
    fn write(&mut self, offset: u64, bytes: &[u8]) -> Result<()> {
        self.0.write(offset, bytes)
    }
}

type Backing = HybridMemory<VecMemory, CopyMemory>;

fn store() -> Result<Store<Backing>> {
    Store::format(HybridMemory::new(VecMemory::new(), CopyMemory::default()))
}

fn create(
    write: &mut impl StoreWrite,
    tier: Storage,
    layout: ObjectType,
    bytes: &[u8],
) -> Result<(ResourceId, Option<BlockId>)> {
    write.with_storage(tier, |write| {
        let id = write.create(layout.kind, layout.schema)?;
        let block = if bytes.is_empty() {
            None
        } else {
            Some(write.alloc_initialized(id, bytes.len() as u64, bytes)?)
        };
        let mut meta = write.meta(id)?;
        meta.root = block;
        meta.len = bytes.len() as u64;
        write.set_meta(id, meta)?;
        Ok((id, block))
    })
}

fn bytes(read: &impl StoreRead, id: ResourceId, layout: ObjectType) -> Result<Vec<u8>> {
    let mut value = Vec::new();
    read.with_object_bytes(id, layout, 0, layout.size, &mut |bytes| {
        value.extend_from_slice(bytes);
        Ok(())
    })?;
    Ok(value)
}

#[test]
fn root_relocation_updates_already_admitted_aliases() -> Result<()> {
    for tier in TIERS {
        let mut store = store()?;
        store.write(OWNER, |write| {
            let (id, previous) = create(write, tier, OBJECT, b"original")?;
            let alias = id;
            assert_eq!(bytes(write, alias, OBJECT)?, b"original");
            let replacement = write.alloc_initialized(id, 8, b"replaced")?;
            let mut meta = write.meta(id)?;
            meta.root = Some(replacement);
            write.set_meta(id, meta)?;
            assert_eq!(bytes(write, alias, OBJECT)?, b"replaced");
            write.free(id, previous.unwrap())?;
            assert_eq!(bytes(write, alias, OBJECT)?, b"replaced");
            Ok(())
        })?;
    }
    Ok(())
}

#[test]
fn root_removal_and_logical_size_changes_invalidate_admission() -> Result<()> {
    for tier in TIERS {
        let mut store = store()?;
        store.write(OWNER, |write| {
            let (id, block) = create(write, tier, OBJECT, b"original")?;
            assert_eq!(bytes(write, id, OBJECT)?, b"original");
            let mut meta = write.meta(id)?;
            meta.len = 7;
            write.set_meta(id, meta)?;
            assert_eq!(
                bytes(write, id, OBJECT),
                Err(Error::Corrupt("object layout size"))
            );
            let seven = ObjectType { size: 7, ..OBJECT };
            assert_eq!(bytes(write, id, seven)?, b"origina");
            let mut meta = write.meta(id)?;
            meta.len = 8;
            meta.root = None;
            write.set_meta(id, meta)?;
            assert_eq!(
                bytes(write, id, OBJECT),
                Err(Error::Corrupt("object root missing"))
            );
            let mut meta = write.meta(id)?;
            meta.len = 0;
            write.set_meta(id, meta)?;
            let empty = ObjectType { size: 0, ..OBJECT };
            assert!(bytes(write, id, empty)?.is_empty());
            write.free(id, block.unwrap())?;
            write.retire(id)?;
            assert_eq!(bytes(write, id, empty), Err(Error::Retired));
            Ok(())
        })?;
    }
    Ok(())
}

#[test]
fn freed_then_reused_root_cannot_revive_old_block_authority() -> Result<()> {
    for tier in TIERS {
        let mut store = store()?;
        store.write(OWNER, |write| {
            let (id, old) = create(write, tier, OBJECT, b"original")?;
            let old = old.unwrap();
            assert_eq!(bytes(write, id, OBJECT)?, b"original");
            write.free(id, old)?;
            assert_eq!(
                bytes(write, id, OBJECT),
                Err(Error::Corrupt("object root missing"))
            );
            let current = write.alloc_initialized(id, 8, b"new data")?;
            assert_eq!(old.offset, current.offset);
            assert_ne!(old.incarnation, current.incarnation);
            let mut stale = [0; 8];
            assert_eq!(
                write.read_block(id, old, 0, &mut stale),
                Err(Error::StaleHandle)
            );
            let mut meta = write.meta(id)?;
            meta.root = Some(current);
            write.set_meta(id, meta)?;
            assert_eq!(bytes(write, id, OBJECT)?, b"new data");
            assert_eq!(
                write.read_block(id, old, 0, &mut stale),
                Err(Error::StaleHandle)
            );
            Ok(())
        })?;
    }
    Ok(())
}

#[test]
fn retirement_and_descriptor_reuse_reject_previously_admitted_identity() -> Result<()> {
    for tier in TIERS {
        let mut store = store()?;
        store.write(OWNER, |write| {
            let (old, _) = create(write, tier, OBJECT, b"original")?;
            assert_eq!(bytes(write, old, OBJECT)?, b"original");
            write.retire(old)?;
            assert_eq!(bytes(write, old, OBJECT), Err(Error::Retired));
            assert_eq!(write.reclaim_step(16)?, 2);
            let (current, _) = create(write, tier, OBJECT, b"new data")?;
            assert_eq!(old.slot(), current.slot());
            assert_ne!(old.serial(), current.serial());
            assert_eq!(bytes(write, current, OBJECT)?, b"new data");
            assert_eq!(bytes(write, old, OBJECT), Err(Error::StaleHandle));
            Ok(())
        })?;
    }
    Ok(())
}

fn check_layout_mismatches(read: &impl StoreRead, id: ResourceId) -> Result<()> {
    assert_eq!(bytes(read, id, OBJECT)?, b"original");
    assert_eq!(
        bytes(
            read,
            id,
            ObjectType {
                kind: OBJECT.kind + 1,
                ..OBJECT
            }
        ),
        Err(Error::WrongKind)
    );
    assert_eq!(
        bytes(
            read,
            id,
            ObjectType {
                schema: OBJECT.schema + 1,
                ..OBJECT
            }
        ),
        Err(Error::SchemaMismatch)
    );
    assert_eq!(
        bytes(read, id, ObjectType { size: 7, ..OBJECT }),
        Err(Error::Corrupt("object layout size"))
    );
    assert_eq!(bytes(read, id, OBJECT)?, b"original");
    let mut called = false;
    for (offset, length) in [(8, 1), (usize::MAX, 2)] {
        assert_eq!(
            read.with_object_bytes(id, OBJECT, offset, length, &mut |_| {
                called = true;
                Ok(())
            }),
            Err(Error::Bounds)
        );
    }
    assert!(!called);
    Ok(())
}

#[test]
fn admission_never_blesses_another_layout_or_out_of_bounds_range() -> Result<()> {
    for tier in TIERS {
        let mut store = store()?;
        let id = store.write(OWNER, |write| {
            let (id, _) = create(write, tier, OBJECT, b"original")?;
            check_layout_mismatches(write, id)?;
            Ok(id)
        })?;
        store.read(OWNER, |read| check_layout_mismatches(read, id))?;
        assert_eq!(
            store.read(OwnerId(OWNER.0 + 1), |read| bytes(read, id, OBJECT)),
            Err(Error::WrongOwner)
        );
    }
    Ok(())
}

#[test]
fn typed_and_full_payload_writes_are_immediately_visible_through_aliases() -> Result<()> {
    for tier in TIERS {
        let mut store = store()?;
        let id = store.write(OWNER, |write| {
            let (id, block) = create(write, tier, OBJECT, b"original")?;
            let alias = id;
            assert_eq!(bytes(write, alias, OBJECT)?, b"original");
            let before = write.meta(id)?.revision;
            write.write_object_bytes(id, OBJECT, 0, b"NEW")?;
            assert_eq!(bytes(write, alias, OBJECT)?, b"NEWginal");
            assert_eq!(write.meta(id)?.revision, before + 1);
            write.write_blocks(
                id,
                &[BlockWrite {
                    block: block.unwrap(),
                    offset: 0,
                    data: b"complete",
                }],
                None,
            )?;
            assert_eq!(bytes(write, alias, OBJECT)?, b"complete");
            write.write_object_bytes(alias, OBJECT, 7, b"!")?;
            assert_eq!(bytes(write, id, OBJECT)?, b"complet!");
            Ok(id)
        })?;
        let store = Store::open(store.into_memory())?;
        assert_eq!(
            store.read(OWNER, |read| bytes(read, id, OBJECT))?,
            b"complet!"
        );
    }
    Ok(())
}

fn check_nested_reads(read: &impl StoreRead, a: ResourceId, b: ResourceId) -> Result<()> {
    read.with_object_bytes(a, OBJECT, 0, 8, &mut |outer| {
        assert_eq!(outer, b"original");
        read.with_object_bytes(b, OBJECT, 0, 8, &mut |inner| {
            assert_eq!(inner, b"neighbor");
            assert_eq!(bytes(read, a, OBJECT)?, b"original");
            Ok(())
        })?;
        assert_eq!(outer, b"original");
        Ok(())
    })
}

#[test]
fn nested_callbacks_keep_outer_bytes_valid_for_direct_and_copying_backends() -> Result<()> {
    for tier in TIERS {
        let mut store = store()?;
        let (a, b) = store.write(OWNER, |write| {
            let (a, _) = create(write, tier, OBJECT, b"original")?;
            let (b, _) = create(write, tier, OBJECT, b"neighbor")?;
            check_nested_reads(write, a, b)?;
            Ok((a, b))
        })?;
        store.read(OWNER, |read| check_nested_reads(read, a, b))?;
    }
    Ok(())
}

/// Keep the old Vec alive until its replacement exists, forcing its address to
/// change at every growth rather than relying on the system allocator to move it.
#[derive(Default)]
struct RelocatingMemory(VecMemory);
impl Memory for RelocatingMemory {
    fn len(&self) -> u64 {
        self.0.len()
    }
    fn grow_to(&mut self, len: u64) -> Result<()> {
        if len > self.len() {
            let mut next = VecMemory::from_bytes(self.0.as_bytes().to_vec());
            next.grow_to(len)?;
            if !self.0.is_empty() {
                assert_ne!(next.as_bytes().as_ptr(), self.0.as_bytes().as_ptr());
            }
            self.0 = next;
        }
        Ok(())
    }
    fn read(&self, offset: u64, out: &mut [u8]) -> Result<()> {
        self.0.read(offset, out)
    }
    fn write(&mut self, offset: u64, bytes: &[u8]) -> Result<()> {
        self.0.write(offset, bytes)
    }
    fn with_bytes<T>(
        &self,
        offset: u64,
        len: usize,
        scratch: &mut Vec<u8>,
        f: impl FnOnce(&[u8]) -> Result<T>,
    ) -> Result<T> {
        self.0.with_bytes(offset, len, scratch, f)
    }
}

#[test]
fn admitted_offsets_remain_valid_when_native_backing_moves() -> Result<()> {
    let mut store = Store::format(RelocatingMemory::default())?;
    let id = store.write(OWNER, |write| {
        let (id, _) = create(write, Storage::Retained, OBJECT, b"original")?;
        Ok(id)
    })?;
    let before = store.memory().len();
    store.write(OWNER, |write| {
        assert_eq!(bytes(write, id, OBJECT)?, b"original");
        let other = write.create(926, 1)?;
        for _ in 0..3 {
            write.alloc(other, 900_000)?;
        }
        assert_eq!(bytes(write, id, OBJECT)?, b"original");
        write.write_object_bytes(id, OBJECT, 0, b"replaced")?;
        assert_eq!(bytes(write, id, OBJECT)?, b"replaced");
        Ok(())
    })?;
    assert!(store.memory().len() > before);
    Ok(())
}
