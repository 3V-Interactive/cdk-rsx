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
    Ranges,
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

fn with_workspace<R>(cap: usize, f: impl FnOnce(&Workspace) -> R) -> R {
    assert!(cap <= 8 * MIB);
    WORKSPACE.with(|slot| {
        let workspace = slot.get_or_init(|| Workspace::new(cap));
        assert_eq!(workspace.capacity(), cap);
        f(workspace)
    })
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
        Mode::Sdk => with_workspace(cap, |workspace| workspace.with_bytes(len, f).unwrap()),
        Mode::Ranges => unreachable!("islands use independent grants"),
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

fn islands(len: usize) -> impl Iterator<Item = std::ops::Range<usize>> {
    (0..len).step_by(4 * WASM_PAGE).map(move |block| {
        let start = (block + 257).min(len);
        start..(start + 64).min(len)
    })
}

// Same ordered writes as Sparse with a whole prefix. Count the return and
// cleanup interval of every grant, including both counter calls per island.
fn ranges(cap: usize, seed: u8) -> Report {
    with_workspace(cap, |workspace| {
        let mut report = Report::new(&[]);
        report.passes = 1;
        for range in islands(cap).filter(|r| !r.is_empty()) {
            let offset = range.start;
            let start = workspace
                .with_range(range, |bytes| {
                    let base = (bytes.as_ptr().addr() - offset) as u64;
                    if report.borrowed == 0 {
                        report.address = base;
                    }
                    assert_eq!(report.address, base);
                    report.borrowed += bytes.len() as u32;
                    report.write(bytes, seed);
                    counter()
                })
                .unwrap();
            report.cleanup_instructions += counter() - start;
        }
        report.cleared = report.borrowed;
        report
    })
}

fn work(bytes: &mut [u8], shape: Shape, seed: u8) -> Report {
    let mut report = Report::new(bytes);
    report.passes = if shape == Shape::Reuse { 4 } else { 1 };
    for pass in 0..report.passes {
        if shape == Shape::Sparse {
            // 64 initialized bytes per 256 KiB. The skipped regions are cold
            // until a full-slice clear touches them.
            for range in islands(bytes.len()) {
                report.write(&mut bytes[range], seed);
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
    let report = if mode == Mode::Ranges {
        assert!(shape == Shape::Sparse);
        ranges(cap as usize, seed)
    } else {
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
        report
    };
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
    if mode == Mode::Ranges {
        assert!(shape == Shape::Sparse);
        // Beyond the contiguous prefix, a new range is initialized on entry.
        // This checks the next grant. The host checks committed delta separately.
        return with_workspace(cap as usize, |workspace| {
            let mut check = Check {
                address: (&[] as &[u8]).as_ptr().addr() as u64,
                digest: INITIAL,
                nonzero: 0,
            };
            for range in islands(cap as usize).filter(|r| !r.is_empty()) {
                let offset = range.start;
                workspace
                    .with_range(range, |bytes| {
                        check.address = (bytes.as_ptr().addr() - offset) as u64;
                        check.digest = digest(check.digest, bytes);
                        check.nonzero += bytes.iter().filter(|&&b| b != 0).count() as u32;
                    })
                    .unwrap();
            }
            check
        });
    }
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
    fn same_sparse_work_on_one_reservation() {
        let mut bytes = vec![0; MIB];
        let full = work(&mut bytes, Shape::Sparse, 37);
        let sparse = sample(Mode::Ranges, MIB as u32, Shape::Sparse, 37, true);
        assert_eq!(sparse.digest, full.digest);
        assert_eq!(sparse.borrowed, 4 * 64);
        assert_eq!(sparse.written, full.written);
        assert_eq!(sparse.cleared, full.written);
        assert_eq!(sparse.address % WASM_PAGE as u64, 0);
        assert_eq!(
            check_sample(Mode::Ranges, MIB as u32, Shape::Sparse).nonzero,
            0
        );
        assert_eq!(&read_history()[8..40], &[37; 32]);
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
