//! Persistent attachment and startup wiring only.
#[cdk_rsx::root(bindings = crate::service::Bench, bind = |_, saved| Ok(crate::service::Bench::bind(saved.bench)), init = |tx, (size,): (u64,)| memory::current::new(tx, size))]
pub mod memory;

pub fn bind<M: cdk_rsx_store::Memory>(store: &cdk_rsx_store::Store<M>, root: cdk_rsx_store::module::Module<memory::current::Memory>) -> cdk_rsx_store::Result<cdk_rsx_store::binding::Actor<memory::current::Memory, crate::service::Bench>> { cdk_rsx_store::binding::Actor::bind(store, root, |_, saved| Ok(crate::service::Bench::bind(saved.bench))) }
pub fn diagnostics<M: cdk_rsx_store::Memory>(store: &cdk_rsx_store::Store<M>, root: &cdk_rsx_store::module::Module<memory::current::Memory>) -> cdk_rsx_store::Result<serde_json::Value> { root.read(store, |tx, saved| crate::service::diagnostics(tx, saved.bench)) }
