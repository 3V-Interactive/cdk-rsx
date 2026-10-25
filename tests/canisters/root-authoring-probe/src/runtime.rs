//! Byte-only Runtime leaks for KEEP recovery/rollback qualification.
//! Witnesses are old-instance TLS, never admitted Data or retained pointers.
use std::cell::Cell;

#[derive(Clone, Copy)]
struct Witness {
    vector: usize,
    boxed: usize,
    len: usize,
}
thread_local! {
    static WITNESS: Cell<Witness> = const { Cell::new(Witness { vector: 0, boxed: 0, len: 0 }) };
}

#[derive(cdk_rsx::serde::Serialize, cdk_rsx::serde::Deserialize, cdk_rsx::WireType)]
#[serde(crate = "cdk_rsx::serde")]
pub struct Snapshot {
    pub committed_pages: u64,
    pub runtime_pages: u64,
    pub store_pages: u64,
    pub leaked_bytes: u64,
    pub vector_address: u64,
    pub boxed_address: u64,
    pub vector_owned: bool,
    pub boxed_owned: bool,
    pub payload_valid: bool,
}

fn vector_byte(index: usize) -> u8 {
    (index as u8).wrapping_mul(17).wrapping_add(3)
}
fn boxed_byte(index: usize) -> u8 {
    (index as u8).wrapping_mul(31).wrapping_add(11)
}
fn owned(start: usize, len: usize) -> bool {
    if len == 0 {
        return false;
    }
    #[cfg(target_family = "wasm")]
    {
        (start..start + len)
            .step_by(cdk_rsx_platform::WASM_PAGE)
            .all(cdk_rsx_platform::runtime_owns)
            && cdk_rsx_platform::runtime_owns(start + len - 1)
    }
    #[cfg(not(target_family = "wasm"))]
    {
        let _ = start;
        true
    }
}

pub fn snapshot() -> Snapshot {
    let witness = WITNESS.get();
    #[cfg(target_family = "wasm")]
    let (committed_pages, runtime_pages, store_pages) = {
        let stats = cdk_rsx_platform::shared_page_stats();
        (
            stats.committed_pages,
            stats.runtime_pages,
            stats.store_pages,
        )
    };
    #[cfg(not(target_family = "wasm"))]
    let (committed_pages, runtime_pages, store_pages) = (0, 0, 0);
    let vector_owned = owned(witness.vector, witness.len);
    let boxed_owned = owned(witness.boxed, witness.len);
    let payload_valid = witness.len == 0
        || vector_owned && boxed_owned && {
            // SAFETY: this instance allocated and deliberately forgot both
            // byte-only buffers. Old code never bulk-frees Runtime. New startup
            // resets this TLS before recovering pages, and IC failed-upgrade
            // rollback restores both witnesses and ownership metadata together.
            let vector =
                unsafe { core::slice::from_raw_parts(witness.vector as *const u8, witness.len) };
            // SAFETY: the same exclusively owned, deliberately forgotten Box.
            let boxed =
                unsafe { core::slice::from_raw_parts(witness.boxed as *const u8, witness.len) };
            vector.iter().enumerate().all(|(i, &v)| v == vector_byte(i))
                && boxed.iter().enumerate().all(|(i, &v)| v == boxed_byte(i))
        };
    Snapshot {
        committed_pages: committed_pages as u64,
        runtime_pages: runtime_pages as u64,
        store_pages: store_pages as u64,
        leaked_bytes: (2 * witness.len) as u64,
        vector_address: witness.vector as u64,
        boxed_address: witness.boxed as u64,
        vector_owned,
        boxed_owned,
        payload_valid,
    }
}

pub fn forget_bytes(bytes: u32) -> Snapshot {
    assert!((65_536..=1_048_576).contains(&bytes));
    assert_eq!(WITNESS.get().len, 0, "one witnessed leak per instance");
    let len = bytes as usize;
    let vector: Vec<u8> = (0..len).map(vector_byte).collect();
    let boxed: Box<[u8]> = (0..len)
        .map(boxed_byte)
        .collect::<Vec<_>>()
        .into_boxed_slice();
    let witness = Witness {
        vector: vector.as_ptr() as usize,
        boxed: boxed.as_ptr() as usize,
        len,
    };
    core::mem::forget(vector);
    core::mem::forget(boxed);
    WITNESS.set(witness);
    snapshot()
}
