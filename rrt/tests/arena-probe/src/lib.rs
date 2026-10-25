//! Real nested-root version/allocator/lifecycle fixture. This is separate from
//! the ordinary Fourcans workload; no diagnostic method changes its work.
#![cfg_attr(not(target_family = "wasm"), allow(dead_code))]
#[cfg(target_family = "wasm")]
mod admission;
pub mod branch;
mod business;
pub mod leaf;
pub mod root;
mod runtime;


fn initialize((seed,): (u64,)) -> cdk_rsx_store::Result<()> {
    #[cfg(target_family = "wasm")]
    let store = cdk_rsx_store::Store::initialize()?;
    #[cfg(not(target_family = "wasm"))]
    let store = cdk_rsx_store::Store::default();
    runtime::install(root::install(&store, seed)?)?;
    #[cfg(target_family = "wasm")]
    admission::publish_target();
    Ok(())
}
fn restore() -> cdk_rsx_store::Result<()> {
    #[cfg(target_family = "wasm")]
    {
        // SAFETY: the canonical typed-root admission hook validated the entire
        // compiler/allocator/directory/source-module catalog before startup.
        let store = unsafe { cdk_rsx_store::Store::reopen() }?;
        runtime::install(root::restore(&store)?)?;
        admission::publish_target();
        Ok(())
    }
    #[cfg(not(target_family = "wasm"))]
    {
        Err(cdk_rsx_store::Error::NotInstalled)
    }
}
fn check() -> cdk_rsx_store::Result<()> {
    cdk_rsx_store::assert_quiescent();
    Ok(())
}
fn checked<T>(result: cdk_rsx_store::Result<T>) -> T {
    result.unwrap_or_else(|error| cdk_rsx::trap(format!("module probe: {error:?}")))
}
#[cdk_rsx::query]
fn state() -> root::Snapshot {
    checked(runtime::with(root::state))
}
#[cdk_rsx::update]
fn append(count: u32, seed: u64) -> root::Snapshot {
    checked(runtime::with(|actor| root::append(actor, count, seed)))
}
#[cdk_rsx::update]
fn tree_probe() -> root::TreeProbe {
    checked(runtime::with(root::tree_probe))
}
#[cdk_rsx::update]
fn set_upgrade_failure(value: bool) {
    checked(runtime::with(|actor| root::set_fail(actor, value)));
}
#[cdk_rsx::update]
fn trap_after_append(count: u32, seed: u64) {
    let _ = checked(runtime::with(|actor| root::append(actor, count, seed)));
    cdk_rsx::trap("intentional retained allocator rollback");
}
