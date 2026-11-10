//! Actual native/mixed-engine table, index, relationship and KEEP probe.
#![cfg_attr(not(target_family = "wasm"), allow(dead_code))]
mod api;
mod fleet;
mod root;

use api::{Outcome, Row, Snapshot};

#[cdk_rsx::query]
fn version() -> u64 {
    if cfg!(feature = "v3") {
        3
    } else if cfg!(feature = "v2") {
        2
    } else {
        1
    }
}

#[cdk_rsx::query]
fn page(table: u8, after: Option<u64>, limit: u16) -> Vec<(u64, Row)> {
    root::read(|app| app.probe().page(table, after, limit))
}
#[cdk_rsx::query]
fn index_page(
    table: u8,
    index: u8,
    after: Option<(u64, u64, u64)>,
    limit: u16,
) -> Vec<(u64, u64, u64)> {
    root::read(|app| app.probe().index_page(table, index, after, limit))
}
#[cdk_rsx::update]
fn seed_range(start: u32, count: u16) {
    root::with(|app| app.probe().seed_range(start, count));
}
#[cdk_rsx::update]
fn upsert(table: u8, id: u64, row: Row) -> Outcome {
    let start = api::counter();
    root::with(|app| {
        Ok(api::outcome(
            start,
            app.probe().upsert(table, id, row).map(|()| 1),
        ))
    })
}
#[cdk_rsx::update]
fn batch(mode: u8, rows: Vec<(u64, Row)>, max: u16) -> api::BatchOutcome {
    let start = api::counter();
    root::with(|app| {
        Ok(api::batch_outcome(
            start,
            app.probe().batch(mode, rows, max),
        ))
    })
}
#[cdk_rsx::update]
fn batch_then_trap(mode: u8, rows: Vec<(u64, Row)>, max: u16) {
    root::with(|app| -> cdk_rsx_ashroot::Result<()> {
        let _ = app.probe().batch(mode, rows, max);
        cdk_rsx::trap("intentional Ashroot batch rollback")
    });
}
#[cdk_rsx::update]
fn remove_effects(table: u8, id: u64, rows: u32, edges: u32, bytes: u32) -> api::Effects {
    let start = api::counter();
    root::with(|app| {
        let (code, deleted, nullified) = match app.probe().remove_effects(
            table,
            id,
            cdk_rsx_ashroot::Limits {
                rows: rows as usize,
                edges: edges as usize,
                bytes: bytes as usize,
            },
        ) {
            Ok(x) => (0, x.deleted as u64, x.nullified as u64),
            Err(e) => (api::code(e), 0, 0),
        };
        Ok(api::Effects {
            code,
            deleted,
            nullified,
            body_instructions: api::counter().saturating_sub(start),
        })
    })
}

#[cdk_rsx::update]
fn remove_then_trap(table: u8, id: u64, rows: u32, edges: u32, bytes: u32) {
    root::with(|app| -> cdk_rsx_ashroot::Result<()> {
        app.probe().remove_effects(
            table,
            id,
            cdk_rsx_ashroot::Limits {
                rows: rows as usize,
                edges: edges as usize,
                bytes: bytes as usize,
            },
        )?;
        cdk_rsx::trap("intentional Ashroot nullification rollback")
    });
}

#[cdk_rsx::update]
fn seed(count: u32) {
    root::with(|app| app.probe().seed(count));
}

#[cdk_rsx::query]
fn snapshot() -> Snapshot {
    root::read(|app| app.probe().snapshot())
}

#[cdk_rsx::update]
fn insert(table: u8, id: u64, row: Row) -> Outcome {
    let start = api::counter();
    root::with(|app| {
        Ok(api::outcome(
            start,
            app.probe().insert(table, id, row).map(|()| 1),
        ))
    })
}

#[cdk_rsx::update]
fn replace(table: u8, id: u64, row: Row) -> Outcome {
    let start = api::counter();
    root::with(|app| {
        Ok(api::outcome(
            start,
            app.probe().replace(table, id, row).map(|()| 1),
        ))
    })
}

#[cdk_rsx::update]
fn remove(table: u8, id: u64, rows: u32, edges: u32, bytes: u32) -> Outcome {
    let start = api::counter();
    let limits = cdk_rsx_ashroot::Limits {
        rows: rows as usize,
        edges: edges as usize,
        bytes: bytes as usize,
    };
    root::with(|app| Ok(api::outcome(start, app.probe().remove(table, id, limits))))
}

#[cdk_rsx::update]
fn clear(rows: u32, edges: u32, bytes: u32) -> Outcome {
    let start = api::counter();
    let limits = cdk_rsx_ashroot::Limits {
        rows: rows as usize,
        edges: edges as usize,
        bytes: bytes as usize,
    };
    root::with(|app| Ok(api::outcome(start, app.probe().clear(limits))))
}

#[cdk_rsx::update]
fn trap_after_change() {
    root::with(|app| app.probe().change_then_trap())
}
