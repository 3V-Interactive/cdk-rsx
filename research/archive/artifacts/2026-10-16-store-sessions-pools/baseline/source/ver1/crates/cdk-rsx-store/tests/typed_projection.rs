//! Black-box qualification of generated object fields through ordinary services.
#![cfg(feature = "derive")]
use cdk_rsx_store::binding::{Actor, Memory};
use cdk_rsx_store::codec::{BoundedBytes, BoundedString};
use cdk_rsx_store::collections::cell::Cell;
use cdk_rsx_store::module::{Module, ModuleRef};
use cdk_rsx_store::{
    Bindings, Codec, Error, HybridMemory, Memory as BackendMemory, MemoryContract, Persistent,
    Result, Storage, Store, VecMemory,
};
use std::{cell::Cell as Counter, rc::Rc};

#[derive(Default)]
struct Traffic {
    read_bytes: Counter<usize>,
    write_bytes: Counter<usize>,
}
impl Traffic {
    fn reset(&self) {
        self.read_bytes.set(0);
        self.write_bytes.set(0);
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
            .read_bytes
            .set(self.traffic.read_bytes.get() + bytes.len());
        self.inner.read(offset, bytes)
    }
    fn write(&mut self, offset: u64, bytes: &[u8]) -> Result<()> {
        self.traffic
            .write_bytes
            .set(self.traffic.write_bytes.get() + bytes.len());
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
            self.traffic
                .read_bytes
                .set(self.traffic.read_bytes.get() + len);
            self.inner.with_bytes(offset, len, scratch, f)
        } else {
            scratch.resize(len, 0);
            self.read(offset, scratch)?;
            f(scratch)
        }
    }
}
mod fixed {
    use super::*;
    pub mod v1 {
        use super::*;
        #[derive(Persistent, MemoryContract)]
        pub struct State {
            pub(super) count: u64,
            pub(super) stamp: u64,
            pub(super) label: BoundedString<64>,
            pub(super) padding: [u64; 1024],
            pub(super) first: Option<Cell<u64>>,
            pub(super) second: Option<Cell<u64>>,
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
    impl<A: cdk_rsx_store::binding::Access> ServiceView<'_, A> {
        pub fn count(&self) -> Result<u64> {
            self.memory.count()
        }
        pub fn verify(&self, count: u64, label: &str) -> Result<()> {
            assert_eq!(self.memory.count()?, count);
            assert_eq!(self.memory.stamp()?, 0x1234_5678_9abc_def0);
            assert_eq!(self.memory.label()?.as_str(), label);
            assert_eq!(self.memory.padding()?, [0xfedc_ba98_7654_3210; 1024]);
            Ok(())
        }
        pub fn referenced(&self) -> Result<Option<Cell<u64>>> {
            self.memory.first()
        }
        pub fn verify_references(&self, expected: Cell<u64>) -> Result<()> {
            for handle in [self.memory.first()?, self.memory.second()?] {
                let cell = handle.expect("both untouched reference fields remain attached");
                assert_eq!(cell.resource(), expected.resource());
                assert_eq!(self.memory.service(&cell).get()?, 41);
            }
            Ok(())
        }
    }
    impl<A: cdk_rsx_store::binding::MutAccess> ServiceView<'_, A> {
        pub fn set_count(&self, value: u64) -> Result<()> {
            self.memory.set_count(value)
        }
        pub fn set_label(&self, value: &str) -> Result<()> {
            self.memory.set_label(BoundedString::new(value)?)
        }
        pub fn drop_first(&self) -> Result<()> {
            self.memory.set_first(None)
        }
        pub fn move_second_to_first(&self) -> Result<()> {
            let child = self.memory.second()?;
            self.memory.set_second(None)?;
            self.memory.set_first(child)
        }
        pub fn child_value(&self, cell: Cell<u64>) -> Result<u64> {
            self.memory.service(&cell).get()
        }
        pub fn reclaim(&self) -> Result<usize> {
            self.memory.reclaim(128)
        }
    }
    pub fn new(
        tx: &mut impl cdk_rsx_store::StoreWrite,
        storage: Storage,
    ) -> Result<v1::MemoryHandle> {
        Ok(v1::MemoryHandle {
            inner: ModuleRef::new_in(tx, storage, |tx| {
                let child = Cell::new(tx, 41u64)?;
                Ok(v1::State {
                    count: 7,
                    stamp: 0x1234_5678_9abc_def0,
                    label: BoundedString::new("short")?,
                    padding: [0xfedc_ba98_7654_3210; 1024],
                    first: Some(child),
                    second: Some(child),
                })
            })?,
        })
    }
}
mod dynamic {
    use super::*;
    pub mod v1 {
        use super::*;
        #[derive(Persistent, MemoryContract)]
        pub struct State {
            pub(super) count: u64,
            pub(super) data: BoundedBytes<32_768>,
            pub(super) label: BoundedString<64>,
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
    impl<A: cdk_rsx_store::binding::Access> ServiceView<'_, A> {
        pub fn verify(&self, count: u64, len: usize) -> Result<()> {
            assert_eq!(self.memory.count()?, count);
            let bytes = self.memory.data()?;
            assert_eq!(bytes.as_slice(), vec![count as u8; len]);
            assert_eq!(self.memory.label()?.as_str(), "dynamic neighbor");
            Ok(())
        }
    }
    impl<A: cdk_rsx_store::binding::MutAccess> ServiceView<'_, A> {
        pub fn resize(&self, count: u64, len: usize) -> Result<()> {
            self.memory.edit(|state| {
                state.count = count;
                state.data = BoundedBytes::new(vec![count as u8; len])?;
                Ok(())
            })
        }
    }
    pub fn new(
        tx: &mut impl cdk_rsx_store::StoreWrite,
        storage: Storage,
    ) -> Result<v1::MemoryHandle> {
        Ok(v1::MemoryHandle {
            inner: ModuleRef::new_in(tx, storage, |_| {
                Ok(v1::State {
                    count: 3,
                    data: BoundedBytes::new(vec![3])?,
                    label: BoundedString::new("dynamic neighbor")?,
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
            pub(super) child: fixed::v1::MemoryHandle,
            pub(super) dynamic: dynamic::v1::MemoryHandle,
        }
    }
    #[derive(Bindings)]
    pub struct Services {
        pub one: Rc<fixed::Service>,
        pub two: Rc<fixed::Service>,
        pub dynamic_one: Rc<dynamic::Service>,
        pub dynamic_two: Rc<dynamic::Service>,
    }
    pub fn bind(_: Module<v1::State>, saved: &v1::State) -> Result<Services> {
        let one = Rc::new(fixed::Service::bind(saved.child));
        let dynamic_one = Rc::new(dynamic::Service::bind(saved.dynamic));
        Ok(Services {
            two: one.clone(),
            one,
            dynamic_two: dynamic_one.clone(),
            dynamic_one,
        })
    }
    pub fn new(tx: &mut impl cdk_rsx_store::StoreWrite, storage: Storage) -> Result<v1::State> {
        Ok(v1::State {
            child: fixed::new(tx, storage)?,
            dynamic: dynamic::new(tx, storage)?,
        })
    }
}
type Backing = HybridMemory<CountMemory, CountMemory>;
fn setup(
    storage: Storage,
) -> Result<(
    Store<Backing>,
    Actor<root::v1::State, root::Services>,
    Rc<Traffic>,
)> {
    assert!(<fixed::v1::State as Codec>::OBJECT_SIZE.is_some());
    assert!(<dynamic::v1::State as Codec>::OBJECT_SIZE.is_none());
    let retained = CountMemory::new(true);
    let stable = CountMemory::new(false);
    let traffic = match storage {
        Storage::Retained => retained.traffic.clone(),
        Storage::Stable => stable.traffic.clone(),
    };
    let mut store = Store::format(HybridMemory::new(retained, stable))?;
    let root = Module::create(&mut store, |tx| root::new(tx, storage))?;
    let actor = Actor::bind(&store, root, root::bind)?;
    Ok((store, actor, traffic))
}

#[test]
fn fixed_fields_are_bounded_and_neighboring_state_survives() -> Result<()> {
    for placement in [Storage::Retained, Storage::Stable] {
        let (mut store, actor, traffic) = setup(placement)?;
        let referenced = actor.read(&store, |app| Ok(app.one().referenced()?.unwrap()))?;
        traffic.reset();
        assert_eq!(actor.read(&store, |app| app.one().count())?, 7);
        assert!(
            traffic.read_bytes.get() < 2048,
            "fixed read fetched {} bytes from {placement:?}",
            traffic.read_bytes.get()
        );
        traffic.reset();
        actor.update(&mut store, |app| {
            app.one().set_count(u64::MAX)?;
            assert_eq!(app.two().count()?, u64::MAX);
            Ok(())
        })?;
        assert!(
            traffic.read_bytes.get() < 4096,
            "fixed setter decoded {} bytes from {placement:?}",
            traffic.read_bytes.get()
        );
        assert!(
            traffic.write_bytes.get() < 2048,
            "fixed write rewrote {} bytes in {placement:?}",
            traffic.write_bytes.get()
        );
        actor.read(&store, |app| {
            app.two().verify(u64::MAX, "short")?;
            app.two().verify_references(referenced)
        })?;
        for label in ["x".repeat(64), String::new(), "again".into()] {
            actor.update(&mut store, |app| {
                app.one().set_label(&label)?;
                app.two().verify(u64::MAX, &label)
            })?;
        }
        store = Store::open(store.into_memory())?;
        actor.read(&store, |app| {
            app.one().verify(u64::MAX, "again")?;
            app.one().verify_references(referenced)
        })?;
    }
    Ok(())
}

#[test]
fn field_replacement_counts_aliases_and_move_does_not_retire_child() -> Result<()> {
    for placement in [Storage::Retained, Storage::Stable] {
        let (mut store, actor, _) = setup(placement)?;
        let child = actor.read(&store, |app| Ok(app.one().referenced()?.unwrap()))?;
        actor.update(&mut store, |app| {
            app.one().drop_first()?;
            assert_eq!(app.two().child_value(child)?, 41);
            Ok(())
        })?;
        actor.update(&mut store, |app| {
            app.two().move_second_to_first()?;
            assert_eq!(app.one().child_value(child)?, 41);
            Ok(())
        })?;
        actor.update(&mut store, |app| app.one().drop_first())?;
        actor.update(&mut store, |app| {
            app.one().reclaim()?;
            Ok(())
        })?;
        assert!(matches!(
            actor.update(&mut store, |app| app.two().child_value(child)),
            Err(Error::Retired | Error::NotFound | Error::StaleHandle)
        ));
        actor.read(&store, |app| app.one().verify(7, "short"))?;
    }
    Ok(())
}

#[test]
fn variable_fallback_growth_refreshes_aliases_in_one_frame_and_after_reopen() -> Result<()> {
    for placement in [Storage::Retained, Storage::Stable] {
        let (mut store, actor, _) = setup(placement)?;
        actor.update(&mut store, |app| {
            // Warm both views before the body changes size and may relocate.
            app.dynamic_one().verify(3, 1)?;
            app.dynamic_two().verify(3, 1)?;
            for (count, len) in [(11, 32_768), (12, 0), (13, 4097), (14, 17)] {
                app.dynamic_one().resize(count, len)?;
                app.dynamic_two().verify(count, len)?;
                app.dynamic_one().verify(count, len)?;
                app.one().verify(7, "short")?;
            }
            Ok(())
        })?;
        store = Store::open(store.into_memory())?;
        actor.read(&store, |app| app.dynamic_two().verify(14, 17))?;
    }
    Ok(())
}
