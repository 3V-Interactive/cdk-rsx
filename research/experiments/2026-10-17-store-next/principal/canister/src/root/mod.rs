#[cdk_rsx::root(
    bindings = crate::state::Service,
    bind = |_, saved| Ok(crate::state::Service::bind(saved.state)),
    init = |tx, (stable,): (bool,)| memory::current::new(tx, stable)
)]
pub mod memory;
