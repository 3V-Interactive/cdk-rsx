//! Immutable admission retains complete identity and all public descriptor facts.
use cdk_rsx_store::{
    Codec, Error, HybridMemory, Memory, OwnerId, ResourceId, ResourceMeta, Result, Storage, Store,
    StoreRead, StoreWrite, VecMemory,
};
use std::{cell::Cell, rc::Rc};

const OWNER: OwnerId = OwnerId(17_701);
struct Counted {
    memory: VecMemory,
    reads: Rc<Cell<usize>>,
}
impl Memory for Counted {
    fn len(&self) -> u64 {
        self.memory.len()
    }
    fn grow_to(&mut self, len: u64) -> Result<()> {
        self.memory.grow_to(len)
    }
    fn read(&self, offset: u64, out: &mut [u8]) -> Result<()> {
        self.reads.set(self.reads.get() + 1);
        self.memory.read(offset, out)
    }
    fn write(&mut self, offset: u64, bytes: &[u8]) -> Result<()> {
        self.memory.write(offset, bytes)
    }
}
type Image = HybridMemory<Counted, VecMemory>;

struct Saved {
    id: ResourceId,
    meta: ResourceMeta,
    storage: Storage,
    inbound: u64,
    rank: Option<u32>,
}
fn fixture() -> Result<(Store<Image>, Vec<Saved>, Rc<Cell<usize>>)> {
    let reads = Rc::new(Cell::new(0));
    let mut store = Store::format(HybridMemory::new(
        Counted {
            memory: VecMemory::new(),
            reads: reads.clone(),
        },
        VecMemory::new(),
    ))?;
    let saved = store.write(OWNER, |write| {
        let parent = write.create_ranked(1, 1, 3)?;
        let mut ids = Vec::new();
        for index in 0..70u64 {
            let storage = if index % 2 == 0 {
                Storage::Retained
            } else {
                Storage::Stable
            };
            write.set_storage(storage)?;
            let id = if index == 0 {
                write.create(2, 100 + index)?
            } else {
                write.create_ranked(2, 100 + index, (index % 3) as u32)?
            };
            let root = write.alloc_initialized(id, 8, &index.to_le_bytes())?;
            let mut meta = write.meta(id)?;
            meta.root = Some(root);
            meta.len = 8;
            meta.aux = [index, index + 1, index + 2, index + 3];
            write.set_meta(id, meta)?;
            for _ in 0..index % 3 {
                write.retain(parent, id)?;
            }
            ids.push((id, storage, index));
        }
        ids.into_iter()
            .map(|(id, storage, index)| {
                Ok(Saved {
                    id,
                    meta: write.meta(id)?,
                    storage,
                    inbound: index % 3,
                    rank: (index != 0).then_some((index % 3) as u32),
                })
            })
            .collect::<Result<Vec<_>>>()
    })?;
    Ok((store, saved, reads))
}
fn facts(read: &impl StoreRead, saved: &Saved) -> Result<()> {
    assert_eq!(read.meta(saved.id)?, saved.meta);
    assert_eq!(read.storage(saved.id)?, saved.storage);
    assert_eq!(read.inbound_refs(saved.id)?, saved.inbound);
    assert_eq!(read.reference_depth(saved.id)?, saved.rank);
    Ok(())
}

#[test]
fn read_admission_preserves_facts_and_identity_through_spill_eviction_and_new_scopes() -> Result<()>
{
    let (mut store, saved, reads) = fixture()?;
    let (_foreign_store, foreign, _) = fixture()?;
    for index in [0, 1, 69] {
        assert_eq!(saved[index].id.slot(), foreign[index].id.slot());
        assert_eq!(saved[index].id.serial(), foreign[index].id.serial());
        assert_ne!(saved[index].id.store_id(), foreign[index].id.store_id());
    }
    store.read(OWNER, |read| {
        // Exercise both the inline entry and an allocated descriptor-cache node.
        for index in [0, 1] {
            facts(read, &saved[index])?;
            let before = reads.get();
            facts(read, &saved[index])?;
            assert_eq!(reads.get(), before, "warm facts must reuse admission");
            assert_eq!(read.meta(foreign[index].id), Err(Error::WrongStore));
            let mut encoded = cdk_rsx_store::codec::to_bytes(&saved[index].id)?;
            encoded[24..32].copy_from_slice(&(saved[index].id.serial() + 1).to_le_bytes());
            assert_eq!(
                read.meta(ResourceId::decode(&encoded)?),
                Err(Error::StaleHandle)
            );
            facts(read, &saved[index])?;
        }
        for entry in &saved {
            facts(read, entry)?;
        }
        let before = reads.get();
        for entry in &saved {
            facts(read, entry)?;
        }
        assert!(
            reads.get() > before,
            "fixture must exceed bounded cache capacity"
        );
        for index in [0, 1, 69] {
            assert_eq!(read.meta(foreign[index].id), Err(Error::WrongStore));
            facts(read, &saved[index])?;
        }
        Ok(())
    })?;
    store.read(OwnerId(OWNER.0 + 1), |read| {
        assert_eq!(read.meta(saved[0].id), Err(Error::WrongOwner));
        assert_eq!(read.storage(saved[69].id), Err(Error::WrongOwner));
        Ok(())
    })?;
    // The first resource has no retaining edges. A subsequent scope must not
    // reuse its previous admission after retirement, reclamation or slot reuse.
    let old = saved[0].id;
    store.write(OWNER, |write| write.retire(old))?;
    assert_eq!(
        store.read(OWNER, |read| read.meta(old)),
        Err(Error::Retired)
    );
    let fresh = store.write(OWNER, |write| {
        while write.reclaim_step(16)? != 0 {}
        write.create_ranked(7, 9, 0)
    })?;
    assert_eq!(
        fresh.slot(),
        old.slot(),
        "fixture must reuse the descriptor slot"
    );
    assert_ne!(fresh.serial(), old.serial());
    let store = Store::open(store.into_memory())?;
    store.read(OWNER, |read| {
        assert_eq!(read.meta(fresh)?.kind, 7);
        assert_eq!(read.meta(old), Err(Error::StaleHandle));
        assert_eq!(read.reference_depth(fresh)?, Some(0));
        facts(read, &saved[69])
    })
}
