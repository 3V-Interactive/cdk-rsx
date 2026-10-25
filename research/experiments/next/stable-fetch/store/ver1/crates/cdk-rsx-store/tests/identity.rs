//! Store namespaces distinguish identical local allocation histories.
mod support;
use cdk_rsx_store::codec::to_bytes;
use cdk_rsx_store::collections::cell::Cell;
use cdk_rsx_store::collections::map::Map;
use cdk_rsx_store::{
    BlockId, Codec, Error, Memory, OwnerId, ResourceId, Result, Store, StoreId, StoreRead,
    StoreWrite, VecMemory,
};
use std::cell::{Cell as Counter, RefCell};
use std::rc::Rc;

const OWNER: OwnerId = OwnerId(17);

#[derive(Clone)]
struct DomainMemory {
    bytes: Rc<RefCell<VecMemory>>,
    fresh: Result<StoreId>,
    expected: Option<StoreId>,
    growths: Rc<Counter<usize>>,
    writes: Rc<Counter<usize>>,
}
impl DomainMemory {
    fn new(fresh: Result<StoreId>, expected: Option<StoreId>) -> Self {
        Self {
            bytes: Rc::new(RefCell::new(VecMemory::new())),
            fresh,
            expected,
            growths: Rc::new(Counter::new(0)),
            writes: Rc::new(Counter::new(0)),
        }
    }
}
impl Memory for DomainMemory {
    fn fresh_store_id(&self) -> Result<StoreId> {
        self.fresh.clone()
    }
    fn expected_store_id(&self) -> Option<StoreId> {
        self.expected
    }
    fn len(&self) -> u64 {
        self.bytes.borrow().len()
    }
    fn grow_to(&mut self, new_len: u64) -> Result<()> {
        self.growths.set(self.growths.get() + 1);
        self.bytes.borrow_mut().grow_to(new_len)
    }
    fn read(&self, offset: u64, out: &mut [u8]) -> Result<()> {
        self.bytes.borrow().read(offset, out)
    }
    fn write(&mut self, offset: u64, bytes: &[u8]) -> Result<()> {
        self.writes.set(self.writes.get() + 1);
        self.bytes.borrow_mut().write(offset, bytes)
    }
}

fn allocated_store() -> (Store<VecMemory>, ResourceId, BlockId) {
    let mut store = Store::format(VecMemory::new()).unwrap();
    let (resource, block) = store
        .write(OWNER, |tx| {
            let resource = tx.create(41, 3)?;
            let block = tx.alloc(resource, 4)?;
            tx.write_block(resource, block, 0, b"safe")?;
            Ok((resource, block))
        })
        .unwrap();
    (store, resource, block)
}

#[test]
fn independent_stores_qualify_otherwise_identical_local_handles() {
    let (left, a, _) = allocated_store();
    let (right, b, _) = allocated_store();
    assert_eq!(a.slot(), b.slot());
    assert_eq!(a.serial(), b.serial());
    assert_ne!(left.store_id(), right.store_id());
    assert_eq!(a.store_id(), left.store_id());
    assert_eq!(b.store_id(), right.store_id());
    assert_ne!(a, b);
    assert_ne!(to_bytes(&a).unwrap(), to_bytes(&b).unwrap());
}

#[test]
fn foreign_reads_fail_even_when_local_descriptor_and_block_caches_are_warm() {
    let (store, local, block) = allocated_store();
    let (_, foreign, foreign_block) = allocated_store();
    store
        .read(OWNER, |read| {
            read.meta(local)?;
            assert_eq!(read.block_len(local, block)?, 4);
            let mut bytes = [0; 4];
            read.read_block(local, block, 0, &mut bytes)?;
            assert_eq!(read.meta(foreign), Err(Error::WrongStore));
            assert_eq!(read.inbound_refs(foreign), Err(Error::WrongStore));
            assert_eq!(
                read.block_len(foreign, foreign_block),
                Err(Error::WrongStore)
            );
            assert_eq!(
                read.read_block(foreign, foreign_block, 0, &mut bytes),
                Err(Error::WrongStore)
            );
            assert_eq!(bytes, *b"safe");
            read.read_block(local, block, 0, &mut bytes)?;
            assert_eq!(bytes, *b"safe");
            Ok(())
        })
        .unwrap();

    let empty = Store::format(VecMemory::new()).unwrap();
    assert_eq!(
        empty.read(OWNER, |read| read.meta(foreign)),
        Err(Error::WrongStore)
    );
}

#[test]
fn foreign_mutations_fail_without_changing_matching_local_resources() {
    let (mut store, local, local_block) = allocated_store();
    let (_, foreign, foreign_block) = allocated_store();
    let original = store.read(OWNER, |read| read.meta(local)).unwrap();
    assert_eq!(
        support::write(&mut store, OWNER, |tx| tx
            .set_meta(foreign, original.clone())),
        Err(Error::WrongStore)
    );
    assert_eq!(
        support::write(&mut store, OWNER, |tx| tx.alloc(foreign, 8)),
        Err(Error::WrongStore)
    );
    assert_eq!(
        support::write(&mut store, OWNER, |tx| tx.write_block(
            foreign,
            foreign_block,
            0,
            b"oops"
        )),
        Err(Error::WrongStore)
    );
    assert_eq!(
        support::write(&mut store, OWNER, |tx| tx.free(foreign, foreign_block)),
        Err(Error::WrongStore)
    );
    assert_eq!(
        support::write(&mut store, OWNER, |tx| tx.retire(foreign)),
        Err(Error::WrongStore)
    );
    assert_eq!(store.read(OWNER, |read| read.meta(local)), Ok(original));
    store
        .read(OWNER, |read| {
            let mut bytes = [0; 4];
            read.read_block(local, local_block, 0, &mut bytes)?;
            assert_eq!(bytes, *b"safe");
            Ok(())
        })
        .unwrap();
}

#[test]
fn foreign_retention_endpoints_are_rejected_and_caught_errors_abort() {
    let (mut store, local, block) = allocated_store();
    let (_, foreign, _) = allocated_store();
    let child = store.write(OWNER, |tx| tx.create(41, 3)).unwrap();
    for (from, to) in [(local, foreign), (foreign, local)] {
        assert_eq!(
            support::write(&mut store, OWNER, |tx| tx.retain(from, to)),
            Err(Error::WrongStore)
        );
        assert_eq!(
            support::write(&mut store, OWNER, |tx| tx.release(from, to)),
            Err(Error::WrongStore)
        );
    }
    assert_eq!(
        support::write(&mut store, OWNER, |tx| {
            tx.write_block(local, block, 0, b"edit")?;
            tx.retain(local, child)?;
            assert_eq!(tx.retain(local, foreign), Err(Error::WrongStore));
            Ok(())
        }),
        Err(Error::WrongStore)
    );
    store
        .read(OWNER, |read| {
            assert_eq!(read.inbound_refs(child)?, 0);
            assert_eq!(read.inbound_refs(local)?, 0);
            let mut bytes = [0; 4];
            read.read_block(local, block, 0, &mut bytes)?;
            assert_eq!(bytes, *b"safe");
            Ok(())
        })
        .unwrap();
}

#[test]
fn store_identity_and_encoded_handles_survive_reopen_and_image_copy() {
    let (store, resource, block) = allocated_store();
    let identity = store.store_id();
    let bytes = to_bytes(&resource).unwrap();
    assert_eq!(bytes.len(), 32);
    assert_eq!(&bytes[16..24], resource.slot().to_le_bytes());
    assert_eq!(&bytes[24..32], resource.serial().to_le_bytes());
    let image = store.into_memory();
    let duplicate = image.clone();
    for backing in [image, duplicate] {
        let reopened = Store::open(backing).unwrap();
        assert_eq!(reopened.store_id(), identity);
        let restored = ResourceId::decode(&bytes).unwrap();
        assert_eq!(restored, resource);
        reopened
            .read(OWNER, |read| {
                let mut bytes = [0; 4];
                read.read_block(restored, block, 0, &mut bytes)?;
                assert_eq!(bytes, *b"safe");
                Ok(())
            })
            .unwrap();
    }
    // A byte-for-byte copy is the same image namespace, not a newly minted store.
}

#[test]
fn typed_handles_and_nested_values_cannot_cross_store_boundaries() {
    let mut left = Store::format(VecMemory::new()).unwrap();
    let mut right = Store::format(VecMemory::new()).unwrap();
    let map = left.write(OWNER, |tx| Map::<u64, u64>::new(tx)).unwrap();
    let other = right.write(OWNER, |tx| Map::<u64, u64>::new(tx)).unwrap();
    left.write(OWNER, |tx| map.put(tx, 7, 11)).unwrap();
    right.write(OWNER, |tx| other.put(tx, 7, 99)).unwrap();
    let restored = Map::<u64, u64>::decode(&to_bytes(&map).unwrap()).unwrap();
    assert_eq!(
        right.read(OWNER, |read| restored.get(read, &7)),
        Err(Error::WrongStore)
    );
    assert_eq!(
        support::write(&mut right, OWNER, |tx| restored.put(tx, 7, 100)),
        Err(Error::WrongStore)
    );
    let before = right.stats().unwrap().live_resources;
    assert_eq!(
        support::write(&mut right, OWNER, |tx| Cell::new(tx, restored)),
        Err(Error::WrongStore)
    );
    assert_eq!(right.stats().unwrap().live_resources, before);
    assert_eq!(right.read(OWNER, |read| other.get(read, &7)), Ok(Some(99)));
    assert_eq!(left.read(OWNER, |read| map.get(read, &7)), Ok(Some(11)));
}

#[test]
fn fixed_backend_domain_persists_and_reopens_without_minting_an_identity() {
    let domain = StoreId::from_bytes(*b"test-fixed-zone!");
    let mut store = Store::format(DomainMemory::new(Ok(domain), Some(domain))).unwrap();
    assert_eq!(store.store_id(), domain);
    let resource = store.write(OWNER, |tx| tx.create(41, 3)).unwrap();
    assert_eq!(resource.store_id(), domain);
    let mut backing = store.into_memory();
    // A reopen must use the persisted identity even if minting is unavailable.
    backing.fresh = Err(Error::EntropyUnavailable);
    let reopened = Store::open(backing).unwrap();
    assert_eq!(reopened.store_id(), domain);
    assert_eq!(
        reopened
            .read(OWNER, |read| read.meta(resource))
            .unwrap()
            .kind,
        41
    );
}

#[test]
fn fixed_backend_domain_rejects_another_domains_image_without_writes() {
    let domain = StoreId::from_bytes([0x34; 16]);
    let store = Store::format(DomainMemory::new(Ok(domain), Some(domain))).unwrap();
    let mut backing = store.into_memory();
    let observed = backing.clone();
    let old_writes = observed.writes.get();
    let old_growths = observed.growths.get();
    backing.expected = Some(StoreId::from_bytes([0x56; 16]));
    assert!(matches!(Store::open(backing), Err(Error::WrongStore)));
    assert_eq!(observed.writes.get(), old_writes);
    assert_eq!(observed.growths.get(), old_growths);
    assert_eq!(Store::open(observed).unwrap().store_id(), domain);
}

#[test]
fn invalid_or_failed_identity_minting_does_not_grow_or_write_backing() {
    for (fresh, expected_error) in [
        (
            Ok(StoreId::from_bytes([0; 16])),
            Error::InvalidInput("nil store identity"),
        ),
        (Err(Error::EntropyUnavailable), Error::EntropyUnavailable),
    ] {
        let backing = DomainMemory::new(fresh, None);
        let observed = backing.clone();
        match Store::format(backing) {
            Err(error) => assert_eq!(error, expected_error),
            Ok(_) => panic!("format unexpectedly accepted an unavailable identity"),
        }
        assert_eq!(observed.growths.get(), 0);
        assert_eq!(observed.writes.get(), 0);
        assert!(observed.is_empty());
    }
}

#[test]
fn conflicting_backend_identity_contract_is_rejected_before_formatting() {
    let backing = DomainMemory::new(
        Ok(StoreId::from_bytes([0x34; 16])),
        Some(StoreId::from_bytes([0x56; 16])),
    );
    let observed = backing.clone();
    assert!(matches!(Store::format(backing), Err(Error::WrongStore)));
    assert_eq!(observed.growths.get(), 0);
    assert_eq!(observed.writes.get(), 0);
    assert!(observed.is_empty());
}
