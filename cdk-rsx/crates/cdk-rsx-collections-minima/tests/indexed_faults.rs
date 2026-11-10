use cdk_rsx_collections_minima::{
    Arena, BitmapSet, Error, FixedVec, FrozenPrefixSums, NodeBuffer, Result, SlotArena,
};
use cdk_rsx_platform::memory::{Memory, VecMemory};
use std::{
    cell::Cell,
    panic::{AssertUnwindSafe, catch_unwind},
    rc::Rc,
};

#[derive(Default)]
struct Faults {
    read_after: Cell<Option<usize>>,
    write_after: Cell<Option<usize>>,
    writes: Cell<usize>,
}
impl Faults {
    fn rejects(counter: &Cell<Option<usize>>) -> bool {
        match counter.get() {
            None => false,
            Some(0) => true,
            Some(n) => {
                counter.set(Some(n - 1));
                false
            }
        }
    }
}
struct FaultMemory {
    memory: VecMemory,
    faults: Rc<Faults>,
}
// SAFETY: this backend owns its bytes uniquely. Shared controls can reject an
// operation but cannot alter bytes. Arena turns mutation failures into aborts.
unsafe impl Memory for FaultMemory {
    fn len(&self) -> u64 {
        self.memory.len()
    }
    fn grow_to(&mut self, end: u64) -> Result<()> {
        self.memory.grow_to(end)
    }
    fn read(&self, at: u64, out: &mut [u8]) -> Result<()> {
        if Faults::rejects(&self.faults.read_after) {
            return Err(Error::Capacity);
        }
        self.memory.read(at, out)
    }
    fn write(&mut self, at: u64, input: &[u8]) -> Result<()> {
        self.faults.writes.set(self.faults.writes.get() + 1);
        if Faults::rejects(&self.faults.write_after) {
            return Err(Error::Capacity);
        }
        self.memory.write(at, input)
    }
}
fn setup(faults: Rc<Faults>) -> Arena<FaultMemory> {
    Arena::format(FaultMemory {
        memory: VecMemory::new(),
        faults,
    })
    .unwrap()
}

#[test]
fn slot_slice_reads_reject_before_mutation_and_late_writes_abort() {
    let faults = Rc::new(Faults::default());
    let mut arena = setup(faults.clone());
    let mut buffer = NodeBuffer::new();
    let mut w = buffer.workspace();
    let mut slots = SlotArena::<u64>::new(&mut arena).unwrap();
    let ids = slots
        .allocate_from_slice(&mut arena, &[1, 2], &mut w)
        .unwrap();
    for id in &ids {
        slots.remove(&mut arena, *id, &mut w).unwrap();
    }
    let writes = faults.writes.get();
    faults.read_after.set(Some(1));
    assert_eq!(
        slots.allocate_from_slice(&mut arena, &[3, 4], &mut w),
        Err(Error::Capacity)
    );
    assert_eq!(faults.writes.get(), writes);
    assert_eq!(slots.len(), 0);
    faults.read_after.set(None);
    let new = slots
        .allocate_from_slice(&mut arena, &[3, 4], &mut w)
        .unwrap();
    assert_eq!(
        (new[0].index(), new[1].index()),
        (ids[1].index(), ids[0].index())
    );
    let outcome = catch_unwind(AssertUnwindSafe(move || {
        let mut slots = SlotArena::<u64>::new(&mut arena).unwrap();
        faults.write_after.set(Some(1));
        let _ = slots.allocate_from_slice(&mut arena, &[7; 171], &mut w);
        panic!("partial slot slice write returned");
    }));
    assert_eq!(
        outcome.unwrap_err().downcast_ref::<Error>(),
        Some(&Error::Capacity)
    );
}

#[test]
fn vector_and_prefix_partial_backend_writes_abort_instead_of_returning() {
    for prefix in [false, true] {
        let faults = Rc::new(Faults::default());
        let outcome = catch_unwind(AssertUnwindSafe({
            let faults = faults.clone();
            move || {
                let mut arena = setup(faults.clone());
                let mut buffer = NodeBuffer::new();
                let mut workspace = buffer.workspace();
                if prefix {
                    faults.write_after.set(Some(1));
                    let _ = FrozenPrefixSums::from_slice(&mut arena, &[1; 1205], &mut workspace);
                } else {
                    let mut values = FixedVec::<u64>::new(&mut arena).unwrap();
                    values
                        .extend_from_slice(&mut arena, &[1; 1024], &mut workspace)
                        .unwrap();
                    faults.write_after.set(Some(1));
                    let _ = values.set_slice(&mut arena, 509, &[9; 32], &mut workspace);
                }
                panic!("a backend mutation failure returned");
            }
        }));
        assert_eq!(
            outcome.unwrap_err().downcast_ref::<Error>(),
            Some(&Error::Capacity)
        );
        assert_eq!(faults.write_after.get(), Some(0));
        // The complete native fixture was discarded while unwinding. Catching
        // panic is not rollback; no partially changed image is used afterward.
    }
}

#[test]
fn fresh_bitmap_insert_still_aborts_on_its_first_changed_byte_failure() {
    let faults = Rc::new(Faults::default());
    let outcome = catch_unwind(AssertUnwindSafe(move || {
        let mut arena = setup(faults.clone());
        let mut buffer = NodeBuffer::new();
        let mut workspace = buffer.workspace();
        let mut set = BitmapSet::new(&mut arena, 100).unwrap();
        faults.write_after.set(Some(0));
        let _ = set.insert(&mut arena, 17, &mut workspace);
        panic!("a backend mutation failure returned");
    }));
    assert_eq!(
        outcome.unwrap_err().downcast_ref::<Error>(),
        Some(&Error::Capacity)
    );
}

#[test]
fn grouped_bitmap_read_failure_after_a_changed_group_aborts() {
    let faults = Rc::new(Faults::default());
    let outcome = catch_unwind(AssertUnwindSafe({
        let faults = faults.clone();
        move || {
            let mut arena = setup(faults.clone());
            let mut buffer = NodeBuffer::new();
            let mut workspace = buffer.workspace();
            let mut set = BitmapSet::new(&mut arena, 100_000).unwrap();
            set.insert(&mut arena, 0, &mut workspace).unwrap();
            faults.read_after.set(Some(1));
            let writes = faults.writes.get();
            let _ = set.insert_grouped(&mut arena, &[1, 32_768], &mut workspace);
            assert!(faults.writes.get() > writes);
            panic!("a partial grouped bitmap mutation returned");
        }
    }));
    let failure = outcome.unwrap_err();
    assert!(
        failure
            .downcast_ref::<String>()
            .is_some_and(|message| { message.starts_with("bitmap grouped mutation read") }),
        "expected a mutation-read abort"
    );
    assert_eq!(faults.read_after.get(), Some(0));
}

#[test]
fn slot_and_prefix_batch_read_errors_preserve_unvisited_output() {
    let faults = Rc::new(Faults::default());
    let mut arena = setup(faults.clone());
    let mut buffer = NodeBuffer::new();
    let mut workspace = buffer.workspace();
    let mut slots = SlotArena::<u64>::new(&mut arena).unwrap();
    let ids: Vec<_> = (0..171)
        .map(|i| slots.allocate(&mut arena, &i, &mut workspace).unwrap())
        .collect();
    let sums = FrozenPrefixSums::from_slice(&mut arena, &[1; 1205], &mut workspace).unwrap();
    faults.read_after.set(Some(1));
    let mut visited = Vec::new();
    assert_eq!(
        slots.get_many(
            &arena,
            &[ids[0], ids[170]],
            |id, value| {
                visited.push((id.index(), value));
                true
            },
            &mut workspace
        ),
        Err(Error::Capacity)
    );
    assert_eq!(visited, [(0, Some(0))]);
    faults.read_after.set(Some(1));
    let mut out = [99; 3];
    assert_eq!(
        sums.prefix_many(&arena, &[1, 2, 513], &mut out, &mut workspace),
        Err(Error::Capacity)
    );
    assert_eq!(out, [1, 2, 99]);
    // Read failures do not mutate persistent bytes and may be returned. Earlier
    // successful batch visits/output are retained; later groups stay untouched.
}
