use crate::app::catalog::Catalog;
use cdk_rsx_store::binding::Actor;
use cdk_rsx_store::module::{Module, initialize_actor};
use cdk_rsx_store::{Bindings, Memory as Backend, Result, Storage, Store};
pub mod memory;
use memory::current as Mem;
#[derive(Bindings)]
pub struct Root {
    pub catalog: Catalog,
}
fn bind(_: Module<Mem::Memory>, saved: &Mem::Memory) -> Result<Root> {
    Ok(Root {
        catalog: Catalog::bind(saved.catalog),
    })
}
pub fn create<M: Backend>(
    store: &mut Store<M>,
    storage: Storage,
) -> Result<Actor<Mem::Memory, Root>> {
    let root = initialize_actor(store, |write| Mem::new(write, storage))?;
    Actor::bind(store, root, bind)
}
pub fn open<M: Backend>(store: &Store<M>) -> Result<Actor<Mem::Memory, Root>> {
    Actor::bind(store, Module::open(store)?, bind)
}
