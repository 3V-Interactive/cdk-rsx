//! Diagnostic boundaries for the existing start entrypoint. No work is skipped.

use std::cell::Cell;

#[derive(Clone, Copy, Default, cdk_rsx::WireType, serde::Deserialize, serde::Serialize)]
pub struct Phases {
    pub count: u64,
    pub prefix: u64,
    pub argument_copy: u64,
    pub decode_and_argument_drop: u64,
    pub body_and_inline_work: u64,
    pub reply_and_result_drop: u64,
    pub executor_teardown: u64,
    pub through_teardown: u64,
}
thread_local! { static TOTALS:Cell<Phases>=Cell::new(Phases::default()); }
pub fn snapshot() -> Phases {
    TOTALS.with(Cell::get)
}
#[cfg(target_family = "wasm")]
fn record(p: [u64; 6]) {
    TOTALS.with(|cell| {
        let mut t = cell.get();
        t.count += 1;
        t.prefix += p[0];
        t.argument_copy += p[1] - p[0];
        t.decode_and_argument_drop += p[2] - p[1];
        t.body_and_inline_work += p[3] - p[2];
        t.reply_and_result_drop += p[4] - p[3];
        t.executor_teardown += p[5] - p[4];
        t.through_teardown += p[5];
        cell.set(t);
    });
}

/// This is the source synchronous update wrapper with Counter0 boundaries added.
/// The unchanged whole-entry observer also covers the final diagnostic bookkeeping.
#[cfg(target_family = "wasm")]
#[unsafe(export_name = "canister_update start")]
pub extern "C" fn start_entrypoint() {
    let clock = || cdk_rsx::api::performance_counter(0);
    let mut p = [0u64; 6];
    cdk_rsx::futures::internals::in_executor_context(|| {
        p[0] = clock();
        let bytes = cdk_rsx::argument_bytes_with_limit(cdk_rsx::wire::DEFAULT_LIMITS.bytes);
        p[1] = clock();
        let (kind, args): (crate::api::Workflow, crate::api::Start) =
            cdk_rsx::decode_arguments(&bytes)
                .unwrap_or_else(|_| cdk_rsx::trap("invalid or excessive Wire arguments"));
        drop(bytes);
        p[2] = clock();
        let result = super::start(kind, args);
        p[3] = clock();
        let bytes = cdk_rsx::encode_reply(result).unwrap();
        cdk_rsx::api::msg_reply(bytes);
        p[4] = clock();
    });
    p[5] = clock();
    record(p);
}
