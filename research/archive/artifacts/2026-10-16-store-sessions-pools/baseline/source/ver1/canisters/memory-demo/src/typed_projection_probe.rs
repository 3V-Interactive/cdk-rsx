//! Actual-IC qualification of generated module fields and short scoped services.
//! This probe is separate from the application roots and business endpoints.
use super::{Backing, checked, fail, reply, store};
use cdk_rsx_store::binding::{Access, Actor, Memory, MutAccess};
use cdk_rsx_store::codec::{BoundedBytes, BoundedString};
use cdk_rsx_store::collections::{cell::Cell, sequence::Deque};
use cdk_rsx_store::module::{Module, ModuleRef};
use cdk_rsx_store::{
    Bindings, Memory as BackendMemory, MemoryContract, Persistent, Result, Storage, Store,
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
        pub fn snapshot(&self) -> Result<[u64; 5]> {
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
            Ok([
                count,
                title.as_str().len() as u64,
                bytes.as_slice().len() as u64,
                self.memory.queue()?.len()?,
                self.memory.queue()?.get(0)?.unwrap_or(0),
            ])
        }
    }
    impl<A: MutAccess> ServiceView<'_, A> {
        pub fn mutate(&self) -> Result<()> {
            self.memory.set_count(self.memory.count()? + 10)?;
            self.memory
                .set_title(BoundedString::new("changed typed field")?)?;
            self.memory
                .bytes()?
                .set(BoundedBytes::new(vec![31; 32768])?)?;
            self.memory.queue()?.push_back(808)?;
            Ok(())
        }
    }
    pub fn new(tx: &mut impl StoreWrite, storage: Storage, count: u64) -> Result<v1::MemoryHandle> {
        Ok(v1::MemoryHandle {
            inner: ModuleRef::new_in(tx, storage, |tx| {
                Ok(v1::State {
                    count,
                    sentinel: 0xabab_cdcd_efef_0123,
                    title: BoundedString::new("initial")?,
                    bytes: Cell::new(tx, BoundedBytes::new(vec![31])?)?,
                    queue: Deque::new(tx)?,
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
    checked(actor.update(&mut k, |app| {
        app.retained().mutate()?;
        app.stable().mutate()?;
        assert_eq!(app.retained().snapshot()?, [15, 19, 32768, 1, 808]);
        assert_eq!(app.stable().snapshot()?, [16, 19, 32768, 1, 808]);
        Ok(())
    }));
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
