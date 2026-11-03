//! Actual-target mechanism fixture. No persistent heap or upgrade claim.
#![cfg_attr(target_arch = "wasm64", feature(simd_wasm64))]
#![feature(arbitrary_self_types_pointers)]
use cdk_rsx_memory_abi::{Physical, PhysicalDiagnostics, physical, physical_diagnostics};
use std::{
    collections::{BTreeMap, BTreeSet},
    rc::Rc,
};

#[cfg(feature = "changed-layout")]
type Element = u32;
#[cfg(not(feature = "changed-layout"))]
type Element = u64;
#[allow(dead_code)]
struct Root {
    vector: Vec<Element>,
    map: BTreeMap<u64, u64>,
    shared: Rc<u64>,
    set: BTreeSet<u64>,
    aligned: Vec<Aligned>,
}
#[allow(dead_code)]
#[repr(align(64))]
struct Aligned(u64);
#[allow(dead_code)]
const ABI: PhysicalDiagnostics = physical_diagnostics::<Root>();

#[allow(dead_code)]
#[repr(C, u8)]
#[derive(cdk_rsx_memory_abi::Tagged)]
enum Packet<T> {
    None = 0,
    Some(T) = 1,
}
#[allow(dead_code)]
#[repr(C, u8)]
#[derive(cdk_rsx_memory_abi::Tagged)]
enum ChangedPacket<T> {
    None = 0,
    Some(T) = 7,
}
#[allow(dead_code)]
#[repr(u8)]
#[derive(cdk_rsx_memory_abi::Tagged)]
enum Signal {
    Running = 3,
    Done = 19,
}

#[cfg(target_family = "wasm")]
mod wasm {
    use super::*;
    use core::alloc::{GlobalAlloc, Layout};
    #[cfg(target_arch = "wasm32")]
    use core::arch::wasm32 as wasm_arch;
    #[cfg(target_arch = "wasm64")]
    use core::arch::wasm64 as wasm_arch;
    struct NoAllocation;
    // Any accidental allocation fails this fixture. The digest must only use
    // new compiled statics and its bounded stack, before any retained open.
    unsafe impl GlobalAlloc for NoAllocation {
        unsafe fn alloc(&self, _: Layout) -> *mut u8 {
            wasm_arch::unreachable()
        }
        unsafe fn dealloc(&self, _: *mut u8, _: Layout) {
            wasm_arch::unreachable()
        }
    }
    #[global_allocator]
    static ALLOCATOR: NoAllocation = NoAllocation;
    #[link(wasm_import_module = "ic0")]
    unsafe extern "C" {
        fn msg_reply_data_append(pointer: usize, len: usize);
        fn msg_reply();
    }
    fn append(bytes: &[u8]) {
        unsafe {
            msg_reply_data_append(bytes.as_ptr() as usize, bytes.len());
        }
    }
    #[unsafe(export_name = "canister_query tagged")]
    pub extern "C" fn tagged() {
        const FIRST: Physical = physical::<Packet<u64>>();
        const CHANGED: Physical = physical::<ChangedPacket<u64>>();
        const SIGNAL: Physical = physical::<Signal>();
        append(&FIRST.digest());
        append(&CHANGED.digest());
        append(&SIGNAL.digest());
        let first = Packet::Some(91u64);
        let changed = ChangedPacket::Some(91u64);
        // Read only each initialized repr(C,u8) tag, never inactive payloads.
        append(&[
            unsafe { (&raw const first).cast::<u8>().read() },
            unsafe { (&raw const changed).cast::<u8>().read() },
            Signal::Done as u8,
        ]);
        append(&(core::mem::size_of::<Packet<u64>>() as u64).to_le_bytes());
        append(&(core::mem::align_of::<Packet<u64>>() as u64).to_le_bytes());
        append(&(core::mem::size_of::<Signal>() as u64).to_le_bytes());
        unsafe {
            msg_reply();
        }
    }
    #[unsafe(export_name = "canister_query probe")]
    pub extern "C" fn probe() {
        append(&ABI.physical().digest());
        append(&(ABI.physical().node_count() as u64).to_le_bytes());
        ABI.visit(|name, size, align| {
            append(&(size as u64).to_le_bytes());
            append(&(align as u64).to_le_bytes());
            append(&(name.len() as u64).to_le_bytes());
            append(name.as_bytes());
        });
        append(
            &if cfg!(feature = "business-two") {
                2u64
            } else {
                1u64
            }
            .to_le_bytes(),
        );
        unsafe {
            msg_reply();
        }
    }
}
