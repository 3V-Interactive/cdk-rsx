//! Root owns attachment and startup wiring, with no probe operations.
#[cdk_rsx::root(
    bindings = crate::catalog::Catalog,
    bind = |_, saved| Ok(crate::catalog::Catalog::bind(saved.catalog)),
)]
pub mod memory;
