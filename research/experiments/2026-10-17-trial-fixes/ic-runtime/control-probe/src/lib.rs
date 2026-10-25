pub mod root;
mod sample;
use candid::CandidType;
use cdk_rsx_store::{Error, codec::BoundedBytes};
use serde::{Deserialize, Serialize};
#[derive(Clone, Debug, PartialEq, Eq, CandidType, Deserialize, Serialize)]
pub struct Snapshot {
    pub scalar: u64,
    pub plain: Vec<u8>,
    pub mixed: Vec<u8>,
    pub tight: Vec<u8>,
    pub wide: Vec<u8>,
    pub mixed_stamp: u64,
    pub plain_id: Vec<u8>,
    pub mixed_id: Vec<u8>,
    pub tight_id: Vec<u8>,
    pub wide_id: Vec<u8>,
    pub anchor_id: Vec<u8>,
    pub mixed_child_id: Vec<u8>,
    pub a_id: Vec<u8>,
    pub b_id: Vec<u8>,
    pub garbage_id: Vec<u8>,
    pub anchor_bytes: Vec<u8>,
    pub child_bytes: Vec<u8>,
    pub a_bytes: Vec<u8>,
    pub b_bytes: Vec<u8>,
}
#[cdk_rsx::update]
fn seed() {
    root::with(|app| {
        app.retained().seed()?;
        app.stable().seed()
    });
}
#[cdk_rsx::query]
fn bounds() -> Vec<u64> {
    sample::bounds()
}
#[cdk_rsx::query]
fn state(stable: bool) -> Snapshot {
    root::read(|app| {
        if stable {
            app.stable().snapshot()
        } else {
            app.retained().snapshot()
        }
    })
}
#[cdk_rsx::query]
fn stats() -> Vec<u64> {
    let (s, r, t) = cdk_rsx::storage_statistics().unwrap();
    vec![
        s.live_resources,
        s.retired_resources,
        s.allocated_blocks,
        s.allocated_bytes,
        r.physical_bytes,
        t.physical_bytes,
        s.descriptor_pages,
    ]
}
#[cdk_rsx::update]
fn inspect_allocation(stable: bool) -> Vec<u64> {
    root::with(|app| {
        if stable {
            app.stable().allocation_diagnostics()
        } else {
            app.retained().allocation_diagnostics()
        }
    })
}
#[cdk_rsx::query]
fn read_control(scalar: bool, stable: bool) -> Vec<u64> {
    let t0 = cdk_rsx::api::instruction_counter();
    let (t1, t2, value) = root::read(|app| {
        let t1 = cdk_rsx::api::instruction_counter();
        let value = if scalar {
            if stable {
                app.stable().scalar()?
            } else {
                app.retained().scalar()?
            }
        } else {
            0
        };
        let t2 = cdk_rsx::api::instruction_counter();
        Ok((t1, t2, value))
    });
    let t3 = cdk_rsx::api::instruction_counter();
    vec![t3 - t0, t1 - t0, t2 - t1, t3 - t2, value]
}
#[cdk_rsx::update]
fn write_control(kind: u8, stable: bool) -> Vec<u64> {
    let t0 = cdk_rsx::api::instruction_counter();
    let (t1, t2, value) = root::with(|app| {
        let t1 = cdk_rsx::api::instruction_counter();
        let value = if stable {
            app.stable().write_control(kind)?
        } else {
            app.retained().write_control(kind)?
        };
        let t2 = cdk_rsx::api::instruction_counter();
        Ok((t1, t2, value))
    });
    let t3 = cdk_rsx::api::instruction_counter();
    vec![t3 - t0, t1 - t0, t2 - t1, t3 - t2, value]
}
#[cdk_rsx::update]
fn assign(kind: u8, object_len: u32, fill: u8, stable: bool) -> Vec<u64> {
    let prefix = if kind == 1 { sample::mixed_prefix() } else { 0 };
    let len = (object_len as usize)
        .checked_sub(prefix)
        .expect("object length below prefix");
    let bytes = cdk_rsx::checked(BoundedBytes::<8192>::try_from(vec![fill; len]));
    let t0 = cdk_rsx::api::instruction_counter();
    let (t1, t2) = root::with(|app| {
        let t1 = cdk_rsx::api::instruction_counter();
        if stable {
            app.stable().assign(kind, bytes)?;
        } else {
            app.retained().assign(kind, bytes)?;
        }
        let t2 = cdk_rsx::api::instruction_counter();
        Ok((t1, t2))
    });
    let t3 = cdk_rsx::api::instruction_counter();
    vec![t3 - t0, t1 - t0, t2 - t1, t3 - t2, object_len as u64]
}
#[cdk_rsx::update]
fn create_garbage(nested: bool, stable: bool) {
    root::with(|app| {
        if stable {
            app.stable().create_garbage(nested)
        } else {
            app.retained().create_garbage(nested)
        }
    });
}
#[cdk_rsx::update]
fn detach_garbage(nested: bool, stable: bool) -> u64 {
    root::with(|app| {
        if stable {
            app.stable().detach_garbage(nested)
        } else {
            app.retained().detach_garbage(nested)
        }
    }) as u64
}
#[cdk_rsx::update]
fn move_alias(stable: bool) {
    root::with(|app| {
        if stable {
            app.stable().move_alias()
        } else {
            app.retained().move_alias()
        }
    });
}
#[cdk_rsx::update]
fn share_alias(stable: bool) {
    root::with(|app| {
        if stable {
            app.stable().share_alias()
        } else {
            app.retained().share_alias()
        }
    });
}
#[cdk_rsx::update]
fn maintenance(budget: u32) -> (u64, bool) {
    let p = root::reclaim(budget as usize);
    (p.work_units as u64, p.pending)
}
#[cdk_rsx::query]
fn maintenance_query_reject() {
    root::reclaim(0);
}
#[cdk_rsx::update]
fn business_reject(stable: bool) -> bool {
    root::with(|app| {
        Ok(if stable {
            app.stable().reject_edit()
        } else {
            app.retained().reject_edit()
        }
        .is_err())
    })
}
#[cdk_rsx::update]
fn mutate_then_store_error(stable: bool) {
    let value = BoundedBytes::new(b"must roll back").unwrap();
    root::with(|app| {
        if stable {
            app.stable().assign(0, value)
        } else {
            app.retained().assign(0, value)
        }
    });
    root::with::<()>(|_app| Err(Error::InvalidInput("probe rollback after earlier scope")));
}
