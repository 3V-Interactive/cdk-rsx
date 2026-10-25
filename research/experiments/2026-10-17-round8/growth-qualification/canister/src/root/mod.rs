//! Persistent attachment and startup wiring only.
#[cdk_rsx::root(bindings = crate::probe::Probe, bind = |_, saved| Ok(crate::probe::Probe::bind(saved.probe)), init = |tx, (args,): (crate::api::InitArgs,)| memory::current::new(tx, args.expected_len))]
pub mod memory;
