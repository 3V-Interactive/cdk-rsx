//! Shared access/publication guarantees independent of collection layout.
mod support;
use cdk_rsx_store::storage::{
    BlockWrite, read_block_with, read_bounded_block_with, read_entire_block_with,
    read_private_block_with,
};
use cdk_rsx_store::{
    Error, Memory, OwnerId, Result, Store, StoreId, StoreRead, StoreWrite, VecMemory,
};
use std::cell::Cell;
use std::rc::Rc;

const OWNER: OwnerId = OwnerId(991);

#[test]
fn batch_publication_is_one_revision_and_preserves_graph_and_allocation_links() -> Result<()> {
    let mut store = Store::format(VecMemory::new())?;
    let (resource, child, a, b) = store.write(OWNER, |write| {
        let resource = write.create(42, 9)?;
        let child = write.create(43, 8)?;
        let a = write.alloc(resource, 16)?;
        let b = write.alloc(resource, 16)?;
        write.retain(resource, child)?;
        let mut meta = write.meta(resource)?;
        meta.root = Some(a);
        meta.aux = [1, 2, 3, 4];
        write.set_meta(resource, meta)?;
        Ok((resource, child, a, b))
    })?;
    store.write(OWNER, |write| {
        let before = write.meta(resource)?;
        let mut next = before.clone();
        next.len = 7;
        write.write_blocks(
            resource,
            &[
                BlockWrite {
                    block: a,
                    offset: 2,
                    data: b"alpha",
                },
                BlockWrite {
                    block: b,
                    offset: 3,
                    data: b"beta",
                },
            ],
            Some(next),
        )?;
        let after = write.meta(resource)?;
        assert_eq!(after.revision, before.revision + 1);
        assert_eq!(after.root, before.root);
        assert_eq!(after.aux, before.aux);
        assert_eq!(after.len, 7);
        assert_eq!(write.inbound_refs(child)?, 1);
        let mut bytes = [0; 5];
        write.read_block(resource, a, 2, &mut bytes)?;
        assert_eq!(&bytes, b"alpha");
        write.release(resource, child)?;
        write.free(resource, b)?;
        write.free(resource, a)?;
        Ok(())
    })?;
    let store = Store::open(store.into_memory())?;
    assert_eq!(store.read(OWNER, |read| read.inbound_refs(child))?, 0);
    assert_eq!(store.read(OWNER, |read| read.meta(resource))?.root, None);
    Ok(())
}

#[test]
fn initialized_allocation_overwrites_reused_bytes_and_zeroes_only_its_tail() -> Result<()> {
    let mut store = Store::format(VecMemory::new())?;
    store.write(OWNER, |write| {
        let resource = write.create(1, 1)?;
        let previous = write.alloc_initialized(resource, 80, &[0xcc; 80])?;
        write.free(resource, previous)?;
        let current = write.alloc_initialized(resource, 80, b"prefix")?;
        assert_eq!(previous.offset, current.offset);
        assert_ne!(previous.incarnation, current.incarnation);
        let bytes = read_entire_block_with(write, resource, current, |bytes| Ok(bytes.to_vec()))?;
        assert_eq!(&bytes[..6], b"prefix");
        assert!(bytes[6..].iter().all(|byte| *byte == 0));
        Ok(())
    })
}

#[test]
fn later_invalid_batch_range_aborts_and_host_restores_all_bytes() -> Result<()> {
    let mut store = Store::format(VecMemory::new())?;
    let (resource, block) = store.write(OWNER, |write| {
        let resource = write.create(1, 1)?;
        let block = write.alloc_initialized(resource, 8, b"original")?;
        Ok((resource, block))
    })?;
    let original = store.read(OWNER, |read| read.meta(resource))?;
    assert_eq!(
        support::write(&mut store, OWNER, |write| write.write_blocks(
            resource,
            &[
                BlockWrite {
                    block,
                    offset: 0,
                    data: b"changed!"
                },
                BlockWrite {
                    block,
                    offset: 8,
                    data: b"invalid"
                },
            ],
            None
        )),
        Err(Error::Bounds)
    );
    store.read(OWNER, |read| {
        assert_eq!(read.meta(resource)?, original);
        assert_eq!(
            read_entire_block_with(read, resource, block, |bytes| Ok(bytes.to_vec()))?,
            b"original"
        );
        Ok(())
    })
}

struct CopyingMemory {
    inner: VecMemory,
    scratch_growths: Rc<Cell<usize>>,
}
impl Memory for CopyingMemory {
    fn fresh_store_id(&self) -> Result<StoreId> {
        self.inner.fresh_store_id()
    }
    fn expected_store_id(&self) -> Option<StoreId> {
        self.inner.expected_store_id()
    }
    fn len(&self) -> u64 {
        self.inner.len()
    }
    fn grow_to(&mut self, len: u64) -> Result<()> {
        self.inner.grow_to(len)
    }
    fn read(&self, offset: u64, out: &mut [u8]) -> Result<()> {
        self.inner.read(offset, out)
    }
    fn write(&mut self, offset: u64, bytes: &[u8]) -> Result<()> {
        self.inner.write(offset, bytes)
    }
    fn with_bytes<T>(
        &self,
        offset: u64,
        len: usize,
        scratch: &mut Vec<u8>,
        f: impl FnOnce(&[u8]) -> Result<T>,
    ) -> Result<T> {
        if scratch.capacity() < len {
            self.scratch_growths.set(self.scratch_growths.get() + 1);
        }
        scratch.resize(len, 0);
        self.inner.read(offset, scratch)?;
        f(scratch)
    }
}

#[test]
fn copying_backend_reuses_scratch_and_nested_callbacks_keep_owned_results() -> Result<()> {
    let growths = Rc::new(Cell::new(0));
    let mut store = Store::format(CopyingMemory {
        inner: VecMemory::new(),
        scratch_growths: growths.clone(),
    })?;
    let (resource, block) = store.write(OWNER, |write| {
        let resource = write.create(1, 1)?;
        let block = write.alloc_initialized(resource, 80, &[7; 80])?;
        Ok((resource, block))
    })?;
    store.read(OWNER, |read| {
        assert_eq!(
            read_bounded_block_with(read, resource, block, 1, 64, |_| Ok(())),
            Err(Error::Corrupt("block allocation length"))
        );
        assert_eq!(growths.get(), 0, "invalid layout must not grow scratch");
        for _ in 0..8 {
            assert_eq!(
                read_block_with(read, resource, block, 0, 8, |bytes| Ok(bytes.to_vec()))?,
                vec![7; 8]
            );
        }
        assert_eq!(growths.get(), 1);
        let nested = read_block_with(read, resource, block, 0, 8, |outer| {
            let inner = read_entire_block_with(read, resource, block, |bytes| Ok(bytes.to_vec()))?;
            assert_eq!(outer, &[7; 8]);
            Ok(inner)
        })?;
        assert_eq!(nested, vec![7; 80]);
        assert_eq!(growths.get(), 2);
        for _ in 0..8 {
            read_entire_block_with(read, resource, block, |bytes| {
                assert_eq!(bytes.len(), 80);
                Ok(())
            })?;
        }
        assert_eq!(growths.get(), 2);
        Ok(())
    })?;
    store.write(OWNER, |write| {
        let start = growths.get();
        for _ in 0..8 {
            read_entire_block_with(write, resource, block, |bytes| {
                assert_eq!(bytes[0], 7);
                Ok(())
            })?;
        }
        assert_eq!(growths.get(), start + 1);
        Ok(())
    })
}

fn private_decode_nested<M: Memory>(memory: M) -> Result<()> {
    let mut store = Store::format(memory)?;
    let (resource, block, slot) = store.write(OWNER, |write| {
        let resource = write.create(1, 1)?;
        let block = write.alloc_initialized(resource, 8, b"original")?;
        let slot = write.alloc_private(resource, 8, b"internal")?;
        Ok((resource, block, slot))
    })?;
    let address = block.payload_address()?;
    store.read(OWNER, |read| {
        read.meta(resource)?;
        // SAFETY: these live allocations belong to the admitted resource and
        // contain eight initialized bytes. This scope excludes mutation.
        unsafe {
            let bytes =
                read_private_block_with(read, resource, address, 0, 8, |outer| {
                    let inner = read_private_block_with(read, resource, slot, 0, 8, |bytes| {
                        Ok(bytes.to_vec())
                    })?;
                    assert_eq!(outer, b"original", "nested lend preserves outer bytes");
                    Ok(inner)
                })?;
            assert_eq!(bytes, b"internal");
            assert_eq!(
                read_private_block_with(read, resource, address, 0, 8, |_| {
                    Err::<(), _>(Error::InvalidInput("decoder rejected payload"))
                }),
                Err(Error::InvalidInput("decoder rejected payload"))
            );
            assert_eq!(
                read_private_block_with(read, resource, address, 0, 8, |bytes| Ok(bytes.to_vec()))?,
                b"original"
            );
        }
        Ok(())
    })?;
    store.write(OWNER, |write| {
        write.write_block(resource, block, 0, b"modified")?;
        // SAFETY: the preceding checked write admits this still-live allocation;
        // no mutation occurs during the lend and the initialized range is exact.
        let bytes = unsafe {
            read_private_block_with(write, resource, address, 0, 8, |bytes| Ok(bytes.to_vec()))?
        };
        assert_eq!(bytes, b"modified");
        Ok(())
    })
}

#[test]
fn private_decoding_preserves_nested_lends_on_direct_and_copying_backends() -> Result<()> {
    private_decode_nested(VecMemory::new())?;
    private_decode_nested(CopyingMemory {
        inner: VecMemory::new(),
        scratch_growths: Rc::new(Cell::new(0)),
    })
}

#[test]
fn allocation_link_publication_preserves_graph_and_every_metadata_field() -> Result<()> {
    let mut store = Store::format(VecMemory::new())?;
    let (resource, child, blocks, expected) = store.write(OWNER, |write| {
        let resource = write.create(42, 9)?;
        let child = write.create(43, 8)?;
        let first = write.alloc_initialized(resource, 8, b"original")?;
        let mut meta = write.meta(resource)?;
        meta.root = Some(first);
        meta.len = 17;
        meta.aux = [91, 92, 93, 94];
        write.set_meta(resource, meta)?;
        write.retain(resource, child)?;
        let before = write.meta(resource)?;
        let second = write.alloc_initialized(resource, 8, b"new data")?;
        let after = write.meta(resource)?;
        assert_eq!(after.revision, before.revision + 1);
        let mut expected = before;
        expected.revision = after.revision;
        assert_eq!(after, expected);
        assert_eq!(write.inbound_refs(child)?, 1);
        Ok((resource, child, [first, second], expected))
    })?;
    let mut store = Store::open(store.into_memory())?;
    store.write(OWNER, |write| {
        assert_eq!(write.meta(resource)?, expected);
        assert_eq!(write.inbound_refs(child)?, 1);
        for block in blocks {
            assert_eq!(write.block_len(resource, block)?, 8);
        }
        write.release(resource, child)?;
        write.retire(resource)?;
        while write.reclaim_step(1)? != 0 {}
        assert_eq!(write.inbound_refs(child)?, 0);
        assert!(write.meta(resource).is_err());
        Ok(())
    })
}

#[test]
fn typed_metadata_updates_preserve_unmodified_fields_and_ignore_supplied_revision() -> Result<()> {
    let mut store = Store::format(VecMemory::new())?;
    let (resource, expected) = store.write(OWNER, |write| {
        let resource = write.create(42, 9)?;
        let block = write.alloc_initialized(resource, 8, b"original")?;
        for change in 0..8 {
            let before = write.meta(resource)?;
            let mut next = before.clone();
            match change {
                0 => next.len = 17,
                1..=4 => next.aux[change - 1] = 100 + change as u64,
                5 => next.root = Some(block),
                6 => next.root = None,
                _ => {}
            }
            next.revision = u64::MAX;
            write.write_blocks(
                resource,
                &[BlockWrite {
                    block,
                    offset: 0,
                    data: b"changed!",
                }],
                Some(next.clone()),
            )?;
            next.revision = before.revision + 1;
            assert_eq!(write.meta(resource)?, next);
        }
        Ok((resource, write.meta(resource)?))
    })?;
    let store = Store::open(store.into_memory())?;
    assert_eq!(store.read(OWNER, |read| read.meta(resource))?, expected);
    Ok(())
}
