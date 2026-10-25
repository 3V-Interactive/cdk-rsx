//! Generated module-field caches keep values fresh across calls and host resets.
#![cfg(feature = "derive")]
mod support;

use cdk_rsx_store::binding::{Access, Actor, Memory, MutAccess};
use cdk_rsx_store::module::{Module, ModuleRef};
use cdk_rsx_store::{
    Bindings, Codec, Error, HybridMemory, Memory as BackendMemory, MemoryContract, Persistent,
    ResourceMeta, Result, Storage, Store, StoreRead, StoreWrite, VecMemory,
};
use std::{cell::RefCell, rc::Rc};

mod v1 {
    use super::*;

    #[derive(Persistent, MemoryContract)]
    pub(super) struct State {
        pub(super) first: u64,
        pub(super) second: u64,
        pub(super) zero: (),
    }

    #[derive(Clone, Copy, Persistent)]
    #[persistent(transparent)]
    pub(super) struct MemoryHandle {
        pub(super) inner: ModuleRef<State>,
    }
}

#[derive(Persistent)]
struct Root {
    child: Option<v1::MemoryHandle>,
}
impl MemoryContract for Root {
    const VERSION: u32 = 1;
}

#[derive(Bindings)]
struct Counter {
    memory: Memory<v1::State>,
}
impl<A: Access> CounterView<'_, A> {
    fn first(&self) -> Result<u64> {
        self.memory.first()
    }
    fn second(&self) -> Result<u64> {
        self.memory.second()
    }
    fn zero(&self) -> Result<()> {
        self.memory.zero()
    }
    fn pair(&self) -> Result<(u64, u64)> {
        Ok((self.first()?, self.second()?))
    }
}
impl<A: MutAccess> CounterView<'_, A> {
    fn set_first(&self, value: u64) -> Result<()> {
        self.memory.set_first(value)
    }
    fn set_second(&self, value: u64) -> Result<()> {
        self.memory.set_second(value)
    }
}

#[derive(Bindings)]
struct Services {
    root: Module<Root>,
    counter: Rc<Counter>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ReadEvent {
    storage: Storage,
    offset: u64,
    len: usize,
}
type Trace = Rc<RefCell<Vec<ReadEvent>>>;

/// Observe direct retained loans as well as copied stable reads.
#[derive(Clone)]
struct Observed<const COPY: bool> {
    inner: VecMemory,
    trace: Trace,
}
impl<const COPY: bool> Observed<COPY> {
    fn event(&self, offset: u64, len: usize) {
        self.trace.borrow_mut().push(ReadEvent {
            storage: if COPY {
                Storage::Stable
            } else {
                Storage::Retained
            },
            offset,
            len,
        });
    }
}
impl<const COPY: bool> BackendMemory for Observed<COPY> {
    fn len(&self) -> u64 {
        self.inner.len()
    }
    fn grow_to(&mut self, len: u64) -> Result<()> {
        self.inner.grow_to(len)
    }
    fn read(&self, offset: u64, out: &mut [u8]) -> Result<()> {
        self.event(offset, out.len());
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
        self.event(offset, len);
        if COPY {
            scratch.resize(len, 0);
            self.inner.read(offset, scratch)?;
            f(scratch)
        } else {
            self.inner.with_bytes(offset, len, scratch, f)
        }
    }
}
impl<const COPY: bool> support::SnapshotMemory for Observed<COPY> {
    type Snapshot = Self;
    fn checkpoint(&self) -> Self {
        self.clone()
    }
    fn restore(&self, saved: Self) -> Self {
        saved
    }
}
type Backing = HybridMemory<Observed<false>, Observed<true>>;

struct Fixture {
    store: Store<Backing>,
    actor: Actor<Root, Services>,
    handle: v1::MemoryHandle,
    trace: Trace,
}
fn setup(storage: Storage) -> Result<Fixture> {
    let trace = Trace::default();
    let backing = HybridMemory::new(
        Observed {
            inner: VecMemory::new(),
            trace: trace.clone(),
        },
        Observed {
            inner: VecMemory::new(),
            trace: trace.clone(),
        },
    );
    let mut store = Store::format(backing)?;
    let root = Module::create(&mut store, |write| {
        Ok(Root {
            child: Some(v1::MemoryHandle {
                inner: ModuleRef::new_in(write, storage, |_| {
                    Ok(v1::State {
                        first: 11,
                        second: 22,
                        zero: (),
                    })
                })?,
            }),
        })
    })?;
    let handle = root.read(&store, |_, saved| Ok(saved.child.unwrap()))?;
    let actor = Actor::bind(&store, root, |root, saved| {
        Ok(Services {
            root,
            counter: Rc::new(Counter::bind(saved.child.unwrap())),
        })
    })?;
    Ok(Fixture {
        store,
        actor,
        handle,
        trace,
    })
}
impl Fixture {
    fn metadata(&self) -> Result<ResourceMeta> {
        self.store.read(self.actor.bindings().root.owner(), |read| {
            read.meta(self.handle.inner.resource())
        })
    }
    fn pair(&self) -> Result<(u64, u64)> {
        self.actor
            .read(&self.store, |services| services.counter().pair())
    }
}
fn encoded(first: u64, second: u64) -> Result<Vec<u8>> {
    let mut bytes = vec![0; v1::State::OBJECT_SIZE.unwrap()];
    v1::State {
        first,
        second,
        zero: (),
    }
    .encode_object(&mut bytes)?;
    Ok(bytes)
}
fn overlaps(events: &[ReadEvent], storage: Storage, address: u64, len: u64) -> bool {
    let start = address & !(Storage::Stable as u64);
    events.iter().any(|event| {
        event.storage == storage
            && event.len != 0
            && event.offset < start + len
            && start < event.offset + event.len as u64
    })
}

#[test]
fn alternating_generated_fields_reuse_payload_but_admit_each_new_call() -> Result<()> {
    for storage in [Storage::Retained, Storage::Stable] {
        let fixture = setup(storage)?;
        fixture.trace.borrow_mut().clear();
        let metadata = fixture.metadata()?;
        // Capture the descriptor range through its public reader; avoid depending
        // on the descriptor's private offset calculation or encoded width.
        let descriptor = *fixture.trace.borrow().last().unwrap();
        let payload = metadata.root.unwrap().payload_address()?;
        fixture.actor.read(&fixture.store, |services| {
            if storage == Storage::Retained {
                eprintln!(
                    "bound field cache footprint: Memory<State>={} bytes, StateView={} bytes",
                    std::mem::size_of::<Memory<v1::State>>(),
                    std::mem::size_of_val(&services.counter().memory)
                );
            }
            fixture.trace.borrow_mut().clear();
            for _ in 0..3 {
                assert_eq!(services.counter().first()?, 11);
                assert_eq!(services.counter().second()?, 22);
                services.counter().zero()?;
            }
            Ok(())
        })?;
        assert!(overlaps(
            &fixture.trace.borrow(),
            storage,
            payload,
            metadata.len
        ));
        for _ in 0..3 {
            fixture.actor.read(&fixture.store, |services| {
                fixture.trace.borrow_mut().clear();
                assert_eq!(services.counter().second()?, 22);
                assert_eq!(services.counter().first()?, 11);
                assert_eq!(services.counter().second()?, 22);
                services.counter().zero()
            })?;
            let events = fixture.trace.borrow();
            assert!(events.contains(&descriptor), "warm call skipped admission");
            assert!(!overlaps(&events, storage, payload, metadata.len));
        }
        // A newly bound transient service has its own initially cold cache.
        let dynamic = Counter::bind(fixture.handle);
        fixture.actor.read(&fixture.store, |services| {
            fixture.trace.borrow_mut().clear();
            assert_eq!(services.root().service(&dynamic).pair()?, (11, 22));
            Ok(())
        })?;
        assert!(overlaps(
            &fixture.trace.borrow(),
            storage,
            payload,
            metadata.len
        ));
    }
    Ok(())
}

#[test]
fn alias_setters_raw_payload_writes_and_root_replacement_invalidate_fields() -> Result<()> {
    for storage in [Storage::Retained, Storage::Stable] {
        let mut fixture = setup(storage)?;
        assert_eq!(fixture.pair()?, (11, 22));
        let alias = Counter::bind(fixture.handle);
        fixture.actor.update(&mut fixture.store, |services| {
            assert_eq!(services.counter().pair()?, (11, 22));
            services.root().service(&alias).set_first(31)?;
            assert_eq!(services.counter().pair()?, (31, 22));
            services.counter().set_second(42)?;
            assert_eq!(services.root().service(&alias).pair()?, (31, 42));
            Ok(())
        })?;
        let resource = fixture.handle.inner.resource();
        let owner = fixture.actor.bindings().root.owner();
        fixture.store.write(owner, |write| {
            let block = write.meta(resource)?.root.unwrap();
            write.write_block(resource, block, 0, &encoded(53, 64)?)
        })?;
        assert_eq!(fixture.pair()?, (53, 64));
        fixture.store.write(owner, |write| {
            let mut metadata = write.meta(resource)?;
            let old_root = metadata.root.unwrap();
            let bytes = encoded(75, 86)?;
            let replacement = write.alloc_initialized(resource, bytes.len() as u64, &bytes)?;
            metadata.root = Some(replacement);
            metadata.revision = 0; // Public publication must ignore caller revision.
            write.set_meta(resource, metadata)?;
            write.free(resource, old_root)
        })?;
        assert_eq!(fixture.pair()?, (75, 86));
        let metadata = fixture.metadata()?;
        fixture.store = Store::open(fixture.store.into_memory())?;
        // The same service survives the native reopen; its saved bytes do not.
        fixture.actor.read(&fixture.store, |services| {
            fixture.trace.borrow_mut().clear();
            assert_eq!(services.counter().pair()?, (75, 86));
            Ok(())
        })?;
        assert!(overlaps(
            &fixture.trace.borrow(),
            storage,
            metadata.root.unwrap().payload_address()?,
            metadata.len
        ));
    }
    Ok(())
}

#[test]
fn cached_fields_never_hide_freed_roots_or_retired_resources() -> Result<()> {
    for storage in [Storage::Retained, Storage::Stable] {
        let mut fixture = setup(storage)?;
        assert_eq!(fixture.pair()?, (11, 22));
        fixture
            .actor
            .read(&fixture.store, |services| services.counter().zero())?;
        let resource = fixture.handle.inner.resource();
        fixture
            .store
            .write(fixture.actor.bindings().root.owner(), |write| {
                let root = write.meta(resource)?.root.unwrap();
                write.free(resource, root)
            })?;
        assert!(fixture.pair().is_err());
        assert!(
            fixture
                .actor
                .read(&fixture.store, |services| services.counter().zero())
                .is_err()
        );

        let mut fixture = setup(storage)?;
        assert_eq!(fixture.pair()?, (11, 22));
        fixture
            .actor
            .read(&fixture.store, |services| services.counter().zero())?;
        fixture.actor.update(&mut fixture.store, |services| {
            services.root().edit(|root| {
                root.child = None;
                Ok(())
            })
        })?;
        assert_eq!(fixture.pair(), Err(Error::Retired));
        assert_eq!(
            fixture
                .actor
                .read(&fixture.store, |services| services.counter().zero()),
            Err(Error::Retired)
        );
        fixture
            .store
            .write(fixture.actor.bindings().root.owner(), |write| {
                while write.reclaim_step(64)? != 0 {}
                Ok(())
            })?;
        assert_eq!(fixture.pair(), Err(Error::StaleHandle));
        let replacement = fixture.actor.update(&mut fixture.store, |services| {
            let child = services.root().create(|write| {
                Ok(v1::MemoryHandle {
                    inner: ModuleRef::new_in(write, storage, |_| {
                        Ok(v1::State {
                            first: 99,
                            second: 100,
                            zero: (),
                        })
                    })?,
                })
            })?;
            services.root().edit(|root| {
                root.child = Some(child);
                Ok(())
            })?;
            Ok(child)
        })?;
        assert_eq!(
            replacement.inner.resource().slot(),
            fixture.handle.inner.resource().slot()
        );
        assert_ne!(
            replacement.inner.resource().serial(),
            fixture.handle.inner.resource().serial()
        );
        assert_eq!(fixture.pair(), Err(Error::StaleHandle));
    }
    Ok(())
}

#[test]
fn warm_service_cache_is_not_authority_for_another_owner_or_store() -> Result<()> {
    for storage in [Storage::Retained, Storage::Stable] {
        let mut fixture = setup(storage)?;
        assert_eq!(fixture.pair()?, (11, 22));
        let same_service = fixture.actor.bindings().counter.clone();
        let other_root =
            Module::create_named(&mut fixture.store, "other", |_| Ok(Root { child: None }))?;
        let other_owner = Actor::bind(&fixture.store, other_root, |root, _| {
            Ok(Services {
                root,
                counter: same_service.clone(),
            })
        })?;
        assert_eq!(
            other_owner.read(&fixture.store, |services| services.counter().pair()),
            Err(Error::WrongOwner)
        );
        let other = setup(storage)?;
        let other_store = Actor::bind(&other.store, other.actor.bindings().root, |root, _| {
            Ok(Services {
                root,
                counter: same_service.clone(),
            })
        })?;
        assert_eq!(
            other_store.read(&other.store, |services| services.counter().pair()),
            Err(Error::WrongStore)
        );
        assert_eq!(fixture.pair()?, (11, 22));
    }
    Ok(())
}

#[test]
fn native_trap_retry_cannot_reuse_bytes_at_the_same_revision() -> Result<()> {
    for storage in [Storage::Retained, Storage::Stable] {
        let mut fixture = setup(storage)?;
        assert_eq!(fixture.pair()?, (11, 22));
        let revision = fixture.metadata()?.revision;
        let actor = &fixture.actor;
        assert_eq!(
            support::call(&mut fixture.store, |store| -> Result<()> {
                actor.update(store, |services| {
                    services.counter().set_first(91)?;
                    assert_eq!(services.counter().pair()?, (91, 22));
                    Ok(())
                })?;
                std::panic::panic_any(Error::Capacity)
            }),
            Err(Error::Capacity)
        );
        assert_eq!(fixture.metadata()?.revision, revision);
        // Do not read through the service between restoring N and writing N+1.
        // Its old cache still contains 91 at N+1. The new Store instance must
        // invalidate it before this retry reaches that same numerical revision.
        fixture.actor.update(&mut fixture.store, |services| {
            services.counter().set_first(102)?;
            assert_eq!(services.counter().pair()?, (102, 22));
            Ok(())
        })?;
        assert_eq!(fixture.metadata()?.revision, revision + 1);
        assert_eq!(fixture.pair()?, (102, 22));
    }
    Ok(())
}
