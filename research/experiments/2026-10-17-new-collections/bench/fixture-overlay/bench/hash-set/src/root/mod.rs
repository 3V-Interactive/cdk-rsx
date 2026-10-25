//! Persistent attachment and startup wiring only.
#[cdk_rsx::root(bindings = crate::service::Bench, bind = |_, saved| Ok(crate::service::Bench::bind(saved.bench)), init = |tx, (size,): (u64,)| memory::current::new(tx, size))]
pub mod memory;
