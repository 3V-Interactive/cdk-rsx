pub mod root;
mod sample;
use cdk_rsx::api::instruction_counter as counter;
// Each vector is [complete root scope, entry, inner, exit, independent checksum].
// Candid decode/reply, output allocation and caller/transport work are excluded.
#[cfg(target_arch = "wasm64")]
fn measure_read(case: u8, stable: bool, repeats: u16) -> Vec<u64> {
    assert!((1..=32).contains(&repeats));
    let start = counter();
    let (entry, end, sum) = root::read(|app| {
        let entry = counter();
        let sum = if case == 0 { 0 } else if stable { app.stable().read_case(case,repeats)? } else { app.retained().read_case(case,repeats)? };
        let end = counter();
        Ok((entry,end,sum))
    });
    let finish = counter();
    vec![finish-start, entry-start, end-entry, finish-end, sum]
}
#[cdk_rsx::query]
fn read_probe(case: u8, stable: bool, repeats: u16) -> Vec<u64> { measure_read(case,stable,repeats) }
#[cdk_rsx::update]
fn read_as_update(case: u8, stable: bool, repeats: u16) -> Vec<u64> { measure_read(case,stable,repeats) }
#[cdk_rsx::update]
fn write_probe(case: u8, stable: bool) -> Vec<u64> {
    let start = counter();
    let (entry,end,sum) = root::with(|app| {
        let entry = counter();
        let sum = if case == 0 { 0 } else if stable { app.stable().write_case(case)? } else { app.retained().write_case(case)? };
        let end = counter();
        Ok((entry,end,sum))
    });
    let finish = counter();
    vec![finish-start, entry-start, end-entry, finish-end, sum]
}
#[cdk_rsx::update]
fn seed() { root::with(|app| { app.retained().seed()?; app.stable().seed() }); }
#[cdk_rsx::update]
fn reset() { root::with(|app| { app.retained().reset()?; app.stable().reset() }); }
#[cdk_rsx::query]
fn stats() -> Vec<u64> {
    let (s,r,t) = cdk_rsx::storage_statistics().unwrap();
    vec![s.live_resources,s.retired_resources,s.allocated_blocks,s.allocated_bytes,r.physical_bytes,t.physical_bytes]
}
