#![cfg(feature = "derive")]

use cdk_rsx_collections::{bloom::BloomFilter, cell::Cell};
use cdk_rsx_store::binding::{Actor, Memory};
use cdk_rsx_store::module::{Module, ModuleRef};
use cdk_rsx_store::{
    Bindings, HybridMemory, MemoryContract, Persistent, Result, Storage, Store, StoreRead,
    StoreWrite, VecMemory,
};

mod membership {
    use super::*;

    pub mod memory {
        use super::*;

        pub mod v1 {
            use super::*;

            #[derive(Persistent, MemoryContract)]
            pub struct Memory {
                pub(in super::super) seen: BloomFilter<u64>,
                pub(in super::super) visits: Cell<u64>,
            }

            #[derive(Clone, Copy, Persistent)]
            #[persistent(transparent)]
            pub struct MemoryHandle {
                pub(in super::super) inner: ModuleRef<Memory>,
            }

            pub fn new(tx: &mut impl StoreWrite, storage: Storage) -> Result<MemoryHandle> {
                Ok(MemoryHandle {
                    inner: ModuleRef::new_in(tx, storage, |tx| {
                        Ok(Memory {
                            seen: BloomFilter::new(tx, 1_024)?,
                            visits: Cell::new(tx, 0)?,
                        })
                    })?,
                })
            }
        }
        pub use v1 as current;
    }
    use memory::current as Mem;

    #[derive(Bindings)]
    pub struct Membership {
        memory: Memory<Mem::Memory>,
    }

    #[test]
    fn scoped_extend_iterates_borrowed_input_between_short_store_borrows() -> Result<()> {
        for placement in [Storage::Retained, Storage::Stable] {
            let (mut store, actor, _) = setup(placement)?;
            actor.update(&mut store, |app| {
                let service = app.membership();
                let seen = service.memory.seen()?;
                let visits = service.memory.visits()?;
                assert!(seen.is_empty()?);
                assert_eq!(seen.capacity()?, 1_024);
                let keys: Vec<u64> = (0..128).collect();
                let changed = seen.extend(keys.iter().map(|key| {
                    // These operations would fail reentrancy if extend held
                    // the Store writer while requesting its next input item.
                    visits.set(*key).unwrap();
                    let _ = seen.contains(key).unwrap();
                    *key
                }))?;
                assert!(changed > 0 && changed <= keys.len() as u64);
                assert_eq!(visits.get()?, 127);
                for key in &keys {
                    assert!(seen.contains(key)?);
                }
                assert_eq!(seen.extend(keys.iter().copied())?, 0);
                let info = seen.info()?;
                assert_eq!(info.capacity, 1_024);
                assert!(info.set_bits > 0 && info.set_bits <= info.bit_capacity);
                Ok(())
            })?;
            actor.read(&store, |app| {
                let service = app.membership();
                assert!(!service.memory.seen()?.is_empty()?);
                assert!(service.memory.seen()?.contains(&127)?);
                assert_eq!(service.memory.visits()?.get()?, 127);
                Ok(())
            })?;
            actor.update(&mut store, |app| {
                let service = app.membership();
                let seen = service.memory.seen()?;
                seen.clear()?;
                assert!(seen.is_empty()?);
                assert!(!seen.contains(&127)?);
                assert!(seen.insert(&127)?);
                assert!(!seen.insert(&127)?);
                Ok(())
            })?;
        }
        Ok(())
    }

    #[test]
    fn retained_root_owns_stable_filter_through_opaque_module_and_detachment_reclaims_it()
    -> Result<()> {
        let (mut store, actor, root) = setup(Storage::Stable)?;
        let filter = actor.update(&mut store, |app| {
            let service = app.membership();
            service.memory.seen()?.extend(0..512)?;
            Ok(service.memory.get()?.seen)
        })?;
        let (retained, stable) = store.into_memory().into_parts();
        let mut store = Store::open(HybridMemory::new(
            VecMemory::from_bytes(retained.into_bytes()),
            VecMemory::from_bytes(stable.into_bytes()),
        ))?;
        let reopened = Module::<Root>::open(&store)?;
        let rebound = Actor::bind(&store, reopened, |_, saved| {
            Ok(Services {
                membership: Membership::bind(saved.membership.unwrap()),
            })
        })?;
        rebound.read(&store, |app| {
            let service = app.membership();
            for key in 0..512 {
                assert!(service.memory.seen()?.contains(&key)?);
            }
            Ok(())
        })?;
        root.read(&store, |read, state| {
            assert_eq!(read.storage(filter.id())?, Storage::Stable);
            assert_eq!(
                state.membership.unwrap().inner.storage(read)?,
                Storage::Stable
            );
            Ok(())
        })?;
        root.update(&mut store, |_, state| {
            state.membership = None;
            Ok(())
        })?;
        // Physical reclamation is bounded. The transient service and copied
        // filter handle stay alive here but do not pin persistent descendants.
        for _ in 0..1_024 {
            if store.stats()?.retired_resources == 0 {
                break;
            }
            root.update(&mut store, |tx, _| {
                assert!(tx.reclaim_step(8)? <= 8);
                Ok(())
            })?;
        }
        assert_eq!(store.stats()?.retired_resources, 0);
        assert!(
            root.read(&store, |read, _| filter.contains(read, &127))
                .is_err()
        );
        Ok(())
    }
}

#[derive(Persistent)]
struct Root {
    membership: Option<membership::memory::v1::MemoryHandle>,
}
impl MemoryContract for Root {
    const VERSION: u32 = 1;
}

#[derive(Bindings)]
struct Services {
    membership: membership::Membership,
}

type Backing = HybridMemory<VecMemory, VecMemory>;
type Fixture = (Store<Backing>, Actor<Root, Services>, Module<Root>);

fn setup(storage: Storage) -> Result<Fixture> {
    let mut store = Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new()))?;
    let root = Module::create_in(&mut store, Storage::Retained, |tx| {
        Ok(Root {
            membership: Some(membership::memory::v1::new(tx, storage)?),
        })
    })?;
    let actor = Actor::bind(&store, root, |_, saved| {
        Ok(Services {
            membership: membership::Membership::bind(saved.membership.unwrap()),
        })
    })?;
    Ok((store, actor, root))
}
