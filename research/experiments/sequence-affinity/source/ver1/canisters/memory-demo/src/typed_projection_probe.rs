//! Actual-IC qualification of generated module fields and short scoped services.
//! This probe is separate from the application roots and business endpoints.
use super::{Backing, checked, fail, reply, store};
use cdk_rsx_store::binding::{Access, Actor, Memory, MutAccess};
use cdk_rsx_store::codec::{BoundedBytes, BoundedString};
use cdk_rsx_store::collections::{cell::Cell, sequence::Deque};
use cdk_rsx_store::module::{Module, ModuleRef};
use cdk_rsx_store::{
    Bindings, Error, Memory as BackendMemory, MemoryContract, Persistent, Result, Storage, Store,
    StoreWrite,
};

mod fields {
    use super::*;
    pub mod v1 {
        use super::*;
        #[derive(Persistent, MemoryContract)]
        pub struct State {
            pub(super) count: u64,
            pub(super) sentinel: u64,
            pub(super) title: BoundedString<64>,
            pub(super) bytes: Cell<BoundedBytes<32768>>,
            pub(super) queue: Deque<u64>,
            pub(super) inline_bytes: BoundedBytes<32768>,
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
    impl<A: Access> ServiceView<'_, A> {
        pub fn snapshot(&self) -> Result<[u64; 10]> {
            assert_eq!(self.memory.sentinel()?, 0xabab_cdcd_efef_0123);
            let bytes = self.memory.bytes()?.get()?;
            assert!(bytes.as_slice().iter().all(|b| *b == 31));
            let count = self.memory.count()?;
            let title = self.memory.title()?;
            assert_eq!(
                title.as_str(),
                if count < 10 {
                    "initial"
                } else {
                    "changed typed field"
                }
            );
            let inline = self.memory.inline_bytes()?;
            let phase = count / 10;
            let inline_len = if phase == 0 { 1 } else { 17 };
            assert_eq!(inline.as_slice(), vec![31; inline_len]);
            let first = self.memory.first()?.expect("first child attachment");
            let second = self.memory.second()?.expect("second child attachment");
            assert_eq!(first.resource(), second.resource());
            let child_value = self.memory.service(&first).get()?;
            assert_eq!(child_value, 41 + phase);
            let queue = self.memory.queue()?;
            assert_eq!(queue.len()?, 768);
            for index in 0..768 {
                assert_eq!(queue.get(index)?, Some(phase * 512 + index));
            }
            Ok([
                count,
                title.as_str().len() as u64,
                bytes.as_slice().len() as u64,
                self.memory.queue()?.len()?,
                self.memory.queue()?.get(0)?.unwrap_or(0),
                inline.as_slice().len() as u64,
                inline.as_slice().iter().map(|b| *b as u64).sum(),
                child_value,
                self.memory.service(&second).get()?,
                queue.get(767)?.unwrap(),
            ])
        }
        pub fn child_value(&self, child: Cell<u64>) -> Result<u64> {
            self.memory.service(&child).get()
        }
    }
    impl<A: MutAccess> ServiceView<'_, A> {
        pub fn mutate(&self) -> Result<Cell<u64>> {
            let old_count = self.memory.count()?;
            let prior_inline = self.memory.inline_bytes()?;
            self.memory.set_count(old_count + 10)?;
            assert_eq!(
                self.memory.inline_bytes()?.as_slice(),
                prior_inline.as_slice()
            );
            self.memory
                .set_title(BoundedString::new("changed typed field")?)?;
            for len in [32768, 0, 4097, 17] {
                self.memory
                    .set_inline_bytes(BoundedBytes::new(vec![31; len])?)?;
                assert_eq!(self.memory.inline_bytes()?.as_slice(), vec![31; len]);
                self.memory.set_count(old_count + 11)?;
                assert_eq!(self.memory.inline_bytes()?.as_slice(), vec![31; len]);
                self.memory.set_count(old_count + 10)?;
                assert_eq!(self.memory.count()?, old_count + 10);
                assert_eq!(self.memory.sentinel()?, 0xabab_cdcd_efef_0123);
            }
            self.memory
                .bytes()?
                .set(BoundedBytes::new(vec![31; 32768])?)?;
            let queue = self.memory.queue()?;
            let phase = old_count / 10;
            // Free and reuse enough chunks to cross a pool slab boundary.
            for index in 0..512 {
                assert_eq!(queue.pop_front()?, Some(phase * 512 + index));
            }
            for index in 768..1280 {
                queue.push_back(phase * 512 + index)?;
            }
            let old = self.memory.first()?.expect("first child attachment");
            let old_value = self.memory.service(&old).get()?;
            let next = self.memory.create(|tx| Cell::new(tx, old_value + 1))?;
            self.memory.set_first(Some(next))?;
            assert_eq!(self.memory.service(&old).get()?, old_value);
            // The last old attachment may move inside the shared scope.
            self.memory.set_second(None)?;
            self.memory.set_first(Some(old))?;
            self.memory.set_second(Some(next))?;
            assert_eq!(self.memory.service(&old).get()?, old_value);
            self.memory.set_first(Some(next))?;
            Ok(old)
        }
    }
    pub fn new(tx: &mut impl StoreWrite, storage: Storage, count: u64) -> Result<v1::MemoryHandle> {
        Ok(v1::MemoryHandle {
            inner: ModuleRef::new_in(tx, storage, |tx| {
                let child = Cell::new(tx, 41u64)?;
                let queue = Deque::new(tx)?;
                for value in 0..768 {
                    queue.push_back(tx, value)?;
                }
                Ok(v1::State {
                    count,
                    sentinel: 0xabab_cdcd_efef_0123,
                    title: BoundedString::new("initial")?,
                    bytes: Cell::new(tx, BoundedBytes::new(vec![31])?)?,
                    queue,
                    inline_bytes: BoundedBytes::new(vec![31])?,
                    first: Some(child),
                    second: Some(child),
                })
            })?,
        })
    }
}
mod v1 {
    use super::*;
    #[derive(Persistent, MemoryContract)]
    pub(super) struct Root {
        pub retained: fields::v1::MemoryHandle,
        pub stable: fields::v1::MemoryHandle,
    }
}
#[derive(Bindings)]
struct Services {
    retained: fields::Service,
    stable: fields::Service,
}
const NAME: &str = "typed-projection";
fn bind(k: &Store<Backing>) -> Result<Actor<v1::Root, Services>> {
    Actor::bind(k, Module::open_named(k, NAME)?, |_, saved| {
        Ok(Services {
            retained: fields::Service::bind(saved.retained),
            stable: fields::Service::bind(saved.stable),
        })
    })
}
fn snapshot(k: &Store<Backing>) -> Result<Vec<u8>> {
    let actor = bind(k)?;
    let values = actor.read(k, |app| {
        Ok((app.retained().snapshot()?, app.stable().snapshot()?))
    })?;
    let words = [
        values.0.as_slice(),
        values.1.as_slice(),
        &[k.memory().retained().len(), k.memory().stable().len()],
    ]
    .concat();
    Ok(words.iter().flat_map(|n| n.to_le_bytes()).collect())
}
#[unsafe(export_name = "canister_update typed_fields_init")]
pub extern "C" fn initialize() {
    let mut k = store();
    checked(Module::create_named(&mut k, NAME, |tx| {
        Ok(v1::Root {
            retained: fields::new(tx, Storage::Retained, 5)?,
            stable: fields::new(tx, Storage::Stable, 6)?,
        })
    }));
    reply(&checked(snapshot(&k)));
}
#[unsafe(export_name = "canister_query typed_fields_snapshot")]
pub extern "C" fn inspect() {
    reply(&checked(snapshot(&store())));
}
fn mutate() -> Vec<u8> {
    let mut k = store();
    let actor = checked(bind(&k));
    let old = checked(actor.update(&mut k, |app| {
        let old = (app.retained().mutate()?, app.stable().mutate()?);
        app.retained().snapshot()?;
        app.stable().snapshot()?;
        Ok(old)
    }));
    for stale in [old.0, old.1] {
        assert!(matches!(
            actor.read(&k, |app| app.retained().child_value(stale)),
            Err(Error::Retired | Error::NotFound | Error::StaleHandle)
        ));
    }
    checked(snapshot(&k))
}
#[unsafe(export_name = "canister_update typed_fields_write")]
pub extern "C" fn write() {
    reply(&mutate());
}
#[unsafe(export_name = "canister_update typed_fields_trap")]
pub extern "C" fn trap() {
    let _ = mutate();
    fail("intentional generated field IC trap");
}
