//! Authenticated order intake through typed nested records and bounded lists.
#![cfg_attr(not(target_family = "wasm"), allow(dead_code))]

#[cfg(all(feature = "wire", feature = "tripwire"))]
compile_error!("Select one endpoint codec");

pub mod model;
mod orders;
#[cfg(all(feature = "tripwire", not(target_family = "wasm")))]
pub mod packets;
mod root;
#[cfg(feature = "tripwire")]
pub mod tripwire;
#[cfg(feature = "wire")]
pub mod wire;

#[cdk_rsx::query]
fn snapshot() -> model::Snapshot {
    root::read(|app| app.orders().snapshot())
}

pub(crate) fn instructions() -> u64 {
    #[cfg(target_family = "wasm")]
    {
        cdk_rsx::api::instruction_counter()
    }
    #[cfg(not(target_family = "wasm"))]
    {
        0
    }
}

pub(crate) fn authorized() -> bool {
    root::read(|app| app.orders().authorized(cdk_rsx::api::msg_caller()))
}

pub(crate) fn finish(id: u64, value: Result<model::Tally, u8>, began: u64) -> model::Report {
    let mut report = match value {
        Ok(tally) => {
            let state = root::with(|app| app.orders().commit(&tally));
            model::Report {
                accepted: true,
                code: 0,
                request_id: id,
                count: tally.count,
                total: tally.total,
                selected_sku: tally.selected_sku,
                digest: tally.digest,
                revision: state.revision,
                body_instructions: 0,
            }
        }
        Err(code) => model::Report {
            accepted: false,
            code,
            request_id: id,
            count: 0,
            total: 0,
            selected_sku: 0,
            digest: 0,
            revision: root::read(|app| app.orders().snapshot()).revision,
            body_instructions: 0,
        },
    };
    report.body_instructions = instructions() - began;
    report
}
