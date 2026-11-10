//! Release/LTO marker-retention fixture; not a deployable canister.
#![cfg_attr(target_family = "wasm", no_std)]
#![cfg_attr(target_arch = "wasm64", feature(simd_wasm64))]

use cdk_rsx_page_profile::{declare_scope, labels, scope};

declare_scope!(const BODY = 32, "fixture.body");

static mut VALUE: u64 = 0;

#[unsafe(no_mangle)]
pub extern "C" fn fixture_step(value: u64) -> u64 {
    scope(BODY, || {
        // SAFETY: the fixture has one synchronous caller and no references to
        // this word; volatile accesses keep the example's observable work.
        let previous = unsafe { core::ptr::read_volatile(core::ptr::addr_of!(VALUE)) };
        let next = scope(labels::WIRE_ENCODE, || previous.wrapping_add(value));
        unsafe { core::ptr::write_volatile(core::ptr::addr_of_mut!(VALUE), next) };
        next
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn fixture_block_step(value: u64) -> u64 {
    cdk_rsx_page_profile::scope_block!(BODY, {
        // SAFETY: the same single-caller fixture boundary as fixture_step.
        let previous = unsafe { core::ptr::read_volatile(core::ptr::addr_of!(VALUE)) };
        let next = cdk_rsx_page_profile::scope_block!(labels::WIRE_ENCODE, {
            previous.wrapping_add(value)
        });
        unsafe { core::ptr::write_volatile(core::ptr::addr_of_mut!(VALUE), next) };
        next
    })
}

#[cfg(target_family = "wasm")]
#[panic_handler]
fn panic(_: &core::panic::PanicInfo<'_>) -> ! {
    #[cfg(target_arch = "wasm32")]
    {
        core::arch::wasm32::unreachable()
    }
    #[cfg(target_arch = "wasm64")]
    {
        core::arch::wasm64::unreachable()
    }
}
