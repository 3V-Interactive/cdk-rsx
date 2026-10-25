//! Mixed records keep small field operations independent of neighboring payloads.
#![cfg(feature = "derive")]

use cdk_rsx_store::binding::{Access, Actor, Memory, MutAccess};
use cdk_rsx_store::codec::{BoundedBytes, BoundedString, BoundedVec};
use cdk_rsx_store::collections::cell::Cell;
use cdk_rsx_store::module::{Module, ModuleRef};
use cdk_rsx_store::{
    Bindings, Codec, Error, HybridMemory, Memory as BackendMemory, MemoryContract, Persistent,
    Result, Storage, Store, StoreWrite, VecMemory,
};
use std::{cell::Cell as Counter, rc::Rc};

const STAMP: u64 = 0x1234_5678_9abc_def0;
const INITIAL_BYTES: usize = 8192;

#[derive(Default)]
struct Traffic {
    reads: Counter<usize>,
    writes: Counter<usize>,
}
impl Traffic {
    fn reset(&self) {
        self.reads.set(0);
        self.writes.set(0);
    }
}

struct CountMemory {
    inner: VecMemory,
    traffic: Rc<Traffic>,
    lends: bool,
}
impl CountMemory {
    fn new(lends: bool) -> Self {
        Self {
            inner: VecMemory::new(),
            traffic: Rc::default(),
            lends,
        }
    }
}
impl BackendMemory for CountMemory {
    fn len(&self) -> u64 {
        self.inner.len()
    }
    fn grow_to(&mut self, len: u64) -> Result<()> {
        self.inner.grow_to(len)
    }
    fn read(&self, offset: u64, bytes: &mut [u8]) -> Result<()> {
        self.traffic
            .reads
            .set(self.traffic.reads.get() + bytes.len());
        self.inner.read(offset, bytes)
    }
    fn write(&mut self, offset: u64, bytes: &[u8]) -> Result<()> {
        self.traffic
            .writes
            .set(self.traffic.writes.get() + bytes.len());
        self.inner.write(offset, bytes)
    }
    fn with_bytes<T>(
        &self,
        offset: u64,
        len: usize,
        scratch: &mut Vec<u8>,
        f: impl FnOnce(&[u8]) -> Result<T>,
    ) -> Result<T> {
        if self.lends {
            self.traffic.reads.set(self.traffic.reads.get() + len);
            self.inner.with_bytes(offset, len, scratch, f)
        } else {
            scratch.resize(len, 0);
            self.read(offset, scratch)?;
            f(scratch)
        }
    }
}

mod mixed {
    use super::*;

    pub mod v1 {
        use super::*;

        #[derive(Persistent, MemoryContract)]
        pub struct State {
            pub(super) count: u64,
            pub(super) data: BoundedBytes<32_768>,
            pub(super) first: Option<Cell<u64>>,
            pub(super) label: BoundedString<64>,
            pub(super) description: BoundedString<16_384>,
            pub(super) second: Option<Cell<u64>>,
            pub(super) pair: (Option<Cell<u64>>, Option<Cell<u64>>),
            pub(super) tail_children: BoundedVec<Cell<u64>, 4>,
            pub(super) stamp: u64,
        }

        #[derive(Clone, Copy, Persistent)]
        #[persistent(transparent)]
        pub struct MemoryHandle {
            pub(super) inner: ModuleRef<State>,
        }
    }

    #[derive(Bindings)]
    pub struct Service {
        memory: Memory<v1::State>,
    }

    impl<A: Access> ServiceView<'_, A> {
        pub fn count(&self) -> Result<u64> {
            self.memory.count()
        }

        pub fn child(&self) -> Result<Cell<u64>> {
            self.memory.first()?.ok_or(Error::NotFound)
        }

        pub fn child_value(&self, child: Cell<u64>) -> Result<u64> {
            self.memory.service(&child).get()
        }

        pub fn verify(&self, count: u64, byte: u8, len: usize, description: &str) -> Result<()> {
            assert_eq!(self.memory.count()?, count);
            assert_eq!(self.memory.stamp()?, STAMP);
            assert_eq!(self.memory.label()?.as_str(), "fixed neighbor");
            assert_eq!(self.memory.data()?.as_slice(), vec![byte; len]);
            assert_eq!(self.memory.description()?.as_str(), description);
            // Whole-record decode must observe direct writes just as field getters do.
            let state = self.memory.get()?;
            assert_eq!(state.count, count);
            assert_eq!(state.stamp, STAMP);
            assert_eq!(state.label.as_str(), "fixed neighbor");
            assert_eq!(state.data.as_slice(), vec![byte; len]);
            assert_eq!(state.description.as_str(), description);
            Ok(())
        }
    }

    impl<A: MutAccess> ServiceView<'_, A> {
        pub fn set_count(&self, count: u64) -> Result<()> {
            self.memory.set_count(count)
        }

        pub fn replace_data(&self, byte: u8, len: usize) -> Result<()> {
            self.memory.set_data(BoundedBytes::new(vec![byte; len])?)
        }

        pub fn replace_description(&self, text: &str) -> Result<()> {
            self.memory.set_description(BoundedString::new(text)?)
        }

        pub fn drop_first(&self) -> Result<()> {
            self.memory.set_first(None)
        }

        pub fn set_first(&self, child: Cell<u64>) -> Result<()> {
            self.memory.set_first(Some(child))
        }

        pub fn move_second_to_first(&self) -> Result<()> {
            let child = self.memory.second()?;
            self.memory.set_second(None)?;
            self.memory.set_first(child)
        }

        pub fn clear_tail_children(&self) -> Result<()> {
            self.memory.set_tail_children(BoundedVec::default())
        }

        pub fn set_pair(&self, pair: (Option<Cell<u64>>, Option<Cell<u64>>)) -> Result<()> {
            self.memory.set_pair(pair)
        }

        pub fn reclaim(&self) -> Result<usize> {
            self.memory.reclaim(128)
        }
    }

    pub fn new(tx: &mut impl StoreWrite, placement: Storage) -> Result<v1::MemoryHandle> {
        Ok(v1::MemoryHandle {
            inner: ModuleRef::new_in(tx, placement, |tx| {
                let child = Cell::new(tx, 41u64)?;
                Ok(v1::State {
                    count: 7,
                    data: BoundedBytes::new(vec![3; INITIAL_BYTES])?,
                    first: Some(child),
                    label: BoundedString::new("fixed neighbor")?,
                    description: BoundedString::new("unchanged dynamic neighbor")?,
                    second: Some(child),
                    pair: (None, None),
                    tail_children: BoundedVec::new(vec![child])?,
                    stamp: STAMP,
                })
            })?,
        })
    }
}

mod root {
    use super::*;

    pub mod v1 {
        use super::*;

        #[derive(Persistent, MemoryContract)]
        pub struct State {
            pub(super) mixed: mixed::v1::MemoryHandle,
        }
    }

    #[derive(Bindings)]
    pub struct Services {
        pub first: Rc<mixed::Service>,
        pub alias: Rc<mixed::Service>,
    }

    pub fn bind(_: Module<v1::State>, saved: &v1::State) -> Result<Services> {
        let first = Rc::new(mixed::Service::bind(saved.mixed));
        Ok(Services {
            alias: first.clone(),
            first,
        })
    }

    pub fn new(tx: &mut impl StoreWrite, placement: Storage) -> Result<v1::State> {
        Ok(v1::State {
            mixed: mixed::new(tx, placement)?,
        })
    }
}

type Backing = HybridMemory<CountMemory, CountMemory>;

fn setup(
    placement: Storage,
) -> Result<(
    Store<Backing>,
    Actor<root::v1::State, root::Services>,
    Rc<Traffic>,
)> {
    assert!(<mixed::v1::State as Codec>::OBJECT_SIZE.is_none());
    let retained = CountMemory::new(true);
    let stable = CountMemory::new(false);
    let traffic = match placement {
        Storage::Retained => retained.traffic.clone(),
        Storage::Stable => stable.traffic.clone(),
    };
    let mut store = Store::format(HybridMemory::new(retained, stable))?;
    let root = Module::create(&mut store, |tx| root::new(tx, placement))?;
    let actor = Actor::bind(&store, root, root::bind)?;
    Ok((store, actor, traffic))
}

#[test]
fn scalar_access_does_not_fetch_or_rewrite_an_eight_kib_neighbor() -> Result<()> {
    for placement in [Storage::Retained, Storage::Stable] {
        let (mut store, actor, traffic) = setup(placement)?;
        traffic.reset();
        assert_eq!(actor.read(&store, |app| app.first().count())?, 7);
        assert!(
            traffic.reads.get() < 4096,
            "scalar read fetched {} bytes from {placement:?}",
            traffic.reads.get()
        );

        traffic.reset();
        actor.update(&mut store, |app| {
            app.first().set_count(u64::MAX)?;
            assert_eq!(app.alias().count()?, u64::MAX);
            Ok(())
        })?;
        assert!(
            traffic.reads.get() < 4096,
            "scalar setter fetched {} bytes from {placement:?}",
            traffic.reads.get()
        );
        assert!(
            traffic.writes.get() < 2048,
            "scalar setter rewrote {} bytes in {placement:?}",
            traffic.writes.get()
        );
        actor.read(&store, |app| {
            app.alias()
                .verify(u64::MAX, 3, INITIAL_BYTES, "unchanged dynamic neighbor")
        })?;
        store = Store::open(store.into_memory())?;
        actor.read(&store, |app| {
            app.first()
                .verify(u64::MAX, 3, INITIAL_BYTES, "unchanged dynamic neighbor")
        })?;
    }
    Ok(())
}

#[test]
fn growing_and_shrinking_each_tail_preserves_fixed_fields_and_live_aliases() -> Result<()> {
    for placement in [Storage::Retained, Storage::Stable] {
        let (mut store, actor, _) = setup(placement)?;
        actor.update(&mut store, |app| {
            // Admit both aliases before any replacement can move the object.
            app.first()
                .verify(7, 3, INITIAL_BYTES, "unchanged dynamic neighbor")?;
            app.alias()
                .verify(7, 3, INITIAL_BYTES, "unchanged dynamic neighbor")?;
            for (count, byte, len) in [(11, 8, 32_768), (12, 9, 0), (13, 10, 4097), (14, 11, 17)] {
                app.first().set_count(count)?;
                app.alias().replace_data(byte, len)?;
                app.first()
                    .verify(count, byte, len, "unchanged dynamic neighbor")?;
                app.alias().set_count(count + 100)?;
                app.first()
                    .verify(count + 100, byte, len, "unchanged dynamic neighbor")?;
            }
            for description in [
                "x".repeat(16_384),
                String::new(),
                "final description".into(),
            ] {
                app.first().replace_description(&description)?;
                app.alias().verify(114, 11, 17, &description)?;
            }
            Ok(())
        })?;
        store = Store::open(store.into_memory())?;
        actor.read(&store, |app| {
            app.alias().verify(114, 11, 17, "final description")
        })?;
    }
    Ok(())
}

#[test]
fn reference_field_deltas_preserve_duplicate_attachments_and_deferred_moves() -> Result<()> {
    for placement in [Storage::Retained, Storage::Stable] {
        let (mut store, actor, traffic) = setup(placement)?;
        let child = actor.read(&store, |app| app.first().child())?;
        traffic.reset();
        actor.update(&mut store, |app| app.first().drop_first())?;
        assert!(
            traffic.reads.get() < INITIAL_BYTES,
            "reference setter fetched {} bytes from {placement:?}",
            traffic.reads.get()
        );
        assert!(
            traffic.writes.get() < INITIAL_BYTES,
            "reference setter rewrote {} bytes in {placement:?}",
            traffic.writes.get()
        );
        // Other fixed and variable-tail attachments both keep the child alive.
        assert_eq!(
            actor.read(&store, |app| app.alias().child_value(child))?,
            41
        );

        actor.update(&mut store, |app| {
            app.alias().move_second_to_first()?;
            // Replacing a field with the same identity cannot invent an extra pin.
            app.first().set_first(child)?;
            assert_eq!(app.alias().child_value(child)?, 41);
            Ok(())
        })?;
        actor.update(&mut store, |app| app.first().drop_first())?;
        // Both fixed attachments are now gone; the variable tail alone pins it.
        assert_eq!(
            actor.read(&store, |app| app.alias().child_value(child))?,
            41
        );
        actor.update(&mut store, |app| {
            app.first().set_pair((Some(child), Some(child)))
        })?;
        actor.update(&mut store, |app| app.alias().clear_tail_children())?;
        // Multiplicity within one fixed field also matters: reducing two to one
        // attachment cannot release the child's final reference prematurely.
        actor.update(&mut store, |app| app.first().set_pair((Some(child), None)))?;
        assert_eq!(
            actor.read(&store, |app| app.alias().child_value(child))?,
            41
        );
        actor.update(&mut store, |app| app.first().set_pair((None, None)))?;
        actor.update(&mut store, |app| {
            app.first().reclaim()?;
            Ok(())
        })?;
        assert!(matches!(
            actor.read(&store, |app| app.alias().child_value(child)),
            Err(Error::Retired | Error::NotFound | Error::StaleHandle)
        ));
        actor.read(&store, |app| {
            app.first()
                .verify(7, 3, INITIAL_BYTES, "unchanged dynamic neighbor")
        })?;
    }
    Ok(())
}
