use cdk_rsx_engine_minima::{
    Arena, BLOCK_BYTES, Collection, CollectionId, Error, Fixed, Result, Storage,
};
use cdk_rsx_platform::memory::{Memory, VecMemory};
use std::{cell::RefCell, rc::Rc};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Access {
    Read(u64, usize),
    Write(u64, usize),
    Grow(u64),
}
struct Observed {
    bytes: VecMemory,
    accesses: Rc<RefCell<Vec<Access>>>,
}
impl Observed {
    fn new() -> (Self, Rc<RefCell<Vec<Access>>>) {
        let accesses = Rc::new(RefCell::new(Vec::new()));
        (
            Self {
                bytes: VecMemory::new(),
                accesses: accesses.clone(),
            },
            accesses,
        )
    }
}
// SAFETY: Observed owns its Memory exclusively; the shared observation exposes
// only an access ledger, never the underlying bytes or ownership capability.
unsafe impl Memory for Observed {
    fn len(&self) -> u64 {
        self.bytes.len()
    }
    fn grow_to(&mut self, bytes: u64) -> Result<()> {
        self.accesses.borrow_mut().push(Access::Grow(bytes));
        self.bytes.grow_to(bytes)
    }
    fn read(&self, at: u64, out: &mut [u8]) -> Result<()> {
        self.accesses.borrow_mut().push(Access::Read(at, out.len()));
        self.bytes.read(at, out)
    }
    fn write(&mut self, at: u64, bytes: &[u8]) -> Result<()> {
        self.accesses
            .borrow_mut()
            .push(Access::Write(at, bytes.len()));
        self.bytes.write(at, bytes)
    }
}

#[test]
fn block_outliving_collection_keeps_slot_but_loses_owner_permission() {
    let (memory, accesses) = Observed::new();
    let mut arena = Arena::format(memory).unwrap();
    let root = arena.root();
    let owner = Collection::new(&mut arena).unwrap();
    let old_id = owner.identity();
    let block = arena.allocate(old_id).unwrap();
    let offset = block.offset();
    let generation = block.generation();
    arena.write(block.borrow(), 0, &[93]).unwrap();
    accesses.borrow_mut().clear();
    drop(owner);
    assert_eq!(root.allocated_blocks(), 1);
    assert!(accesses.borrow().is_empty());

    let replacement = Collection::new(&mut arena).unwrap();
    let new_id = replacement.identity();
    assert_ne!(old_id, new_id);
    let mut old_bytes = [0; CollectionId::WIDTH];
    let mut new_bytes = [0; CollectionId::WIDTH];
    old_id.encode(&mut old_bytes);
    new_id.encode(&mut new_bytes);
    assert_eq!(&old_bytes[..16], &new_bytes[..16]);
    assert_eq!(
        u64::decode(&new_bytes[16..]).unwrap(),
        u64::decode(&old_bytes[16..]).unwrap() + 1
    );
    assert_eq!(
        arena.read(block.borrow(), 0, &mut [0]),
        Err(Error::InvalidInput("retired Minima owner"))
    );
    assert_eq!(
        arena.write(block.borrow(), 0, &[1]),
        Err(Error::InvalidInput("retired Minima owner"))
    );
    assert!(accesses.borrow().is_empty());

    // Owner reuse alone cannot release an outstanding Block's physical slot.
    let other = arena.allocate(new_id).unwrap();
    assert_ne!(offset, other.offset());
    drop(block);
    let reused = arena.allocate(new_id).unwrap();
    assert_eq!(offset, reused.offset());
    assert_eq!(generation + 1, reused.generation());
    let mut byte = [255];
    arena.read(reused.borrow(), 0, &mut byte).unwrap();
    assert_eq!(byte, [0]);
    drop(reused);
    drop(other);
    assert_eq!(root.allocated_blocks(), 0);
}

#[test]
fn decoded_nonowning_ids_cannot_bypass_domain_owner_or_generation_checks() {
    let (memory, accesses) = Observed::new();
    let mut arena = Arena::format(memory).unwrap();
    let owner = Collection::new(&mut arena).unwrap();
    let id = owner.identity();
    let block = arena.allocate(id).unwrap();
    let mut encoded = [0; CollectionId::WIDTH];
    id.encode(&mut encoded);
    accesses.borrow_mut().clear();
    for field in [0, 8, 16] {
        let mut altered = encoded;
        altered[field..field + 8].copy_from_slice(&u64::MAX.to_le_bytes());
        let forged = CollectionId::decode(&altered).unwrap();
        assert!(arena.validate(forged).is_err());
        assert!(arena.allocate(forged).is_err());
    }
    assert!(accesses.borrow().is_empty());
    // Only the genuine owning borrow grants byte access. No decoded identity
    // can replace its private canonical root, owner or physical Page.
    arena.write(block.borrow(), 0, &[71]).unwrap();
    let mut byte = [0];
    arena.read(block.borrow(), 0, &mut byte).unwrap();
    assert_eq!(byte, [71]);
}

#[test]
fn direct_block_access_checks_foreign_authority_and_range_before_io() {
    let (memory, accesses) = Observed::new();
    let mut arena = Arena::format(memory).unwrap();
    let owner = Collection::new(&mut arena).unwrap();
    let id = owner.identity();
    let block = arena.allocate(id).unwrap();
    let (foreign_memory, foreign_accesses) = Observed::new();
    let mut foreign = Arena::format(foreign_memory).unwrap();
    let _foreign_owner = Collection::new(&mut foreign).unwrap();
    accesses.borrow_mut().clear();
    foreign_accesses.borrow_mut().clear();
    assert!(foreign.read(block.borrow(), 0, &mut [0]).is_err());
    assert!(foreign.write(block.borrow(), 0, &[0]).is_err());
    for at in [BLOCK_BYTES, u64::MAX] {
        assert_eq!(arena.read(block.borrow(), at, &mut [0]), Err(Error::Bounds));
        assert_eq!(arena.write(block.borrow(), at, &[0]), Err(Error::Bounds));
    }
    assert!(accesses.borrow().is_empty());
    assert!(foreign_accesses.borrow().is_empty());
}

#[test]
fn collection_access_rejects_foreign_root_and_entire_bad_range_before_io() {
    let (memory, accesses) = Observed::new();
    let mut arena = Arena::format(memory).unwrap();
    let mut collection = Collection::new(&mut arena).unwrap();
    collection.ensure_nodes(&mut arena, 17).unwrap();
    let (foreign_memory, foreign_accesses) = Observed::new();
    let mut foreign = Arena::format(foreign_memory).unwrap();
    accesses.borrow_mut().clear();
    foreign_accesses.borrow_mut().clear();

    assert!(collection.read_at(&foreign, 0, &mut [0]).is_err());
    assert!(collection.write_at(&mut foreign, 0, &[0]).is_err());
    assert!(collection.read_at(&foreign, 0, &mut []).is_err());
    assert!(collection.write_at(&mut foreign, 0, &[]).is_err());
    let end = 2 * BLOCK_BYTES;
    for (at, length) in [(end, 1), (end - 1, 2), (u64::MAX, 2)] {
        assert_eq!(
            collection.read_at(&arena, at, &mut vec![0; length]),
            Err(Error::Bounds)
        );
        assert_eq!(
            collection.write_at(&mut arena, at, &vec![0; length]),
            Err(Error::Bounds)
        );
    }
    assert!(accesses.borrow().is_empty());
    assert!(foreign_accesses.borrow().is_empty());

    collection
        .write_at(&mut arena, BLOCK_BYTES - 2, &[7, 8, 9, 10])
        .unwrap();
    let mut bytes = [0; 4];
    collection
        .read_at(&arena, BLOCK_BYTES - 2, &mut bytes)
        .unwrap();
    assert_eq!(bytes, [7, 8, 9, 10]);
    let a = accesses.borrow();
    assert_eq!(a.len(), 4);
    assert!(
        a.iter()
            .all(|access| matches!(access, Access::Read(_, 2) | Access::Write(_, 2)))
    );
}

#[test]
fn borrowed_acquisition_rejects_foreign_root_before_growing_or_zeroing() {
    let (memory, accesses) = Observed::new();
    let mut arena = Arena::format(memory).unwrap();
    let collection = Collection::new(&mut arena).unwrap();
    let (foreign_memory, foreign_accesses) = Observed::new();
    let mut foreign = Arena::format(foreign_memory).unwrap();
    accesses.borrow_mut().clear();
    foreign_accesses.borrow_mut().clear();
    assert!(matches!(
        foreign.allocate_collection(&collection),
        Err(Error::InvalidInput("foreign Minima storage"))
    ));
    let mut collection = collection;
    assert_eq!(
        foreign.grow_collection(&mut collection, 3),
        Err(Error::InvalidInput("foreign Minima storage"))
    );
    assert_eq!(arena.root().allocated_blocks(), 0);
    assert_eq!(foreign.root().allocated_blocks(), 0);
    assert!(accesses.borrow().is_empty());
    assert!(foreign_accesses.borrow().is_empty());
}

#[test]
fn bulk_growth_acquires_one_exact_fresh_extent_and_never_grows_for_owned_capacity() {
    let (memory, accesses) = Observed::new();
    let mut arena = Arena::format(memory).unwrap();
    let root = arena.root();
    let mut collection = Collection::new(&mut arena).unwrap();
    accesses.borrow_mut().clear();
    collection.ensure_nodes(&mut arena, 37 * 16).unwrap();
    assert_eq!(*accesses.borrow(), [Access::Grow(38 * BLOCK_BYTES)]);
    assert_eq!(collection.block_count(), 37);
    assert_eq!(root.allocated_blocks(), 37);
    assert_eq!(arena.with_memory(Memory::len), 38 * BLOCK_BYTES);
    accesses.borrow_mut().clear();
    for capacity in [0, 1, 37 * 16] {
        collection.ensure_nodes(&mut arena, capacity).unwrap();
    }
    assert_eq!(collection.block_count(), 37);
    assert!(accesses.borrow().is_empty());
    let mut buffer = cdk_rsx_engine_minima::NodeBuffer::new();
    let mut workspace = buffer.workspace();
    for node in 0..37 * 16 {
        workspace.bytes_mut().fill(0xa5);
        assert!(
            collection
                .read_node(&arena, node, &mut workspace)
                .unwrap()
                .iter()
                .all(|byte| *byte == 0)
        );
    }
    drop(collection);
    assert_eq!(root.allocated_blocks(), 0);
}

#[test]
fn mixed_bulk_growth_reuses_only_free_blocks_and_zeroes_every_reused_tail() {
    let (memory, accesses) = Observed::new();
    let mut arena = Arena::format(memory).unwrap();
    let root = arena.root();
    let mut old = Collection::new(&mut arena).unwrap();
    old.ensure_nodes(&mut arena, 2 * 16).unwrap();
    old.write_at(&mut arena, 0, &vec![0xa5; 2 * BLOCK_BYTES as usize])
        .unwrap();
    let mut neighbor = Collection::new(&mut arena).unwrap();
    neighbor.ensure_nodes(&mut arena, 1).unwrap();
    neighbor.write_at(&mut arena, 0, &[99]).unwrap();
    drop(old);
    let mut replacement = Collection::new(&mut arena).unwrap();
    accesses.borrow_mut().clear();
    replacement.ensure_nodes(&mut arena, 4 * 16).unwrap();
    assert_eq!(
        accesses
            .borrow()
            .iter()
            .filter_map(|access| {
                if let Access::Grow(end) = access {
                    Some(*end)
                } else {
                    None
                }
            })
            .collect::<Vec<_>>(),
        [6 * BLOCK_BYTES]
    );
    assert_eq!(root.allocated_blocks(), 5);
    assert_eq!(arena.with_memory(Memory::len), 6 * BLOCK_BYTES);
    let mut bytes = vec![0xff; 4 * BLOCK_BYTES as usize];
    replacement.read_at(&arena, 0, &mut bytes).unwrap();
    assert!(bytes.iter().all(|byte| *byte == 0));
    let mut byte = [0];
    neighbor.read_at(&arena, 0, &mut byte).unwrap();
    assert_eq!(byte, [99]);
    drop(replacement);
    drop(neighbor);
    assert_eq!(root.allocated_blocks(), 0);
}

#[test]
fn single_and_split_ranges_preserve_bytes_and_calls_across_nonadjacent_pages() {
    let (memory, accesses) = Observed::new();
    let mut arena = Arena::format(memory).unwrap();
    let root = arena.root();
    let mut collection = Collection::new(&mut arena).unwrap();
    collection.ensure_nodes(&mut arena, 1).unwrap();
    let mut neighbor = Collection::new(&mut arena).unwrap();
    neighbor.ensure_nodes(&mut arena, 1).unwrap();
    neighbor.write_at(&mut arena, 0, &[99]).unwrap();
    collection.ensure_nodes(&mut arena, 3 * 16).unwrap();
    let end = 3 * BLOCK_BYTES;
    let mut expected = vec![0; end as usize];
    for start in [
        0,
        1,
        BLOCK_BYTES - 1,
        BLOCK_BYTES,
        BLOCK_BYTES + 3,
        2 * BLOCK_BYTES - 3,
        end,
    ] {
        for length in [
            0,
            1,
            7,
            4096,
            BLOCK_BYTES as usize - 1,
            BLOCK_BYTES as usize + 1,
        ] {
            let values: Vec<_> = (0..length)
                .map(|i| (i as u8).wrapping_add(start as u8))
                .collect();
            accesses.borrow_mut().clear();
            let written = collection.write_at(&mut arena, start, &values);
            let valid = start + length as u64 <= end;
            if !valid {
                assert_eq!(written, Err(Error::Bounds));
                assert!(accesses.borrow().is_empty());
                continue;
            }
            written.unwrap();
            expected[start as usize..start as usize + length].copy_from_slice(&values);
            let calls = if length == 0 {
                0
            } else {
                (start % BLOCK_BYTES + length as u64).div_ceil(BLOCK_BYTES) as usize
            };
            assert_eq!(accesses.borrow().len(), calls);
            accesses.borrow_mut().clear();
            let mut actual = vec![0xa5; length];
            collection.read_at(&arena, start, &mut actual).unwrap();
            assert_eq!(actual, values);
            assert_eq!(accesses.borrow().len(), calls);
        }
    }
    let mut actual = vec![0; expected.len()];
    collection.read_at(&arena, 0, &mut actual).unwrap();
    assert_eq!(actual, expected);
    let mut byte = [0];
    neighbor.read_at(&arena, 0, &mut byte).unwrap();
    assert_eq!(byte, [99]);
    for start in [end + 1, u64::MAX] {
        accesses.borrow_mut().clear();
        assert_eq!(
            collection.read_at(&arena, start, &mut []),
            Err(Error::Bounds)
        );
        assert_eq!(
            collection.write_at(&mut arena, start, &[]),
            Err(Error::Bounds)
        );
        assert_eq!(
            collection.read_at(&arena, start, &mut [0]),
            Err(Error::Bounds)
        );
        assert_eq!(
            collection.write_at(&mut arena, start, &[0]),
            Err(Error::Bounds)
        );
        assert!(accesses.borrow().is_empty());
    }
    drop(collection);
    assert_eq!(root.allocated_blocks(), 1);
    drop(neighbor);
    assert_eq!(root.allocated_blocks(), 0);
}
