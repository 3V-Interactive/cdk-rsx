//! Admission remains valid across inline/spill transitions and cache eviction.
use cdk_rsx_store::storage::read_block_with;
use cdk_rsx_store::{
    BlockId, Error, HybridMemory, Memory, OwnerId, ResourceId, Result, Storage, Store, StoreRead,
    StoreWrite, VecMemory,
};

const OWNER: OwnerId = OwnerId(17_204);

#[derive(Default)]
struct CopyingMemory(VecMemory);
impl Memory for CopyingMemory {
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

type Backing = HybridMemory<VecMemory, CopyingMemory>;
type Item = (ResourceId, BlockId);

fn fixture(storage: Storage) -> Result<(Store<Backing>, Vec<Item>)> {
    let mut store = Store::format(HybridMemory::new(
        VecMemory::new(),
        CopyingMemory::default(),
    ))?;
    let items = store.write(OWNER, |write| {
        write.with_storage(storage, |write| {
            (0..144)
                .map(|index| {
                    let resource = write.create(17, 204)?;
                    let block = write.alloc_initialized(resource, 8, &[index as u8; 8])?;
                    Ok((resource, block))
                })
                .collect::<Result<Vec<_>>>()
        })
    })?;
    Ok((store, items))
}

fn read_item(read: &impl StoreRead, item: Item) -> Result<[u8; 8]> {
    read_block_with(read, item.0, item.1, 0, 8, |bytes| {
        Ok(bytes.try_into().unwrap())
    })
}

fn nested_reads(read: &impl StoreRead, items: &[Item]) -> Result<()> {
    read_block_with(read, items[0].0, items[0].1, 0, 8, |outer| {
        assert_eq!(outer, [0; 8]);
        // Exceed both descriptor and block cache limits while the outer bytes
        // are borrowed. Cache movement must not retain a RefCell borrow or
        // move a backing byte window; copying scopes need independent scratch.
        for (index, &item) in items.iter().enumerate().skip(1) {
            assert_eq!(read_item(read, item)?, [index as u8; 8]);
        }
        assert_eq!(outer, [0; 8]);
        assert_eq!(read_item(read, items[0])?, [0; 8]);
        Ok(())
    })
}

#[test]
fn nested_borrow_survives_inline_spill_and_capacity_eviction() -> Result<()> {
    for storage in [Storage::Retained, Storage::Stable] {
        let (mut store, items) = fixture(storage)?;
        store.read(OWNER, |read| nested_reads(read, &items))?;
        store.write(OWNER, |write| nested_reads(write, &items))?;
    }
    Ok(())
}

#[test]
fn inline_and_spilled_admissions_cannot_revive_freed_or_retired_identities() -> Result<()> {
    for storage in [Storage::Retained, Storage::Stable] {
        for target_index in [0, 3, 8, 143] {
            let (mut store, items) = fixture(storage)?;
            store.write(OWNER, |write| {
                // Cover early inline, evicted and still-spilled targets after
                // pressure, before freeing and reusing their allocations.
                for (index, &item) in items.iter().enumerate() {
                    assert_eq!(read_item(write, item)?, [index as u8; 8]);
                }
                let (resource, old) = items[target_index];
                write.free(resource, old)?;
                assert_eq!(write.block_len(resource, old), Err(Error::StaleHandle));
                let replacement = write.alloc_initialized(resource, 8, b"replaced")?;
                assert_eq!(replacement.offset, old.offset);
                assert_ne!(replacement.incarnation, old.incarnation);
                assert_eq!(read_item(write, (resource, replacement))?, *b"replaced");
                assert_eq!(write.block_len(resource, old), Err(Error::StaleHandle));
                write.retire(resource)?;
                assert_eq!(write.block_len(resource, replacement), Err(Error::Retired));
                while write.reclaim_step(8)? != 0 {}
                let next = write.with_storage(storage, |write| write.create(17, 204))?;
                assert_eq!(next.slot(), resource.slot());
                assert_ne!(next.serial(), resource.serial());
                assert_eq!(write.meta(resource), Err(Error::StaleHandle));
                assert_eq!(write.meta(next)?.kind, 17);
                Ok(())
            })?;
        }
    }
    Ok(())
}
