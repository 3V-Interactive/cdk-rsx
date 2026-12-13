//! Native, opt-in measurement. The fixture serializes jobs, and all aggregate
//! threads share one requested-byte counter. Keep this out of timing builds.
use isa::Stats;
use lean_vm_verifier::{DEFERRED_BYTES, LOG_INV_RATE};
use std::{
    alloc::{GlobalAlloc, Layout, System},
    sync::atomic::{AtomicUsize, Ordering::Relaxed},
};
use verifier::{INITIAL_FOLDING_FACTOR, derive_config, layout};

struct Counting;
#[global_allocator]
static HEAP: Counting = Counting;
static LIVE: AtomicUsize = AtomicUsize::new(0);
static PEAK: AtomicUsize = AtomicUsize::new(0);

fn added(size: usize) {
    let old = LIVE.fetch_add(size, Relaxed);
    PEAK.fetch_max(old.wrapping_add(size), Relaxed);
}

// SAFETY: all pointers, sizes and layouts pass through unchanged. The counters
// never allocate. Failed reallocations leave the original size live.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let p = unsafe { System.alloc(layout) };
        if !p.is_null() {
            added(layout.size());
        }
        p
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        let p = unsafe { System.alloc_zeroed(layout) };
        if !p.is_null() {
            added(layout.size());
        }
        p
    }

    unsafe fn dealloc(&self, p: *mut u8, layout: Layout) {
        LIVE.fetch_sub(layout.size(), Relaxed);
        unsafe { System.dealloc(p, layout) }
    }

    unsafe fn realloc(&self, p: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        let next = unsafe { System.realloc(p, layout, size) };
        if !next.is_null() {
            if size > layout.size() {
                added(size - layout.size());
            } else {
                LIVE.fetch_sub(layout.size() - size, Relaxed);
            }
        }
        next
    }
}

pub(super) fn begin() -> usize {
    let before = LIVE.load(Relaxed);
    PEAK.store(before, Relaxed);
    before
}

pub(super) fn peak() -> usize {
    PEAK.load(Relaxed)
}

/// The pinned fast encoder rounds the base row to eight F64s and stores
/// two F64s per extension symbol. Codeword length excludes the Merkle tree.
fn levels(stack_log: usize, lanes: usize) -> Vec<[usize; 3]> {
    let config = derive_config(stack_log, LOG_INV_RATE).unwrap();
    let mut remaining = stack_log;
    config
        .folds
        .iter()
        .zip(config.log_inv_rates)
        .enumerate()
        .map(|(i, (&fold, rate))| {
            remaining -= fold;
            let positions = 1usize << (remaining + rate);
            let row_words = if i == 0 {
                lanes.next_multiple_of(8).min(1 << fold)
            } else {
                2 << fold
            };
            [positions, row_words, positions * row_words * 8]
        })
        .collect()
}

/// Reconstruct the verifier's layout from the checked serialization and
/// compare it to the prover's statistics. Include the high limbs in every check.
pub(super) fn report(stats: &Stats, bytes: &[u8], before: usize, peak: usize) {
    let scalar = |i| {
        let start = DEFERRED_BYTES + i * 16;
        u128::from_le_bytes(bytes[start..start + 16].try_into().unwrap())
    };
    let memory_log = stats.memory_used.next_power_of_two().ilog2() as usize;
    assert_eq!(scalar(0), memory_log as u128);
    let rows = stats.table_heights;
    for (i, &n) in rows.iter().enumerate() {
        assert_eq!(scalar(i + 1), n as u128);
    }
    assert_eq!(stats.cycles, rows.iter().sum::<usize>());
    assert_eq!(scalar(1 + rows.len()), LOG_INV_RATE as u128);
    let guest = aggregation::unified_guest();
    let shape =
        layout::build_layout(guest.bytecode(), memory_log as u64, &rows.map(|n| n as u64)).unwrap();
    let padded: Vec<_> = shape
        .table_log_heights
        .iter()
        .map(|&log| 1usize << log)
        .collect();
    // The verifier includes overlapping slots of q_keccak. The last occupied
    // word, unlike a sum of the verifier's windows, counts each word once.
    let placed = shape
        .placements
        .iter()
        .flatten()
        .map(|p| p.index as usize + (1usize << p.variables))
        .max()
        .unwrap();
    assert_eq!(placed, stats.total_committed);
    let (stack_log, lanes) = (shape.stack_log, shape.stack_lanes);
    let words = lanes << (stack_log - INITIAL_FOLDING_FACTOR);
    let encoded = levels(stack_log, lanes);
    eprintln!(
        concat!(
            r#"layout5 {{"rows":{:?},"padded":{:?},"memory_used":{},"memory_log":{},"stack_log":{},"#,
            r#""placed":{},"lanes":{},"words":{},"levels":{:?},"live_before":{},"peak_live":{},"peak_extra":{}}}"#,
        ),
        rows,
        padded,
        stats.memory_used,
        memory_log,
        stack_log,
        placed,
        lanes,
        words,
        encoded,
        before,
        peak,
        peak - before,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base_padding_and_extension_widths() {
        let levels = levels(24, 41);
        assert_eq!(levels[0], [1 << 20, 48, 384 << 20]);
        assert_eq!(levels[1], [1 << 19, 32, 128 << 20]);
        assert_eq!(levels[2], [1 << 18, 32, 64 << 20]);
    }
}
