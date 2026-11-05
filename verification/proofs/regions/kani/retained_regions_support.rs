use core::cell::Cell;

const BYTES: usize = 32;

struct SparseProbe {
    permit: bool,
    calls: Cell<u8>,
    start: Cell<usize>,
    end: Cell<usize>,
}
impl SparseProbe {
    fn new(permit: bool) -> Self {
        Self { permit, calls: Cell::new(0), start: Cell::new(usize::MAX), end: Cell::new(usize::MAX) }
    }
}

// SAFETY: Every use below retains a real initialized 32-byte owner for the
// region's entire loan. Only [0,8) and [16,24) windows are admitted; the mutable
// fixtures exclusively own those bytes. This private test probe is not a
// production provider or a constructor of arbitrary physical authority.
unsafe impl RetainedBounds for SparseProbe {
    fn contains(&self, range: core::ops::Range<usize>) -> bool {
        assert!(range.start <= range.end && range.end <= BYTES,
                "ownership callback receives a structurally bounded range");
        self.calls.set(self.calls.get() + 1);
        self.start.set(range.start);
        self.end.set(range.end);
        self.permit && if range.start <= 8 { range.end <= 8 }
            else { 16 <= range.start && range.end <= 24 }
    }
}

fn admitted(start: usize, end: usize, permit: bool) -> bool {
    let ordered = start as u128 <= end as u128;
    ordered && end as u128 <= BYTES as u128 && permit
        && (end as u128 <= 8 || (16 <= start as u128 && end as u128 <= 24))
}
