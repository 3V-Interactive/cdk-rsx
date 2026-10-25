#[cdk_rsx::root(
    bindings = crate::sequences::Service,
    bind = |_, saved| Ok(crate::sequences::Service::bind(saved.sequences)),
    init = |tx, (stable, capacity): (bool, u64)| memory::current::new(tx, stable, capacity)
)]
pub mod memory;
