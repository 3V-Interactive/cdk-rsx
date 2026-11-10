use cdk_rsx_engine_minima::{Arena, BLOCK_BYTES, Collection, Error, NODE_BYTES, Result};
use cdk_rsx_platform::memory::Memory;
use std::{cell::RefCell, collections::BTreeMap, rc::Rc};

#[derive(Default)]
struct Observation {
    grows: Vec<u64>,
    reads: Vec<(u64, usize)>,
    writes: usize,
    fail_grow: bool,
    fail_write_on: Option<usize>,
}

/// Only nonzero bytes have backing. Large virtual/physical addresses exercise
/// real mapping arithmetic without allocating their payload address space.
struct SparseMemory {
    len: u64,
    limit: u64,
    bytes: BTreeMap<u64, u8>,
    observed: Rc<RefCell<Observation>>,
}
impl SparseMemory {
    fn fresh(limit: u64) -> (Self, Rc<RefCell<Observation>>) {
        let observed = Rc::new(RefCell::new(Observation::default()));
        (
            Self {
                len: 0,
                limit,
                bytes: BTreeMap::new(),
                observed: observed.clone(),
            },
            observed,
        )
    }
    fn check_range(&self, at: u64, len: usize) -> Result<()> {
        if at.checked_add(len as u64).is_none_or(|end| end > self.len) {
            Err(Error::Bounds)
        } else {
            Ok(())
        }
    }
}
// SAFETY: this value exclusively owns its initialized sparse byte image. Shared
// counters/fault controls cannot mutate bytes. Failed mutations require abort
// and disposal or complete host restoration, as for the production provider.
unsafe impl Memory for SparseMemory {
    fn len(&self) -> u64 {
        self.len
    }
    fn grow_to(&mut self, bytes: u64) -> Result<()> {
        self.observed.borrow_mut().grows.push(bytes);
        if bytes > self.limit {
            return Err(Error::Capacity);
        }
        self.len = self.len.max(bytes);
        if self.observed.borrow().fail_grow {
            Err(Error::InvalidInput("injected sparse growth"))
        } else {
            Ok(())
        }
    }
    fn read(&self, at: u64, out: &mut [u8]) -> Result<()> {
        self.check_range(at, out.len())?;
        self.observed.borrow_mut().reads.push((at, out.len()));
        for (index, byte) in out.iter_mut().enumerate() {
            *byte = self.bytes.get(&(at + index as u64)).copied().unwrap_or(0);
        }
        Ok(())
    }
    fn write(&mut self, at: u64, bytes: &[u8]) -> Result<()> {
        self.check_range(at, bytes.len())?;
        for (index, byte) in bytes.iter().copied().enumerate() {
            let at = at + index as u64;
            if byte == 0 {
                self.bytes.remove(&at);
            } else {
                self.bytes.insert(at, byte);
            }
        }
        let mut observed = self.observed.borrow_mut();
        observed.writes += 1;
        if observed.fail_write_on == Some(observed.writes) {
            Err(Error::InvalidInput("injected sparse write"))
        } else {
            Ok(())
        }
    }
}

#[test]
fn large_linear_growth_uses_one_physical_grow_and_preserves_high_addresses_on_reopen() {
    const FOUR_GIB: u64 = 1 << 32;
    let logical = FOUR_GIB + 2 * BLOCK_BYTES;
    let (memory, observed) = SparseMemory::fresh(logical + BLOCK_BYTES);
    let arena = Arena::format(memory).unwrap();
    let root = arena.root();
    let mut linear = arena.hylix_memory();
    observed.borrow_mut().grows.clear();

    linear.grow_to(logical - 7).unwrap();
    assert_eq!(linear.len(), logical);
    assert_eq!(observed.borrow().grows, vec![logical + BLOCK_BYTES]);
    assert_eq!(root.allocated_blocks(), logical / BLOCK_BYTES);
    for bytes in [0, 1, logical - 1, logical] {
        linear.grow_to(bytes).unwrap();
    }
    assert_eq!(observed.borrow().grows, vec![logical + BLOCK_BYTES]);

    // The first range crosses physical 4 GiB, the second virtual 4 GiB.
    let addresses = [FOUR_GIB - BLOCK_BYTES - 7, FOUR_GIB - 7, logical - 32];
    for (index, at) in addresses.into_iter().enumerate() {
        let mut zero = [255; 32];
        linear.read(at, &mut zero).unwrap();
        assert_eq!(zero, [0; 32]);
        linear.write(at, &[31 + index as u8; 32]).unwrap();
    }
    observed.borrow_mut().reads.clear();
    let mut bytes = [0; 32];
    linear.read(addresses[0], &mut bytes).unwrap();
    assert_eq!(bytes, [31; 32]);
    assert_eq!(
        observed.borrow().reads,
        vec![(FOUR_GIB - 7, 7), (FOUR_GIB, 25)]
    );
    assert!(arena.with_memory(|memory| memory.bytes.len() < 256));

    drop(linear);
    let memory = arena.into_memory().unwrap();
    let arena = Arena::open(memory, root).unwrap();
    let linear = arena.hylix_memory();
    assert_eq!(linear.len(), logical);
    for (index, at) in addresses.into_iter().enumerate() {
        linear.read(at, &mut bytes).unwrap();
        assert_eq!(bytes, [31 + index as u8; 32]);
    }
}

#[test]
fn fragmented_reuse_and_fresh_growth_form_one_zeroed_exclusive_contiguous_image() {
    let (memory, observed) = SparseMemory::fresh(16 * BLOCK_BYTES);
    let mut arena = Arena::format(memory).unwrap();
    let root = arena.root();
    let mut left = Collection::new(&mut arena).unwrap();
    left.ensure_nodes(&mut arena, 16).unwrap(); // physical 1
    let mut survivor = Collection::new(&mut arena).unwrap();
    survivor.ensure_nodes(&mut arena, 16).unwrap(); // physical 2
    survivor.write_at(&mut arena, 0, &[59; 32]).unwrap();
    let mut right = Collection::new(&mut arena).unwrap();
    right.ensure_nodes(&mut arena, 32).unwrap(); // physical 3, 4
    for collection in [&left, &right] {
        for at in (0..collection.block_count() as u64 * BLOCK_BYTES).step_by(NODE_BYTES) {
            collection.write_at(&mut arena, at, &[71; 4]).unwrap();
            collection
                .write_at(&mut arena, at + NODE_BYTES as u64 - 4, &[73; 4])
                .unwrap();
        }
    }
    let mut linear = arena.hylix_memory();
    linear.grow_to(BLOCK_BYTES).unwrap(); // physical 5
    linear.write(0, &[79; 32]).unwrap();
    drop(left);
    drop(right); // free prefix: physical 4, 3, 1
    observed.borrow_mut().grows.clear();

    linear.grow_to(3 * BLOCK_BYTES).unwrap(); // reuse 4, 3 without physical growth
    assert!(observed.borrow().grows.is_empty());
    linear.grow_to(5 * BLOCK_BYTES - 1).unwrap(); // reuse 1; fresh 6
    assert_eq!(observed.borrow().grows, vec![7 * BLOCK_BYTES]);
    assert_eq!(root.allocated_blocks(), 6);
    let mut block = vec![255; BLOCK_BYTES as usize];
    observed.borrow_mut().reads.clear();
    for page in 1..5 {
        linear.read(page * BLOCK_BYTES, &mut block).unwrap();
        assert!(block.iter().all(|byte| *byte == 0));
    }
    assert_eq!(
        observed.borrow().reads,
        vec![
            (4 * BLOCK_BYTES, BLOCK_BYTES as usize),
            (3 * BLOCK_BYTES, BLOCK_BYTES as usize),
            (BLOCK_BYTES, BLOCK_BYTES as usize),
            (6 * BLOCK_BYTES, BLOCK_BYTES as usize),
        ]
    );
    linear.write(2 * BLOCK_BYTES - 5, &[83; 32]).unwrap();
    let mut bytes = [0; 32];
    linear.read(2 * BLOCK_BYTES - 5, &mut bytes).unwrap();
    assert_eq!(bytes, [83; 32]);
    linear.read(0, &mut bytes).unwrap();
    assert_eq!(bytes, [79; 32]);
    survivor.read_at(&arena, 0, &mut bytes).unwrap();
    assert_eq!(bytes, [59; 32]);

    observed.borrow_mut().reads.clear();
    let writes = observed.borrow().writes;
    for at in [linear.len() - 1, linear.len(), u64::MAX] {
        assert_eq!(linear.read(at, &mut [0; 2]), Err(Error::Bounds));
        assert_eq!(linear.write(at, &[0; 2]), Err(Error::Bounds));
    }
    assert!(observed.borrow().reads.is_empty());
    assert_eq!(observed.borrow().writes, writes);
    linear.read(linear.len(), &mut []).unwrap();
    linear.write(linear.len(), &[]).unwrap();

    // Interleaved Minima growth cannot consume any saved Hylix mapping.
    let mut next = Collection::new(&mut arena).unwrap();
    next.ensure_nodes(&mut arena, 16).unwrap(); // physical 7
    next.write_at(&mut arena, 0, &[89; 32]).unwrap();
    assert_eq!(
        observed.borrow().grows,
        vec![7 * BLOCK_BYTES, 8 * BLOCK_BYTES]
    );
    drop(linear);
    let memory = arena.into_memory().unwrap();
    let arena = Arena::open(memory, root).unwrap();
    let linear = arena.hylix_memory();
    linear.read(2 * BLOCK_BYTES - 5, &mut bytes).unwrap();
    assert_eq!(bytes, [83; 32]);
    survivor.read_at(&arena, 0, &mut bytes).unwrap();
    assert_eq!(bytes, [59; 32]);
    next.read_at(&arena, 0, &mut bytes).unwrap();
    assert_eq!(bytes, [89; 32]);
}

#[test]
fn failed_physical_growth_traps_before_publishing_new_mappings_or_slots() {
    let (memory, observed) = SparseMemory::fresh(32 * BLOCK_BYTES);
    let arena = Arena::format(memory).unwrap();
    let root = arena.root();
    let mut linear = arena.hylix_memory();
    linear.grow_to(BLOCK_BYTES).unwrap();
    observed.borrow_mut().fail_grow = true;
    let failure = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        linear.grow_to(17 * BLOCK_BYTES)
    }));
    assert_eq!(
        failure.unwrap_err().downcast_ref::<Error>(),
        Some(&Error::InvalidInput("injected sparse growth"))
    );
    assert_eq!(linear.len(), BLOCK_BYTES);
    assert_eq!(root.allocated_blocks(), 1);
    assert_eq!(arena.with_memory(Memory::len), 18 * BLOCK_BYTES);
    // Diagnostic inspection only: dispose the complete native image now. IC
    // rollback restores physical bytes and retained metadata together.
}

#[test]
fn failure_while_clearing_a_reused_block_traps_without_admitting_that_mapping() {
    let (memory, observed) = SparseMemory::fresh(8 * BLOCK_BYTES);
    let mut arena = Arena::format(memory).unwrap();
    let mut retired = Collection::new(&mut arena).unwrap();
    retired.ensure_nodes(&mut arena, 32).unwrap();
    retired.write_at(&mut arena, 0, &[97; 32]).unwrap();
    drop(retired);
    let mut linear = arena.hylix_memory();
    // Allow one reused block to clear and publish, then fail in the next one.
    let writes = observed.borrow().writes;
    observed.borrow_mut().fail_write_on = Some(writes + 17);
    observed.borrow_mut().grows.clear();
    let failure = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        linear.grow_to(2 * BLOCK_BYTES)
    }));
    assert_eq!(
        failure.unwrap_err().downcast_ref::<Error>(),
        Some(&Error::InvalidInput("injected sparse write"))
    );
    assert_eq!(linear.len(), BLOCK_BYTES);
    assert!(observed.borrow().grows.is_empty());
    // The admitted prefix is not a recoverable partial commit. Dispose this
    // complete native image; a host must restore its entire pre-call snapshot.
}

#[test]
fn unrepresentable_growth_and_exact_physical_cap_refusal_trap() {
    for requested in [3 * BLOCK_BYTES, u64::MAX] {
        let (memory, observed) = SparseMemory::fresh(3 * BLOCK_BYTES);
        let arena = Arena::format(memory).unwrap();
        let root = arena.root();
        let mut linear = arena.hylix_memory();
        linear.grow_to(2 * BLOCK_BYTES).unwrap(); // includes reserved physical zero
        observed.borrow_mut().grows.clear();
        let failure =
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| linear.grow_to(requested)));
        assert_eq!(
            failure.unwrap_err().downcast_ref::<Error>(),
            Some(&Error::Capacity)
        );
        assert_eq!(linear.len(), 2 * BLOCK_BYTES);
        assert_eq!(root.allocated_blocks(), 2);
        assert_eq!(arena.with_memory(Memory::len), 3 * BLOCK_BYTES);
        assert_eq!(
            observed.borrow().grows.len(),
            usize::from(requested != u64::MAX)
        );
        // Dispose each faulted native image rather than continuing an aborted call.
    }
}
