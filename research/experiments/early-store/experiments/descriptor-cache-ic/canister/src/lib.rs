//! Test-only descriptor-cache lifecycle fixture, extending the qualified ValueSlot probe.
mod api;
mod probe;
pub mod root;
#[cfg(test)]
mod tests;

#[cdk_rsx::update]
fn populate(seed: u64, fail_after_publication: bool) {
    root::with(|app| app.probe().populate(seed));
    if fail_after_publication {
        cdk_rsx::trap("intentional ValueSlot publication rollback");
    }
}

#[cdk_rsx::update]
fn detach_one() {
    root::with(|app| app.probe().detach_one());
}

#[cdk_rsx::update]
fn move_last() {
    root::with(|app| app.probe().move_last());
}

#[cdk_rsx::update]
fn set_scalar(value: u64) {
    root::with(|app| app.probe().set_scalar(value));
}

#[cdk_rsx::update]
fn drop_all() {
    root::with(|app| app.probe().drop_all());
}

#[cdk_rsx::update]
fn audit() -> (u64, u64) {
    root::with(|app| app.probe().audit())
}

#[cdk_rsx::query]
fn stale_copies_reject() -> (bool, bool) {
    root::read(|app| app.probe().stale_copies_reject())
}

#[cdk_rsx::update]
fn discard_batch(count: u32) {
    root::with(|app| app.probe().discard_batch(count));
}

#[cdk_rsx::update]
fn reclaim(budget: u32) -> (u64, bool) {
    let progress = root::reclaim(budget as usize);
    (progress.work_units as u64, progress.pending)
}

#[cdk_rsx::query]
fn snapshot() -> api::Snapshot {
    root::read(|app| app.probe().snapshot())
}

#[cdk_rsx::query]
fn layout() -> (u64, u64, u64, bool, bool, bool) {
    probe::layout()
}

#[cdk_rsx::query]
fn binary_revision() -> u32 {
    if cfg!(feature = "replacement-binary") {
        2
    } else {
        1
    }
}

#[cdk_rsx::update]
fn cache_prepare() -> Vec<u64> {
    root::with(|app| app.probe().cache_prepare())
}
#[cdk_rsx::update]
fn cache_touch(index: u32) -> Vec<u64> {
    root::with(|app| app.probe().cache_touch(index))
}
#[cdk_rsx::update]
fn cache_replace_root(index: u32, value: u64, fail_after_publication: bool) -> Vec<u64> {
    let result = root::with(|app| app.probe().cache_replace_root(index, value));
    if fail_after_publication {
        cdk_rsx::trap("intentional warm descriptor rollback");
    }
    result
}
#[cdk_rsx::update]
fn cache_retire(index: u32) {
    root::with(|app| app.probe().cache_retire(index));
}
#[cdk_rsx::update]
fn cache_reuse(index: u32, value: u64) -> Vec<u64> {
    root::with(|app| app.probe().cache_reuse(index, value))
}
#[cdk_rsx::update]
fn cache_old_rejects() -> bool {
    root::with(|app| app.probe().cache_old_rejects())
}
