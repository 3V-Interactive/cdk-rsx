use crate::{INITIAL, MIB, PAGE, Report, clear, counter, digest, lab};
use cdk_rsx::wire::bytes::ByteBuf;
use cdk_rsx_platform::{WASM_PAGE, scratch::Workspace};
use std::cell::{OnceCell, RefCell};

#[cdk_rsx::dto]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Fresh,
    Dirty,
    Fill,
    Simd,
    Sdk,
}

#[cdk_rsx::dto]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Shape {
    Dense,
    Sparse,
    Prefix,
    Reuse,
}

#[repr(align(4096))]
struct History([u8; PAGE]);

thread_local! {
    static WORKSPACE: OnceCell<Workspace> = const { OnceCell::new() };
    static HISTORY: RefCell<History> = const { RefCell::new(History([0; PAGE])) };
}

fn borrow<R>(mode: Mode, cap: u32, shape: Shape, f: impl FnOnce(&mut [u8]) -> R) -> R {
    let cap = cap as usize;
    assert!(cap <= 8 * MIB);
    let len = if shape == Shape::Prefix {
        cap.min(PAGE - 3)
    } else {
        cap
    };
    match mode {
        Mode::Fresh => {
            let mut vec = Vec::with_capacity(cap);
            vec.resize(len, 0);
            f(&mut vec)
        }
        Mode::Sdk => WORKSPACE.with(|slot| {
            let workspace = slot.get_or_init(|| Workspace::new(cap));
            assert_eq!(workspace.capacity(), cap);
            workspace.with_bytes(len, f).unwrap()
        }),
        _ => lab::with(cap, len, WASM_PAGE, f),
    }
}

// Volatile stores keep LLVM from folding the comparison back into memory.fill.
// align_to_mut also handles empty slices and non-vector tails.
#[inline(never)]
fn simd_clear(bytes: &mut [u8]) {
    #[cfg(target_arch = "wasm32")]
    use core::arch::wasm32::{u8x16_splat, v128};
    #[cfg(target_arch = "wasm64")]
    use core::arch::wasm64::{u8x16_splat, v128};
    #[cfg(target_family = "wasm")]
    {
        // SAFETY: v128 accepts all bit patterns. All stores are in bounds,
        // disjoint and aligned by the exclusive split.
        let (head, vectors, tail) = unsafe { bytes.align_to_mut::<v128>() };
        head.fill(0);
        for lane in vectors {
            unsafe { std::ptr::write_volatile(lane, u8x16_splat(0)) };
        }
        tail.fill(0);
    }
    #[cfg(not(target_family = "wasm"))]
    clear(bytes);
}

fn work(bytes: &mut [u8], shape: Shape, seed: u8) -> Report {
    let mut report = Report::new(bytes);
    report.passes = if shape == Shape::Reuse { 4 } else { 1 };
    for pass in 0..report.passes {
        if shape == Shape::Sparse {
            // 64 initialized bytes per 256 KiB. The skipped regions are cold
            // until a full-slice clear touches them.
            for block in bytes.chunks_mut(4 * WASM_PAGE) {
                let start = 257.min(block.len());
                let end = (start + 64).min(block.len());
                report.write(&mut block[start..end], seed);
            }
        } else {
            report.write(bytes, seed + pass);
        }
    }
    report
}

#[cfg_attr(not(test), cdk_rsx::update)]
fn sample(mode: Mode, cap: u32, shape: Shape, seed: u8, history: bool) -> Report {
    assert!((1..=252).contains(&seed));
    let (mut report, start) = borrow(mode, cap, shape, |bytes| {
        let mut report = work(bytes, shape, seed);
        let start = counter();
        match mode {
            Mode::Fill => clear(bytes),
            Mode::Simd => simd_clear(bytes),
            _ => {}
        }
        if matches!(mode, Mode::Fill | Mode::Simd | Mode::Sdk) {
            report.cleared = report.borrowed;
        }
        (report, start)
    });
    // Includes closure return, SDK restoration or Vec drop, and counter cost.
    report.cleanup_instructions = counter() - start;
    if history {
        HISTORY.with_borrow_mut(|page| {
            let count = u64::from_le_bytes(page.0[..8].try_into().unwrap()) + 1;
            page.0.fill(count as u8);
            page.0[..8].copy_from_slice(&count.to_le_bytes());
            page.0[8..40].fill(0);
            page.0[8..8 + 32.min(report.written as usize)].fill(seed);
        });
    }
    report
}

#[cfg_attr(not(test), cdk_rsx::query)]
fn read_history() -> ByteBuf {
    HISTORY.with_borrow(|page| page.0.to_vec().into())
}

#[cdk_rsx::dto]
pub struct Check {
    pub address: u64,
    pub digest: u32,
    pub nonzero: u32,
}

// Query changes are discarded. Inspect the prior update's live prefix before
// any new write. The ordinary Vec has been dropped and cannot be inspected.
#[cfg_attr(not(test), cdk_rsx::query)]
fn check_sample(mode: Mode, cap: u32, shape: Shape) -> Check {
    assert!(mode != Mode::Fresh);
    borrow(mode, cap, shape, |bytes| Check {
        address: bytes.as_ptr().addr() as u64,
        digest: digest(INITIAL, bytes),
        nonzero: bytes.iter().filter(|&&b| b != 0).count() as u32,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn holes_and_odd_tails() {
        let mut bytes = vec![0; 8 * WASM_PAGE + 260];
        let report = work(&mut bytes, Shape::Sparse, 9);
        assert_eq!(report.written, 131);
        assert_eq!(report.digest, digest(digest(INITIAL, &[9; 128]), &[9; 3]));
        assert_eq!(bytes.iter().filter(|&&b| b == 9).count(), 131);
        assert_eq!(bytes[256], 0);
        assert_eq!(bytes[257], 9);
        assert_eq!(bytes[321], 0);
    }

    #[test]
    fn batch_reuses_one_grant_and_restores_once() {
        let report = sample(Mode::Sdk, PAGE as u32, Shape::Reuse, 21, true);
        let mut expected = INITIAL;
        for seed in 21..25 {
            expected = digest(expected, &[seed; PAGE]);
        }
        assert_eq!(report.digest, expected);
        assert_eq!(report.written, 4 * PAGE as u32);
        assert_eq!(report.cleared, PAGE as u32);
        assert_eq!(
            check_sample(Mode::Sdk, PAGE as u32, Shape::Reuse).nonzero,
            0
        );
        assert_eq!(&read_history()[8..40], &[21; 32]);
    }

    #[test]
    fn manual_modes_preserve_dirty_control_ownership() {
        let dirty = sample(Mode::Dirty, MIB as u32, Shape::Prefix, 31, false);
        assert_eq!(dirty.address % WASM_PAGE as u64, 0);
        assert_eq!(
            check_sample(Mode::Dirty, MIB as u32, Shape::Prefix).nonzero,
            4093
        );
        let clean = sample(Mode::Fill, MIB as u32, Shape::Prefix, 31, false);
        assert_eq!(clean.address, dirty.address);
        assert_eq!(clean.digest, dirty.digest);
        assert_eq!(
            check_sample(Mode::Fill, MIB as u32, Shape::Prefix).nonzero,
            0
        );
    }
}
