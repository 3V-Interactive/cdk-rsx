//! Copying backends keep initialized scratch without exposing its unused tail.
use cdk_rsx_store::storage::{read_block_with, read_entire_block_with};
use cdk_rsx_store::{
    BlockId, Error, HybridMemory, Memory, OwnerId, ResourceId, Result, Storage, Store, StoreRead,
    StoreWrite, VecMemory,
};
use std::cell::{Cell, RefCell};

#[derive(Debug, PartialEq, Eq)]
struct ReadCall {
    offset: u64,
    before: Vec<u8>,
}

#[derive(Default)]
struct Copying {
    memory: VecMemory,
    reads: RefCell<Vec<ReadCall>>,
    fail_next: Cell<bool>,
}

impl Copying {
    fn patterned() -> Self {
        Self {
            memory: VecMemory::from_bytes((0..128).collect()),
            ..Self::default()
        }
    }
}

// Deliberately inherit Memory::with_bytes: overriding it would miss the change.
impl Memory for Copying {
    fn len(&self) -> u64 {
        self.memory.len()
    }
    fn grow_to(&mut self, len: u64) -> Result<()> {
        self.memory.grow_to(len)
    }
    fn read(&self, offset: u64, out: &mut [u8]) -> Result<()> {
        self.reads.borrow_mut().push(ReadCall {
            offset,
            before: out.to_vec(),
        });
        if self.fail_next.replace(false) {
            let prefix = out.len().min(2);
            self.memory.read(offset, &mut out[..prefix])?;
            return Err(Error::Bounds);
        }
        self.memory.read(offset, out)
    }
    fn write(&mut self, offset: u64, bytes: &[u8]) -> Result<()> {
        self.memory.write(offset, bytes)
    }
}

#[test]
fn alternating_windows_keep_initialized_tail_and_expose_only_requested_bytes() -> Result<()> {
    let memory = Copying::patterned();
    let mut scratch = Vec::new();
    for (offset, len) in [(16, 24), (64, 3), (99, 0), (32, 24)] {
        memory.with_bytes(offset, len, &mut scratch, |bytes| {
            assert_eq!(
                bytes,
                &(offset as u8..offset as u8 + len as u8).collect::<Vec<_>>()
            );
            Ok(())
        })?;
        assert_eq!(scratch.len(), 24);
    }
    let reads = memory.reads.borrow();
    assert_eq!(
        reads
            .iter()
            .map(|r| (r.offset, r.before.len()))
            .collect::<Vec<_>>(),
        [(16, 24), (64, 3), (99, 0), (32, 24)]
    );
    assert_eq!(reads[0].before, vec![0; 24]);
    assert_eq!(reads[1].before, [16, 17, 18]);
    // A short read and an empty read did not shrink then zero the old tail.
    let mut expected = (16..40).collect::<Vec<u8>>();
    expected[..3].copy_from_slice(&[64, 65, 66]);
    assert_eq!(reads[3].before, expected);
    Ok(())
}

#[test]
fn partial_read_failure_skips_callback_and_retry_overwrites_the_whole_window() -> Result<()> {
    let memory = Copying::patterned();
    let mut scratch = vec![0xee; 24];
    let called = Cell::new(false);
    memory.fail_next.set(true);
    assert_eq!(
        memory.with_bytes(16, 8, &mut scratch, |_| {
            called.set(true);
            Ok(())
        }),
        Err(Error::Bounds)
    );
    assert!(!called.get());
    assert_eq!(&scratch[..4], &[16, 17, 0xee, 0xee]);
    assert_eq!(scratch.len(), 24);
    memory.with_bytes(48, 8, &mut scratch, |bytes| {
        assert_eq!(bytes, &[48, 49, 50, 51, 52, 53, 54, 55]);
        Ok(())
    })?;
    assert_eq!(
        memory.with_bytes(64, 2, &mut scratch, |_| {
            Err::<(), _>(Error::InvalidInput("decoder rejected"))
        }),
        Err(Error::InvalidInput("decoder rejected"))
    );
    memory.with_bytes(80, 8, &mut scratch, |bytes| {
        assert_eq!(bytes, &[80, 81, 82, 83, 84, 85, 86, 87]);
        Ok(())
    })?;
    assert_eq!(&scratch[8..], &[0xee; 16]);
    Ok(())
}

#[test]
fn direct_lending_and_hybrid_routing_do_not_depend_on_scratch_length() -> Result<()> {
    let retained = VecMemory::from_bytes(vec![0x11; 128]);
    let mut scratch = vec![0xee; 24];
    retained.with_bytes(3, 4, &mut scratch, |bytes| {
        assert_eq!(bytes, &[0x11; 4]);
        Ok(())
    })?;
    assert_eq!(scratch, [0xee; 24]);
    let memory = HybridMemory::new(retained, Copying::patterned());
    memory.with_bytes(Storage::Stable as u64 | 5, 8, &mut scratch, |bytes| {
        assert_eq!(bytes, &[5, 6, 7, 8, 9, 10, 11, 12]);
        Ok(())
    })?;
    let copied = scratch.clone();
    memory.with_bytes(12, 3, &mut scratch, |bytes| {
        assert_eq!(bytes, &[0x11; 3]);
        Ok(())
    })?;
    assert_eq!(scratch, copied);
    assert_eq!(memory.stable().reads.borrow().len(), 1);
    assert_eq!(memory.stable().reads.borrow()[0].offset, 5);
    assert_eq!(&scratch[8..], &[0xee; 16]);
    Ok(())
}

fn nested(
    read: &impl StoreRead,
    resource: ResourceId,
    outer: BlockId,
    inner: BlockId,
    expected: u8,
) -> Result<()> {
    read_block_with(read, resource, outer, 0, 8, |bytes| {
        assert_eq!(bytes, &[expected; 8]);
        read_entire_block_with(read, resource, inner, |other| {
            assert_eq!(other, &[0x69; 256]);
            Ok(())
        })?;
        assert_eq!(bytes, &[expected; 8], "nested scratch replaced outer view");
        Ok(())
    })?;
    for len in [80, 3, 0, 80] {
        read_block_with(read, resource, outer, 0, len, |bytes| {
            assert_eq!(bytes, vec![expected; len]);
            Ok(())
        })?;
    }
    Ok(())
}

#[test]
fn nested_read_and_write_windows_preserve_views_across_mutation_and_reopen() -> Result<()> {
    const OWNER: OwnerId = OwnerId(17_601);
    for storage in [Storage::Retained, Storage::Stable] {
        let mut store = Store::format(HybridMemory::new(VecMemory::new(), Copying::default()))?;
        let (resource, outer, inner) = store.write(OWNER, |write| {
            write.set_storage(storage)?;
            let resource = write.create(1, 1)?;
            Ok((
                resource,
                write.alloc_initialized(resource, 80, &[0x6f; 80])?,
                write.alloc_initialized(resource, 256, &[0x69; 256])?,
            ))
        })?;
        store.read(OWNER, |read| nested(read, resource, outer, inner, 0x6f))?;
        store.write(OWNER, |write| {
            nested(write, resource, outer, inner, 0x6f)?;
            write.write_block(resource, outer, 0, &[0x75; 80])?;
            nested(write, resource, outer, inner, 0x75)
        })?;
        let mut store = Store::open(store.into_memory())?;
        store.read(OWNER, |read| nested(read, resource, outer, inner, 0x75))?;
        store.write(OWNER, |write| nested(write, resource, outer, inner, 0x75))?;
    }
    Ok(())
}
