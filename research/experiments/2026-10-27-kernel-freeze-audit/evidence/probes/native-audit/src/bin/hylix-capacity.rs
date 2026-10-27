//! Native capacity probe, not an IC cost measurement or rollback simulator.
use cdk_rsx_engine_hylix::{Arena, Storage};
use cdk_rsx_platform::memory::{Memory, MemoryError, MemoryResult, VecMemory};
use std::panic::{AssertUnwindSafe, catch_unwind};

struct Capped {
    backing: VecMemory,
    limit: u64,
}
// SAFETY: one exclusive backing, faithful checked reads/writes and zeroed growth.
// A refused grow changes nothing. Arena aborts on a failed mutation; the probe
// observes the unwind and never resumes work with that Arena.
unsafe impl Memory for Capped {
    fn len(&self) -> u64 {
        self.backing.len()
    }
    fn grow_to(&mut self, len: u64) -> MemoryResult<()> {
        if len > self.limit {
            return Err(MemoryError::Capacity);
        }
        self.backing.grow_to(len)
    }
    fn read(&self, at: u64, bytes: &mut [u8]) -> MemoryResult<()> {
        self.backing.read(at, bytes)
    }
    fn write(&mut self, at: u64, bytes: &[u8]) -> MemoryResult<()> {
        self.backing.write(at, bytes)
    }
}
fn capped() -> Arena<Capped> {
    Arena::format(Capped { backing: VecMemory::new(), limit: 3 * 65_536 }, [9; 32]).unwrap()
}
fn main() {
    let mut arena = capped();
    let small = arena.allocate(60_000).unwrap();
    let first_water = arena.high_water().unwrap();
    arena.deallocate(small).unwrap();
    let reused = arena.allocate(60_000).unwrap();
    assert_eq!(reused.offset(), small.offset());
    assert_ne!(reused.generation(), small.generation());
    assert_eq!(arena.high_water().unwrap(), first_water);
    arena.deallocate(reused).unwrap();
    let cross_class_failed = catch_unwind(AssertUnwindSafe(|| arena.allocate(120_000))).is_err();
    assert!(cross_class_failed);
    // Do not use the failed Arena again: a native catch does not supply IC rollback.
    drop(arena);
    let mut fresh = capped();
    let large = fresh.allocate(120_000).unwrap();
    assert_eq!(fresh.len(large).unwrap(), 120_000);
    let mut shrink = Arena::format(VecMemory::new(), [10; 32]).unwrap();
    let large = shrink.allocate(1_000_000).unwrap();
    let before = shrink.high_water().unwrap();
    let tiny = shrink.resize(large, 8).unwrap();
    assert_eq!(tiny, large);
    assert_eq!(shrink.high_water().unwrap(), before);
    shrink.allocate(1_000_000).unwrap();
    println!("{{\"status\":\"PASS\",\"scope\":\"native capacity policy, not IC instructions\",\"cap_bytes\":196608,\"same_class_reuses\":true,\"small_phase_high_water\":{},\"cross_class_request\":120000,\"cross_class_failed_with_zero_live_blocks\":{},\"fresh_same_cap_accepts_request\":true,\"shrink_1m_to_8_keeps_identity_and_span\":true,\"shrink_high_water\":{},\"after_second_1m_high_water\":{}}}", first_water, cross_class_failed, before, shrink.high_water().unwrap());
}
