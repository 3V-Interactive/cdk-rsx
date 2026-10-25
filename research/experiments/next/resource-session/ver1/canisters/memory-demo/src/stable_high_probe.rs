//! Sparse stable64 adapter qualification, run in a dedicated canister.
//!
//! The store owns the low stable-memory prefix. These test-only entrypoints
//! touch two small ranges around/above 4 GiB without scanning the gap or
//! pretending that the store allocated those ranges. No store or second
//! stable-memory capability is alive while a probe holds this adapter.

use cdk_rsx_platform::{StableMemory, WASM_PAGE};
use cdk_rsx_store::Memory;

use super::{checked, fail, reply};

const BOUNDARY: u64 = 1u64 << 32;
const HIGH_OFFSET: u64 = BOUNDARY + WASM_PAGE as u64 + 123;
const BOUNDARY_OFFSET: u64 = BOUNDARY - 8;
const MARKER: &[u8; 16] = b"stable64-at-4GiB";

fn memory() -> StableMemory {
    // The IC runs these synchronous entrypoints exclusively. This fixture
    // creates no Store until after this capability has been dropped.
    unsafe { StableMemory::acquire() }
}

fn verify_markers(memory: &StableMemory) {
    for offset in [BOUNDARY_OFFSET, HIGH_OFFSET] {
        let mut marker = [0; MARKER.len()];
        checked(memory.read(offset, &mut marker));
        if marker != *MARKER {
            fail("stable64 high-address marker corrupted");
        }
    }
}

#[unsafe(export_name = "canister_query stable_memory_profile")]
pub extern "C" fn stable_memory_profile() {
    reply(&memory().len().to_le_bytes());
}

#[unsafe(export_name = "canister_update stable_high_address_write")]
pub extern "C" fn stable_high_address_write() {
    let mut memory = memory();
    if memory.len() > BOUNDARY_OFFSET {
        fail("stable64 high-address probe already initialized");
    }
    checked(memory.grow_to(HIGH_OFFSET + MARKER.len() as u64));
    // Check both sides of the narrowing boundary and the separate high range.
    // Only these sparse bytes are materialized/read, not the intervening gap.
    for offset in [BOUNDARY - 16, BOUNDARY, HIGH_OFFSET] {
        let mut zero = [0; 16];
        checked(memory.read(offset, &mut zero));
        if zero != [0; 16] {
            fail("fresh stable64 pages were not zero");
        }
    }
    checked(memory.write(BOUNDARY_OFFSET, MARKER));
    checked(memory.write(HIGH_OFFSET, MARKER));
    verify_markers(&memory);
    let mut out = [0; 16];
    out[..8].copy_from_slice(&HIGH_OFFSET.to_le_bytes());
    out[8..].copy_from_slice(&memory.len().to_le_bytes());
    reply(&out);
}

#[unsafe(export_name = "canister_query stable_high_address_read")]
pub extern "C" fn stable_high_address_read() {
    let memory = memory();
    verify_markers(&memory);
    let mut out = [0; 24];
    checked(memory.read(HIGH_OFFSET, &mut out[..16]));
    out[16..].copy_from_slice(&memory.len().to_le_bytes());
    reply(&out);
}

#[unsafe(export_name = "canister_update stable_high_address_extend")]
pub extern "C" fn stable_high_address_extend() {
    let mut memory = memory();
    verify_markers(&memory);
    let old_len = memory.len();
    checked(memory.grow_to(old_len + WASM_PAGE as u64 + 7));
    let new_len = memory.len();
    if new_len != old_len + 2 * WASM_PAGE as u64 {
        fail("stable64 growth did not round to physical pages");
    }
    for offset in [old_len, old_len + WASM_PAGE as u64, new_len - 1] {
        let mut zero = [0; 1];
        checked(memory.read(offset, &mut zero));
        if zero != [0] {
            fail("stable64 growth exposed nonzero bytes");
        }
    }
    verify_markers(&memory);
    reply(&new_len.to_le_bytes());
}

#[unsafe(export_name = "canister_update stable_high_address_trap")]
pub extern "C" fn stable_high_address_trap() {
    let mut memory = memory();
    verify_markers(&memory);
    checked(memory.write(BOUNDARY_OFFSET, b"this must revert"));
    checked(memory.write(HIGH_OFFSET, b"this must revert"));
    checked(memory.grow_to(memory.len() + WASM_PAGE as u64));
    fail("intentional stable64 high-address rollback probe");
}
