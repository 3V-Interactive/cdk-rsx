
mod child {
    pub mod v1 {
        #[derive(cdk_rsx_store::Persistent, cdk_rsx_store::MemoryContract)]
        pub(super) struct Memory { pub(super) count: u64 }
        #[derive(Clone, Copy, cdk_rsx_store::Persistent)]
        #[persistent(transparent)]
        pub struct MemoryHandle { pub(super) inner: cdk_rsx_store::module::ModuleRef<Memory> }
        pub fn new(tx: &mut impl cdk_rsx_store::StoreWrite) -> cdk_rsx_store::Result<MemoryHandle> {
            Ok(MemoryHandle { inner: cdk_rsx_store::module::ModuleRef::new(tx, |_| Ok(Memory {count: 0}))? })
        }
    }
    #[derive(cdk_rsx_store::Bindings)]
    pub struct Service {
        memory: cdk_rsx_store::binding::Memory<v1::Memory>,
    }
    impl<A: cdk_rsx_store::binding::Access> ServiceView<'_, A> {
        pub fn count(&self) -> cdk_rsx_store::Result<u64> { self.memory.count() }
    }
    impl<A: cdk_rsx_store::binding::MutAccess> ServiceView<'_, A> {
        pub fn increment(&self) -> cdk_rsx_store::Result<()> {
            self.memory.edit(|m| { m.count += 1; Ok(()) })
        }
    }
}

use cdk_rsx_store::{Store, VecMemory};
use cdk_rsx_store::module::Module;
use cdk_rsx_store::binding::Actor;
mod v1 {
    #[derive(cdk_rsx_store::Persistent, cdk_rsx_store::MemoryContract)]
    pub struct Memory { pub child: super::child::v1::MemoryHandle }
}
fn main() {
    let mut store = Store::format(VecMemory::new()).unwrap();
    let root = Module::create(&mut store, |tx| Ok(v1::Memory { child: child::v1::new(tx)? })).unwrap();
    let actor = Actor::bind(&store, root, |_, m| Ok(child::Service::bind(m.child))).unwrap();
actor.update(&mut store, |v|v.increment()).unwrap(); assert_eq!(actor.read(&store, |v|v.count()).unwrap(),1);}
