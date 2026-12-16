//! Actual lifecycle probe for Minima and Hylix on one exclusive stable provider.
#![cfg_attr(not(target_family = "wasm"), allow(dead_code))]
pub mod api;
mod payloads;
mod records;
mod root;

#[cdk_rsx::update]
fn seed(count: u32) {
    assert!((1..=256).contains(&count));
    seed_both(count);
}

fn seed_both(count: u32) {
    root::with(|app| {
        app.payloads().seed(count)?;
        app.records().seed(count)
    });
}

#[cdk_rsx::update]
fn mutate(salt: u64) {
    assert!((1..=1024).contains(&salt));
    change_both(salt);
}

fn change_both(salt: u64) {
    root::with(|app| {
        app.payloads().rewrite(salt)?;
        app.records().rewrite(salt)
    });
}

#[cdk_rsx::update]
fn trap_after_change() {
    change_both(999);
    cdk_rsx::trap("intentional composed update rollback");
}

#[cdk_rsx::query]
fn snapshot() -> api::Snapshot {
    snapshot_both()
}

#[cdk_rsx::query]
fn obsolete_generations() -> api::ObsoleteGenerations {
    root::read(|app| app.records().obsolete_generations())
}

fn snapshot_both() -> api::Snapshot {
    root::read(|app| {
        Ok(api::Snapshot {
            migration: if cfg!(feature = "v2") { 2 } else { 1 },
            minima: app.payloads().snapshot()?,
            hylix: app.records().snapshot()?,
        })
    })
}

#[cfg(feature = "trap-upgrade")]
fn trap_restoration() -> ! {
    change_both(1001);
    cdk_rsx::trap("intentional composed restoration rollback");
}

#[cfg(feature = "fail-migration")]
fn fail_after_migration() -> cdk_rsx_store::Result<()> {
    // A completed frame flushes real dirty engine bytes after app installation.
    change_both(1001);
    Err(cdk_rsx_store::Error::WrongOwner)
}
