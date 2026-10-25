//! Group allocator regression/diagnostics. Copy into cdk-rsx-store/tests/.
//! Native byte-access counts are not IC instruction or page-fault measurements.
mod support;

use cdk_rsx_store::storage::{AllocationGroup, AllocationRole};
use cdk_rsx_store::{
    Error, HybridMemory, Memory, OwnerId, Result, Storage, Store, StoreId, StoreRead, StoreWrite,
    VecMemory,
};
use std::cell::Cell;
use std::rc::Rc;

const OWNER: OwnerId = OwnerId(917);

#[test]
fn grouped_reuse_zeroes_coalesced_payload_in_both_tiers() -> Result<()> {
    for placement in [Storage::Retained, Storage::Stable] {
        let mut store = Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new()))?;
        let (resource, other, group, adjacent, sentinel) = store.write(OWNER, |write| {
            let resource = write.with_storage(placement, |write| write.create(917, 1))?;
            let other = write.with_storage(placement, |write| write.create(917, 1))?;
            let group = write.new_group(resource, AllocationRole::Index)?;
            let separate = write.new_group(resource, AllocationRole::Payload)?;
            let mut adjacent = Vec::new();
            // Fill the group's first 1 KiB extent with four minimum allocations.
            for byte in 1..=4 {
                let block = write.alloc_in(resource, group, 64)?;
                write.write_block(resource, block, 0, &[byte; 64])?;
                adjacent.push(block);
            }
            let sentinel = write.alloc_in(resource, separate, 64)?;
            write.write_block(resource, sentinel, 0, &[0xee; 64])?;
            Ok((resource, other, group, adjacent, sentinel))
        })?;
        let reserved = store.stats()?.group_reserved_bytes;
        let combined = store.write(OWNER, |write| {
            write.free(resource, adjacent[0])?;
            write.free(resource, adjacent[1])?;
            // Requires coalescing those two 256-byte buddies. The other two
            // allocations and the separate group's sentinel must remain live.
            write.alloc_in(resource, group, 300)
        })?;
        assert_eq!(combined.offset, adjacent[0].offset.min(adjacent[1].offset));
        assert_ne!(combined.incarnation, adjacent[0].incarnation);
        assert_eq!(store.stats()?.group_reserved_bytes, reserved);

        store = Store::open(store.into_memory())?;
        assert_eq!(
            AllocationGroup::from_words(resource, group.to_words())?,
            group
        );
        store.read(OWNER, |read| {
            assert_eq!(read.storage(resource)?, placement);
            let mut recycled = [0xff; 300];
            read.read_block(resource, combined, 0, &mut recycled)?;
            assert_eq!(recycled, [0; 300]);
            for (block, byte) in [(adjacent[2], 3), (adjacent[3], 4), (sentinel, 0xee)] {
                let mut actual = [0; 64];
                read.read_block(resource, block, 0, &mut actual)?;
                assert_eq!(actual, [byte; 64]);
            }
            assert!(read.block_len(resource, adjacent[0]).is_err());
            assert!(read.block_len(resource, adjacent[1]).is_err());
            Ok(())
        })?;
        // The candidate must preserve group ownership on both physical tiers.
        assert_eq!(
            support::write(&mut store, OWNER, |write| write.alloc_in(other, group, 64)),
            Err(Error::WrongOwner)
        );
        let (old_large, large) = store.write(OWNER, |write| {
            // The requested order exceeds every refill target: available equals
            // requested, so this exercises the no-split refill branch.
            let old = write.alloc_in(resource, group, 65_536)?;
            write.write_block(resource, old, 0, &vec![0xa5; 65_536])?;
            write.free(resource, old)?;
            Ok((old, write.alloc_in(resource, group, 65_536)?))
        })?;
        store.read(OWNER, |read| {
            let mut bytes = vec![0xff; 65_536];
            read.read_block(resource, large, 0, &mut bytes)?;
            assert!(bytes.iter().all(|byte| *byte == 0));
            assert!(read.block_len(resource, old_large).is_err());
            Ok(())
        })?;
        store.write(OWNER, |write| {
            write.free(resource, large)?;
            write.free(resource, combined)?;
            write.free(resource, adjacent[2])?;
            write.free(resource, adjacent[3])?;
            for _ in 0..16 {
                if write.trim_group(resource, group, 1)? == 0 {
                    return Ok(());
                }
            }
            panic!("small fixture did not finish trimming");
        })?;
        // A fully trimmed group keeps its identity and can refill again.
        let refilled = store.write(OWNER, |write| write.alloc_in(resource, group, 64))?;
        store.read(OWNER, |read| {
            let mut actual = [0xff; 64];
            read.read_block(resource, refilled, 0, &mut actual)?;
            assert_eq!(actual, [0; 64]);
            assert!(read.block_len(resource, combined).is_err());
            assert!(read.block_len(resource, large).is_err());
            Ok(())
        })?;
        store.read(OWNER, |read| {
            let mut actual = [0; 64];
            read.read_block(resource, sentinel, 0, &mut actual)?;
            assert_eq!(actual, [0xee; 64]);
            Ok(())
        })?;
    }
    Ok(())
}

#[derive(Clone, Copy, Debug, Default)]
struct Counts {
    reads: u64,
    read_bytes: u64,
    writes: u64,
    write_bytes: u64,
    lends: u64,
    lend_bytes: u64,
    grows: u64,
    grown_bytes: u64,
}

struct CountingMemory {
    inner: VecMemory,
    counts: Rc<Cell<Counts>>,
}

impl CountingMemory {
    fn count(&self, update: impl FnOnce(&mut Counts)) {
        let mut counts = self.counts.get();
        update(&mut counts);
        self.counts.set(counts);
    }
}

impl Memory for CountingMemory {
    fn abort(&self, error: Error) -> ! {
        self.inner.abort(error)
    }
    fn fresh_store_id(&self) -> Result<StoreId> {
        self.inner.fresh_store_id()
    }
    fn expected_store_id(&self) -> Option<StoreId> {
        self.inner.expected_store_id()
    }
    fn validate_store_id(&self, id: StoreId) -> Result<()> {
        self.inner.validate_store_id(id)
    }
    fn len(&self) -> u64 {
        self.inner.len()
    }
    fn grow_to(&mut self, new_len: u64) -> Result<()> {
        let added = new_len.saturating_sub(self.inner.len());
        self.inner.grow_to(new_len)?;
        self.count(|counts| {
            counts.grows += 1;
            counts.grown_bytes += added;
        });
        Ok(())
    }
    fn read(&self, offset: u64, out: &mut [u8]) -> Result<()> {
        self.count(|counts| {
            counts.reads += 1;
            counts.read_bytes += out.len() as u64;
        });
        self.inner.read(offset, out)
    }
    fn write(&mut self, offset: u64, bytes: &[u8]) -> Result<()> {
        self.count(|counts| {
            counts.writes += 1;
            counts.write_bytes += bytes.len() as u64;
        });
        self.inner.write(offset, bytes)
    }
    fn with_bytes<T>(
        &self,
        offset: u64,
        len: usize,
        scratch: &mut Vec<u8>,
        f: impl FnOnce(&[u8]) -> Result<T>,
    ) -> Result<T> {
        self.count(|counts| {
            counts.lends += 1;
            counts.lend_bytes += len as u64;
        });
        self.inner.with_bytes(offset, len, scratch, f)
    }
}

#[test]
fn grouped_allocation_access_counts() -> Result<()> {
    for placement in [Storage::Retained, Storage::Stable] {
        let retained = Rc::new(Cell::new(Counts::default()));
        let stable = Rc::new(Cell::new(Counts::default()));
        let backing = |counts| CountingMemory {
            inner: VecMemory::new(),
            counts,
        };
        let mut store = Store::format(HybridMemory::new(
            backing(retained.clone()),
            backing(stable.clone()),
        ))?;
        let (resource, group) = store.write(OWNER, |write| {
            let resource = write.with_storage(placement, |write| write.create(917, 1))?;
            Ok((resource, write.new_group(resource, AllocationRole::Index)?))
        })?;
        for (phase, length) in [
            ("fresh_refill", 64),
            ("existing_fragment", 300),
            ("larger_refill", 4096),
        ] {
            retained.set(Counts::default());
            stable.set(Counts::default());
            // Count one complete scope; exclude format, resource/group creation,
            // diagnostics printing and correctness reads below.
            let block = store.write(OWNER, |write| write.alloc_in(resource, group, length))?;
            println!(
                "group_alloc placement={placement:?} phase={phase} len={length} retained={:?} stable={:?}",
                retained.get(),
                stable.get()
            );
            store.read(OWNER, |read| {
                let mut bytes = vec![0xff; length as usize];
                read.read_block(resource, block, 0, &mut bytes)?;
                assert!(bytes.iter().all(|byte| *byte == 0));
                Ok(())
            })?;
        }
    }
    Ok(())
}

#[test]
fn grouped_initialized_prefix_survives_reuse_reopen_and_zeroes_the_tail() -> Result<()> {
    for placement in [Storage::Retained, Storage::Stable] {
        let mut store = Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new()))?;
        let (resource, group) = store.write(OWNER, |write| {
            let resource = write.with_storage(placement, |write| write.create(917, 1))?;
            Ok((
                resource,
                write.new_group(resource, AllocationRole::Payload)?,
            ))
        })?;
        for (len, prefix_len) in [(0, 0), (64, 64), (300, 77), (4096, 1536), (65_536, 1025)] {
            let old = store.write(OWNER, |write| {
                write.alloc_in_initialized(resource, group, len, &vec![0xa5; len as usize])
            })?;
            let prefix: Vec<_> = (0..prefix_len)
                .map(|i| (i as u8).wrapping_mul(17))
                .collect();
            let block = store.write(OWNER, |write| {
                write.free(resource, old)?;
                write.alloc_in_initialized(resource, group, len, &prefix)
            })?;
            assert_ne!(old.incarnation, block.incarnation);
            store = Store::open(store.into_memory())?;
            store.read(OWNER, |read| {
                assert_eq!(read.storage(resource)?, placement);
                assert_eq!(read.block_len(resource, block)?, len);
                assert_eq!(read.block_len(resource, old), Err(Error::StaleHandle));
                let mut actual = vec![0xff; len as usize];
                read.read_block(resource, block, 0, &mut actual)?;
                assert_eq!(&actual[..prefix.len()], prefix);
                assert!(actual[prefix.len()..].iter().all(|byte| *byte == 0));
                Ok(())
            })?;
            store.write(OWNER, |write| write.free(resource, block))?;
        }
        store.write(OWNER, |write| {
            write.retire(resource)?;
            while write.reclaim_step(1)? != 0 {}
            Ok(())
        })?;
        assert_eq!(store.stats()?.group_reserved_bytes, 0);
        assert_eq!(store.stats()?.allocation_groups, 0);
    }
    Ok(())
}

#[test]
fn grouped_initialized_rejections_restore_both_memory_images() -> Result<()> {
    for placement in [Storage::Retained, Storage::Stable] {
        let mut store = Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new()))?;
        let (resource, foreign, group) = store.write(OWNER, |write| {
            let resource = write.with_storage(placement, |write| write.create(917, 1))?;
            let foreign = write.with_storage(placement, |write| write.create(917, 1))?;
            Ok((
                resource,
                foreign,
                write.new_group(resource, AllocationRole::Payload)?,
            ))
        })?;
        for (id, len, expected) in [
            (resource, 2, Error::Bounds),
            (foreign, 3, Error::WrongOwner),
        ] {
            let retained = store.memory().retained().as_bytes().to_vec();
            let stable = store.memory().stable().as_bytes().to_vec();
            let stats = store.stats()?;
            assert_eq!(
                support::write(&mut store, OWNER, |write| {
                    write.alloc_in_initialized(id, group, len, b"new")
                }),
                Err(expected)
            );
            assert_eq!(store.memory().retained().as_bytes(), retained);
            assert_eq!(store.memory().stable().as_bytes(), stable);
            assert_eq!(store.stats()?, stats);
        }
    }
    Ok(())
}

#[test]
fn grouped_initialized_backing_counts_compare_with_separate_publication() -> Result<()> {
    for placement in [Storage::Retained, Storage::Stable] {
        for initialized in [false, true] {
            let retained = Rc::new(Cell::new(Counts::default()));
            let stable = Rc::new(Cell::new(Counts::default()));
            let backing = |counts| CountingMemory {
                inner: VecMemory::new(),
                counts,
            };
            let mut store = Store::format(HybridMemory::new(
                backing(retained.clone()),
                backing(stable.clone()),
            ))?;
            let (resource, group) = store.write(OWNER, |write| {
                let resource = write.with_storage(placement, |write| write.create(917, 1))?;
                Ok((
                    resource,
                    write.new_group(resource, AllocationRole::Payload)?,
                ))
            })?;
            let prefix = vec![0x7b; 1536];
            retained.set(Counts::default());
            stable.set(Counts::default());
            let block = store.write(OWNER, |write| {
                if initialized {
                    write.alloc_in_initialized(resource, group, 4096, &prefix)
                } else {
                    let block = write.alloc_in(resource, group, 4096)?;
                    write.write_block(resource, block, 0, &prefix)?;
                    Ok(block)
                }
            })?;
            println!(
                "grouped_prefix placement={placement:?} initialized={initialized} retained={:?} stable={:?}",
                retained.get(),
                stable.get()
            );
            store.read(OWNER, |read| {
                let mut actual = [0xff; 4096];
                read.read_block(resource, block, 0, &mut actual)?;
                assert_eq!(&actual[..prefix.len()], prefix);
                assert!(actual[prefix.len()..].iter().all(|byte| *byte == 0));
                Ok(())
            })?;
        }
    }
    Ok(())
}
