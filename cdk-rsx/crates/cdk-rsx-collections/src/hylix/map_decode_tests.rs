use super::*;
use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

#[derive(Clone, Copy, Debug, Default)]
struct Allocations {
    allocations: usize,
    bytes: usize,
    zeroed_bytes: usize,
    reallocations: usize,
}
thread_local! {
    static ALLOCATIONS: Cell<Option<Allocations>> = const { Cell::new(None) };
    static DECODES: Cell<usize> = const { Cell::new(0) };
    static ENCODES: Cell<usize> = const { Cell::new(0) };
    static RETAINS: Cell<usize> = const { Cell::new(0) };
    static RETIRES: Cell<usize> = const { Cell::new(0) };
}

struct ObservedAllocator;
#[global_allocator]
static ALLOCATOR: ObservedAllocator = ObservedAllocator;

fn record(change: impl FnOnce(&mut Allocations)) {
    let _ = ALLOCATIONS.try_with(|counts| {
        if let Some(mut current) = counts.get() {
            change(&mut current);
            counts.set(Some(current));
        }
    });
}
// SAFETY: every allocation operation is delegated unchanged to System. The
// thread-local counters allocate nothing and observe only the selected scope.
unsafe impl GlobalAlloc for ObservedAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let pointer = unsafe { System.alloc(layout) };
        record(|counts| {
            counts.allocations += 1;
            counts.bytes += layout.size();
        });
        pointer
    }
    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        let pointer = unsafe { System.alloc_zeroed(layout) };
        record(|counts| {
            counts.allocations += 1;
            counts.bytes += layout.size();
            counts.zeroed_bytes += layout.size();
        });
        pointer
    }
    unsafe fn dealloc(&self, pointer: *mut u8, layout: Layout) {
        unsafe { System.dealloc(pointer, layout) }
    }
    unsafe fn realloc(&self, pointer: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        let pointer = unsafe { System.realloc(pointer, layout, size) };
        record(|counts| counts.reallocations += 1);
        pointer
    }
}
fn measured<R>(run: impl FnOnce() -> R) -> (R, Allocations) {
    ALLOCATIONS.set(Some(Allocations::default()));
    let result = run();
    (result, ALLOCATIONS.take().unwrap())
}

fn block(offset: u64) -> Block {
    let mut bytes = [0; Block::SIZE];
    offset.encode(&mut bytes[..8]);
    1u64.encode(&mut bytes[8..]);
    Block::decode(&bytes).unwrap()
}

/// A checked provider that lends its already initialized bytes without doing
/// any transient allocation. Copied reads are counted separately from visits.
struct LoanedNode {
    bytes: std::vec::Vec<u8>,
    copied_bytes: Cell<usize>,
    visits: Cell<usize>,
    written_bytes: usize,
}
impl LoanedNode {
    fn new(count: usize, leaf: bool) -> Self {
        type Tree = Map<u64, u64>;
        // Poison unused slots: they are initialized storage, never live rows.
        let mut bytes = vec![0xa5; Tree::NODE_SIZE];
        (count as u16).encode(&mut bytes[..2]);
        bytes[2] = u8::from(leaf);
        if !leaf {
            for index in 0..=count {
                let at = Tree::children_at(count) + index * Block::SIZE;
                block(64 + index as u64 * 64).encode(&mut bytes[at..at + Block::SIZE]);
            }
        }
        for index in 0..count {
            let key_at = Tree::key_offset(index);
            let value_at = Tree::value_offset(count, index);
            (index as u64).encode(&mut bytes[key_at..key_at + 8]);
            (1000 + index as u64).encode(&mut bytes[value_at..value_at + 8]);
        }
        Self {
            bytes,
            copied_bytes: Cell::new(0),
            visits: Cell::new(0),
            written_bytes: 0,
        }
    }
    fn span(&self, address: Block, at: u64, len: usize) -> Result<&[u8]> {
        if address != block(16) {
            return Err(Error::Corrupt("observer block"));
        }
        let at = usize::try_from(at).map_err(|_| Error::Bounds)?;
        let end = at.checked_add(len).ok_or(Error::Bounds)?;
        self.bytes.get(at..end).ok_or(Error::Bounds)
    }
}
impl Storage for LoanedNode {
    fn frame_begin(&self, _: bool) -> Result<()> {
        Ok(())
    }
    fn frame_finish(&mut self) -> Result<()> {
        Ok(())
    }
    fn frame_discard(&self) {}
    fn allocate(&mut self, _: u64) -> Result<Block> {
        unreachable!()
    }
    fn deallocate(&mut self, _: Block) -> Result<()> {
        unreachable!()
    }
    fn resize(&mut self, _: Block, _: u64) -> Result<Block> {
        unreachable!()
    }
    fn len(&self, address: Block) -> Result<u64> {
        self.span(address, 0, 0)?;
        Ok(self.bytes.len() as u64)
    }
    fn read(&self, address: Block, at: u64, out: &mut [u8]) -> Result<()> {
        out.copy_from_slice(self.span(address, at, out.len())?);
        self.copied_bytes.set(self.copied_bytes.get() + out.len());
        Ok(())
    }
    fn read_with(
        &self,
        address: Block,
        at: u64,
        len: usize,
        visit: &mut dyn FnMut(&[u8]) -> Result<()>,
    ) -> Result<()> {
        let bytes = self.span(address, at, len)?;
        self.visits.set(self.visits.get() + 1);
        visit(bytes)
    }
    fn write(&mut self, address: Block, at: u64, bytes: &[u8]) -> Result<()> {
        self.span(address, at, bytes.len())?;
        let at = at as usize;
        self.bytes[at..at + bytes.len()].copy_from_slice(bytes);
        self.written_bytes += bytes.len();
        Ok(())
    }
}

#[test]
fn packed_live_rows_keep_keys_contiguous_and_spare_bytes_inert() {
    type Tree = Map<u64, u64>;
    let mut storage = LoanedNode::new(0, true);
    let mut node = Node {
        entries: vec![(7, 70), (11, 110), (29, 290)],
        children: vec![],
    };
    Tree::write_node(&mut storage, block(16), &node).unwrap();
    // This literal fixture is the format contract: three key scalars followed
    // by their three value scalars, with no child slots in the leaf prefix.
    let mut expected = vec![3, 0, 1, 0, 0, 0, 0, 0];
    for scalar in [7u64, 11, 29, 70, 110, 290] {
        expected.extend_from_slice(&scalar.to_le_bytes());
    }
    assert_eq!(storage.written_bytes, 56);
    assert_eq!(&storage.bytes[..56], expected);
    assert!(storage.bytes[56..].iter().all(|&byte| byte == 0xa5));
    let tree = Tree {
        root: block(16),
        len: node.entries.len() as u64,
        marker: PhantomData,
    };
    let found = tree
        .locate_by(&storage, &|key| key.cmp(&11))
        .unwrap()
        .unwrap();
    assert_eq!((found.0, found.2), (110, 40));
    assert_eq!(storage.visits.get(), 1);

    let (encoded, counts) = measured(|| Tree::read_encoded(&storage, block(16)));
    let encoded = encoded.unwrap();
    assert_eq!(encoded.bytes, expected);
    assert_eq!(counts.allocations, 1);
    assert_eq!(counts.bytes, 56);
    assert_eq!(counts.zeroed_bytes, 0);
    assert_eq!(storage.copied_bytes.get(), 0);
    assert_eq!(Tree::key_at(&encoded, 2).unwrap(), 29);
    assert_eq!(Tree::value_at(&encoded, 2).unwrap(), 290);

    node.children = (0..4).map(|index| block(64 + index * 64)).collect();
    storage.written_bytes = 0;
    Tree::write_node(&mut storage, block(16), &node).unwrap();
    expected[2] = 0;
    for child in &node.children {
        let mut bytes = [0; Block::SIZE];
        child.encode(&mut bytes);
        expected.extend_from_slice(&bytes);
    }
    assert_eq!(storage.written_bytes, 120);
    assert_eq!(&storage.bytes[..120], expected);
    let encoded = Tree::read_encoded(&storage, block(16)).unwrap();
    assert_eq!(encoded.bytes, expected);
    assert_eq!(Tree::child_at(&encoded, 3).unwrap(), Some(block(256)));
    let decoded = Tree::read_node(&storage, block(16)).unwrap();
    assert_eq!(decoded.entries, node.entries);
    assert_eq!(decoded.children, node.children);
}

#[test]
fn scoped_dense_decode_allocates_each_destination_once_without_copying_node_bytes() {
    type Tree = Map<u64, u64>;
    for leaf in [true, false] {
        let storage = LoanedNode::new(Tree::CAPACITY, leaf);
        let (node, counts) = measured(|| Tree::read_node(&storage, block(16)));
        let node = node.unwrap();
        eprintln!(
            "leaf={leaf}: {counts:?}, copied_bytes={}, scoped_visits={}",
            storage.copied_bytes.get(),
            storage.visits.get()
        );
        let children = if leaf { 0 } else { Tree::CAPACITY + 1 };
        assert_eq!(node.entries.len(), Tree::CAPACITY);
        assert_eq!(node.children.len(), children);
        for (index, &(key, value)) in node.entries.iter().enumerate() {
            assert_eq!((key, value), (index as u64, 1000 + index as u64));
        }
        assert_eq!(storage.copied_bytes.get(), 0);
        assert_eq!(storage.visits.get(), 1);
        assert_eq!(counts.allocations, if leaf { 1 } else { 2 });
        assert_eq!(
            counts.bytes,
            Tree::CAPACITY * core::mem::size_of::<(u64, u64)>()
                + children * core::mem::size_of::<Block>()
        );
        assert_eq!(counts.zeroed_bytes, 0);
        assert_eq!(counts.reallocations, 0);
    }
}

struct Observed(u64);
impl Codec for Observed {
    const __CODEC_POLICY: [u8; 32] = cdk_rsx_source_policy::source_policy!();
    const SIZE: usize = u64::SIZE;
    fn encode(&self, out: &mut [u8]) {
        ENCODES.set(ENCODES.get() + 1);
        self.0.encode(out);
    }
    fn decode(bytes: &[u8]) -> Result<Self> {
        DECODES.set(DECODES.get() + 1);
        let value = u64::decode(bytes)?;
        if !(1000..1031).contains(&value) {
            return Err(Error::Corrupt("unused map slot decoded"));
        }
        Ok(Self(value))
    }
}
// SAFETY: only the observer hooks have effects; the scalar owns no resources.
unsafe impl HylixValue for Observed {
    fn retain(&self, _: &mut dyn Storage) -> Result<()> {
        RETAINS.set(RETAINS.get() + 1);
        Ok(())
    }
    fn retire(self, storage: &mut dyn Storage) -> Result<()> {
        RETIRES.set(RETIRES.get() + 1);
        // A retirement hook may use the exclusive provider. It must never run
        // while a decoded node still holds a scoped read pin.
        let temporary = storage.allocate(1)?;
        storage.write(temporary, 0, &[9])?;
        storage.deallocate(temporary)
    }
}

#[test]
fn decoded_copies_ignore_unused_slots_and_never_change_ownership() {
    let storage = LoanedNode::new(5, true);
    DECODES.set(0);
    RETAINS.set(0);
    RETIRES.set(0);
    let node = Map::<u64, Observed>::read_node(&storage, block(16)).unwrap();
    assert_eq!(DECODES.get(), 5);
    assert_eq!(node.entries[4].1.0, 1004);
    drop(node);
    assert_eq!((RETAINS.get(), RETIRES.get()), (0, 0));
    let storage = LoanedNode::new(0, true);
    let (node, counts) = measured(|| Map::<u64, Observed>::read_node(&storage, block(16)));
    assert!(node.unwrap().entries.is_empty());
    assert_eq!(counts.allocations, 0);
    assert_eq!(DECODES.get(), 5);
}

#[test]
fn invalid_node_headers_are_rejected_before_decoding_or_allocating_rows() {
    type Tree = Map<u64, u64>;
    for (count, leaf) in [(Tree::CAPACITY + 1, 1), (0, 2)] {
        let mut storage = LoanedNode::new(0, true);
        (count as u16).encode(&mut storage.bytes[..2]);
        storage.bytes[2] = leaf;
        let (result, counts) = measured(|| Tree::read_node(&storage, block(16)));
        assert!(matches!(result, Err(Error::Corrupt("stable map node"))));
        assert_eq!(counts.allocations, 0);
        let (result, counts) = measured(|| Tree::read_encoded(&storage, block(16)));
        assert!(matches!(result, Err(Error::Corrupt("stable map node"))));
        assert_eq!(counts.allocations, 0);
    }
}

#[test]
fn presence_search_checks_headers_and_children_without_value_decodes() {
    type Tree = Map<u64, Observed>;
    DECODES.set(0);
    let storage = LoanedNode::new(5, true);
    let (found, counts) = measured(|| Tree::contains_from(&storage, block(16), &|key| key.cmp(&4)));
    assert!(found.unwrap());
    assert_eq!(counts.allocations, 0);
    assert_eq!(DECODES.get(), 0);
    assert_eq!(storage.visits.get(), 1);
    for (count, leaf) in [(Tree::CAPACITY + 1, 1), (0, 2)] {
        let mut storage = LoanedNode::new(0, true);
        (count as u16).encode(&mut storage.bytes[..2]);
        storage.bytes[2] = leaf;
        assert!(matches!(
            Tree::contains_from(&storage, block(16), &|key| key.cmp(&0)),
            Err(Error::Corrupt("stable map node"))
        ));
    }
    let mut storage = LoanedNode::new(0, false);
    Block::NULL.encode(&mut storage.bytes[NODE_HEADER..NODE_HEADER + Block::SIZE]);
    assert!(matches!(
        Tree::contains_from(&storage, block(16), &|key| key.cmp(&0)),
        Err(Error::Corrupt("stable map child"))
    ));
    assert_eq!(DECODES.get(), 0);
}

#[test]
fn key_ranges_match_model_without_decoding_or_changing_value_owners() {
    use cdk_rsx_engine_hylix::{Arena, using};
    use cdk_rsx_platform::memory::VecMemory;
    let mut arena = Arena::format(VecMemory::new(), [0x2a; 32]).unwrap();
    using(&mut arena, || {
        let mut map = Map::<u64, Observed>::new();
        let mut expected = std::collections::BTreeMap::new();
        for key in 0..600 {
            map.insert(key, Observed(1000 + key % 31));
            expected.insert(key, ());
        }
        DECODES.set(0);
        RETAINS.set(0);
        RETIRES.set(0);
        let ranges = [
            (Bound::Unbounded, Bound::Unbounded),
            (Bound::Included(31), Bound::Excluded(98)),
            (Bound::Excluded(31), Bound::Included(98)),
            (Bound::Included(599), Bound::Unbounded),
            (Bound::Included(600), Bound::Unbounded),
            (Bound::Unbounded, Bound::Excluded(0)),
            (Bound::Included(98), Bound::Included(31)),
        ];
        for range in ranges {
            let matches = |key: &u64| {
                let lower = match range.0 {
                    Bound::Unbounded => true,
                    Bound::Included(start) => *key >= start,
                    Bound::Excluded(start) => *key > start,
                };
                let upper = match range.1 {
                    Bound::Unbounded => true,
                    Bound::Included(end) => *key <= end,
                    Bound::Excluded(end) => *key < end,
                };
                lower && upper
            };
            let model = expected
                .keys()
                .filter(|key| matches(key))
                .copied()
                .collect::<std::vec::Vec<_>>();
            let mut keys = map.range_keys(range);
            assert_eq!(keys.size_hint(), (0, Some(map.len())));
            assert_eq!(
                keys.by_ref().map(|key| *key).collect::<std::vec::Vec<_>>(),
                model
            );
            assert!(keys.next().is_none());
        }
        assert_eq!(
            map.range_keys(17..)
                .take(3)
                .map(|key| *key)
                .collect::<std::vec::Vec<_>>(),
            [17, 18, 19]
        );
        assert_eq!((DECODES.get(), RETAINS.get(), RETIRES.get()), (0, 0, 0));
        // Opt-in specialization leaves existing value-validating paths intact.
        assert_eq!(map.range(..).take(3).count(), 3);
        assert_eq!(DECODES.get(), 3);
        assert_eq!(map.keys().take(3).count(), 3);
        assert_eq!(DECODES.get(), 6);
        map.clear();
        assert_eq!(RETIRES.get(), 600);
        Ok(())
    })
    .unwrap();
}

#[test]
fn key_ranges_check_headers_child_identities_and_live_allocation_bounds() {
    use cdk_rsx_engine_hylix::{Arena, using};
    use cdk_rsx_platform::memory::VecMemory;
    use std::panic::{AssertUnwindSafe, catch_unwind};
    type Tree = Map<u64, Observed>;
    let mut arena = Arena::format(VecMemory::new(), [0x2b; 32]).unwrap();
    using(&mut arena, || {
        DECODES.set(0);
        let mut encoded = LoanedNode::new(5, true).bytes;
        let check = |bytes: &[u8], short: bool, stale: bool| {
            let (map, live) = with_storage(|storage| {
                let root = storage.allocate(bytes.len() as u64)?;
                storage.write(root, 0, bytes)?;
                let live = if stale {
                    storage.deallocate(root)?;
                    let current = storage.allocate(bytes.len() as u64)?;
                    assert_eq!(current.offset(), root.offset());
                    assert_ne!(current.generation(), root.generation());
                    storage.write(current, 0, bytes)?;
                    current
                } else {
                    root
                };
                Ok((
                    Tree {
                        root,
                        len: 5,
                        marker: PhantomData,
                    },
                    live,
                ))
            })
            .unwrap();
            let error = catch_unwind(AssertUnwindSafe(|| map.range_keys(..).next())).unwrap_err();
            let error = error.downcast_ref::<Error>().unwrap();
            if short {
                assert!(matches!(error, Error::Bounds));
            }
            with_storage(|storage| storage.deallocate(live)).unwrap();
        };
        check(&encoded[..Tree::NODE_SIZE - 1], true, false);
        check(&encoded, false, true);
        for (count, leaf) in [(Tree::CAPACITY + 1, 1), (5, 2)] {
            (count as u16).encode(&mut encoded[..2]);
            encoded[2] = leaf;
            check(&encoded, false, false);
        }
        let mut branch = LoanedNode::new(1, false).bytes;
        let at = Tree::children_at(1);
        Block::NULL.encode(&mut branch[at..at + Block::SIZE]);
        check(&branch, false, false);
        assert_eq!(DECODES.get(), 0);
        Ok(())
    })
    .unwrap();
}

#[test]
fn key_spines_copy_only_keys_and_children_in_one_original_node_visit() {
    DECODES.set(0);
    for leaf in [true, false] {
        let storage = LoanedNode::new(5, leaf);
        let (node, counts) =
            measured(|| KeyIter::<u64, Observed>::read_encoded(&storage, block(16)));
        let node = node.unwrap();
        let end = Map::<u64, Observed>::key_offset(5);
        let children = if leaf { 0 } else { 6 * Block::SIZE };
        let mut expected = storage.bytes[..end].to_vec();
        let at = Map::<u64, Observed>::children_at(5);
        expected.extend_from_slice(&storage.bytes[at..at + children]);
        assert_eq!(node.bytes, expected);
        assert_eq!(counts.allocations, 1);
        assert_eq!(counts.bytes, end + children);
        assert_eq!(counts.zeroed_bytes, 0);
        assert_eq!(storage.visits.get(), 1);
        assert_eq!(storage.copied_bytes.get(), 0);
        assert_eq!(Map::<u64, ()>::key_at(&node, 4).unwrap(), 4);
        assert_eq!(
            Map::<u64, ()>::child_at(&node, 0).unwrap(),
            (!leaf).then(|| block(64))
        );
    }
    assert_eq!(DECODES.get(), 0);
}

#[test]
fn node_visits_preserve_live_generation_and_logical_bounds() {
    use cdk_rsx_engine_hylix::{Arena, using};
    use cdk_rsx_platform::memory::VecMemory;
    type Tree = Map<u64, u64>;
    let mut arena = Arena::format(VecMemory::new(), [0x29; 32]).unwrap();
    let encoded = LoanedNode::new(5, true);
    using(&mut arena, || {
        with_storage(|storage| {
            let old = storage.allocate(Tree::NODE_SIZE as u64)?;
            storage.write(old, 0, &encoded.bytes)?;
            assert_eq!(Tree::read_node(storage, old)?.entries.len(), 5);
            storage.deallocate(old)?;
            let current = storage.allocate(Tree::NODE_SIZE as u64)?;
            assert_eq!(old.offset(), current.offset());
            assert_ne!(old.generation(), current.generation());
            storage.write(current, 0, &encoded.bytes)?;
            assert!(Tree::read_node(storage, old).is_err());
            assert!(Tree::read_remove_node(storage, old).is_err());
            assert!(Tree::contains_from(storage, old, &|key| key.cmp(&4)).is_err());
            assert_eq!(Tree::read_node(storage, current)?.entries.len(), 5);
            let short = storage.allocate(Tree::NODE_SIZE as u64 - 1)?;
            storage.write(short, 0, &encoded.bytes[..Tree::NODE_SIZE - 1])?;
            assert!(matches!(
                Tree::read_node(storage, short),
                Err(Error::Bounds)
            ));
            assert!(matches!(
                Tree::read_remove_node(storage, short),
                Err(Error::Bounds)
            ));
            assert!(matches!(
                Tree::contains_from(storage, short, &|key| key.cmp(&4)),
                Err(Error::Bounds)
            ));
            storage.deallocate(short)?;
            storage.deallocate(current)
        })
    })
    .unwrap();
}

#[test]
fn decode_errors_release_provider_pins_without_changing_ownership() {
    use cdk_rsx_engine_hylix::{Arena, using};
    use cdk_rsx_platform::memory::VecMemory;
    type Tree = Map<u64, Observed>;
    let mut arena = Arena::format(VecMemory::new(), [0x2b; 32]).unwrap();
    RETAINS.set(0);
    RETIRES.set(0);
    using(&mut arena, || {
        with_storage(|storage| {
            let address = storage.allocate(Tree::NODE_SIZE as u64)?;
            let mut encoded = LoanedNode::new(5, false);
            let child_at = Tree::children_at(5);
            encoded.bytes[child_at..child_at + Block::SIZE].fill(0);
            storage.write(address, 0, &encoded.bytes)?;
            assert!(matches!(
                Tree::read_node(storage, address),
                Err(Error::Corrupt("stable map child"))
            ));
            assert!(matches!(
                Tree::read_remove_node(storage, address),
                Err(Error::Corrupt("stable map child"))
            ));

            // Repairing the same buffered node requires the failed read's pin
            // to have ended. A codec failure must end its loan in the same way.
            encoded = LoanedNode::new(5, true);
            let at = Tree::value_offset(5, 1);
            2000u64.encode(&mut encoded.bytes[at..at + u64::SIZE]);
            storage.write(address, 0, &encoded.bytes)?;
            assert!(matches!(
                Tree::read_node(storage, address),
                Err(Error::Corrupt("unused map slot decoded"))
            ));
            encoded = LoanedNode::new(5, true);
            storage.write(address, 0, &encoded.bytes)?;
            assert_eq!(Tree::read_node(storage, address)?.entries.len(), 5);
            assert_eq!((RETAINS.get(), RETIRES.get()), (0, 0));
            storage.deallocate(address)
        })
    })
    .unwrap();
}

#[test]
fn structural_reads_release_provider_loans_before_retirement_writes() {
    use cdk_rsx_engine_hylix::{Arena, using};
    use cdk_rsx_platform::memory::VecMemory;
    let mut arena = Arena::format(VecMemory::new(), [0x2a; 32]).unwrap();
    RETAINS.set(0);
    RETIRES.set(0);
    using(&mut arena, || {
        let mut tree = Map::new();
        for key in 0..1024u64 {
            assert!(tree.insert(key, Observed(1000 + key % 31)).is_none());
        }
        tree.clear();
        assert_eq!((RETAINS.get(), RETIRES.get()), (0, 1024));
        assert!(tree.is_empty());
        Ok(())
    })
    .unwrap();
}

#[test]
fn structural_insertion_moves_values_without_decoding_encoding_or_sharing_them() {
    use cdk_rsx_engine_hylix::{Arena, using};
    use cdk_rsx_platform::memory::VecMemory;
    let mut arena = Arena::format(VecMemory::new(), [0x31; 32]).unwrap();
    using(&mut arena, || {
        let mut tree = Map::new();
        RETAINS.set(0);
        RETIRES.set(0);
        // Reverse and interleaved keys exercise both plane shifts and splits
        // at different branch positions, including a multi-level root split.
        for key in (0..1024u64).map(|i| (i * 719) % 1024) {
            DECODES.set(0);
            ENCODES.set(0);
            assert!(tree.insert(key, Observed(1000 + key % 31)).is_none());
            assert_eq!(
                DECODES.get(),
                0,
                "inserting {key} decoded an unchanged value"
            );
            assert_eq!(
                ENCODES.get(),
                1,
                "inserting {key} encoded an unchanged value"
            );
            assert_eq!((RETAINS.get(), RETIRES.get()), (0, 0));
        }
        for (key, value) in tree.iter() {
            assert_eq!(value.0, 1000 + *key % 31);
        }
        DECODES.set(0);
        ENCODES.set(0);
        let removed = tree.insert(512, Observed(1017)).unwrap();
        assert_eq!(removed.0, 1000 + 512 % 31);
        assert_eq!((DECODES.get(), ENCODES.get()), (1, 1));
        assert_eq!((RETAINS.get(), RETIRES.get()), (0, 0));
        with_storage(|storage| removed.retire(storage))?;
        tree.clear();
        assert_eq!((RETAINS.get(), RETIRES.get()), (0, 1025));
        Ok(())
    })
    .unwrap();
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Padded(u64);
impl Codec for Padded {
    const __CODEC_POLICY: [u8; 32] = cdk_rsx_source_policy::source_policy!();
    const SIZE: usize = 16;
    fn encode(&self, out: &mut [u8]) {
        self.0.encode(&mut out[..8]);
    }
    fn decode(bytes: &[u8]) -> Result<Self> {
        if bytes.len() != Self::SIZE || bytes[8..].iter().any(|&byte| byte != 0) {
            return Err(Error::Corrupt("map codec padding was not initialized"));
        }
        Ok(Self(u64::decode(&bytes[..8])?))
    }
}
// SAFETY: the complete record owns only its scalar, including zeroed padding.
unsafe impl HylixValue for Padded {
    fn retire(self, _: &mut dyn Storage) -> Result<()> {
        Ok(())
    }
}

#[test]
fn inserted_key_and_value_spans_keep_zero_initialized_codec_padding() {
    use cdk_rsx_engine_hylix::{Arena, using};
    use cdk_rsx_platform::memory::VecMemory;
    let mut arena = Arena::format(VecMemory::new(), [0x32; 32]).unwrap();
    using(&mut arena, || {
        let mut tree = Map::new();
        for key in (0..1024u64).map(|i| (i * 719) % 1024) {
            assert!(tree.insert(Padded(key), Padded(key + 9000)).is_none());
        }
        for key in 0..1024 {
            assert_eq!(tree.get(&Padded(key)).unwrap().0, key + 9000);
            assert_eq!(
                tree.insert(Padded(key), Padded(key + 17000)).unwrap().0,
                key + 9000
            );
        }
        for key in 0..1024 {
            let (saved, value) = tree.pop_first().unwrap();
            assert_eq!((saved.0, value.0), (key, key + 17000));
        }
        assert!(tree.is_empty());
        Ok(())
    })
    .unwrap();
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
struct WideKey<const N: usize>(u64);
impl<const N: usize> Codec for WideKey<N> {
    const __CODEC_POLICY: [u8; 32] = cdk_rsx_source_policy::source_policy!();
    const SIZE: usize = N;
    fn encode(&self, out: &mut [u8]) {
        self.0.encode(&mut out[..8]);
    }
    fn decode(bytes: &[u8]) -> Result<Self> {
        if bytes.len() != N || bytes[8..].iter().any(|&byte| byte != 0) {
            return Err(Error::Corrupt("wide key padding"));
        }
        Ok(Self(u64::decode(&bytes[..8])?))
    }
}
// SAFETY: the padded scalar has no owning edges.
unsafe impl<const N: usize> HylixValue for WideKey<N> {
    fn retire(self, _: &mut dyn Storage) -> Result<()> {
        Ok(())
    }
}
impl<const N: usize> Key<u64> for WideKey<N> {
    fn compare(&self, key: &u64, _: &dyn Storage) -> Ordering {
        self.0.cmp(key)
    }
}

struct WideValue<const N: usize>(Observed);
impl<const N: usize> Codec for WideValue<N> {
    const __CODEC_POLICY: [u8; 32] = cdk_rsx_source_policy::source_policy!();
    const SIZE: usize = N;
    fn encode(&self, out: &mut [u8]) {
        self.0.encode(&mut out[..8]);
    }
    fn decode(bytes: &[u8]) -> Result<Self> {
        if bytes.len() != N || bytes[8..].iter().any(|&byte| byte != 0) {
            return Err(Error::Corrupt("wide value padding"));
        }
        Ok(Self(Observed::decode(&bytes[..8])?))
    }
}
// SAFETY: exactly the observed field's ownership hooks are delegated.
unsafe impl<const N: usize> HylixValue for WideValue<N> {
    fn retain(&self, storage: &mut dyn Storage) -> Result<()> {
        self.0.retain(storage)
    }
    fn retire(self, storage: &mut dyn Storage) -> Result<()> {
        self.0.retire(storage)
    }
}

fn removal_model<const K: usize, const V: usize>(seed: u64) {
    use cdk_rsx_engine_hylix::{Arena, using};
    use cdk_rsx_platform::memory::VecMemory;
    use std::collections::BTreeMap;
    let mut arena = Arena::format(VecMemory::new(), [0x33; 32]).unwrap();
    let mut expected = BTreeMap::new();
    let mut tree = Map::<WideKey<K>, WideValue<V>>::new();
    let mut random = seed;
    RETAINS.set(0);
    RETIRES.set(0);
    // Each geometry reaches multiple branch levels. Alternate random/internal,
    // first and last deletions while also replacing and reinserting entries.
    for turn in 0..8000 {
        random = random.wrapping_mul(6364136223846793005).wrapping_add(1);
        let key = (random >> 32) % 768;
        using(&mut arena, || {
            let retired = RETIRES.get();
            DECODES.set(0);
            ENCODES.set(0);
            let removed = if turn < 768 || random % 7 < 3 {
                let value = 1000 + turn % 31;
                let old = tree.insert(WideKey(key), WideValue(Observed(value)));
                assert_eq!(old.as_ref().map(|v| v.0.0), expected.insert(key, value));
                assert_eq!(ENCODES.get(), 1);
                old.map(|value| (WideKey(key), value))
            } else if random % 7 == 3 {
                let old = tree.pop_first();
                assert_eq!(
                    old.as_ref().map(|(k, v)| (k.0, v.0.0)),
                    expected.pop_first()
                );
                assert_eq!(ENCODES.get(), 0);
                old
            } else {
                let key = if random % 7 == 4 {
                    expected.last_key_value().map(|(&k, _)| k).unwrap_or(key)
                } else if random % 7 == 5 {
                    with_storage_read(|storage| {
                        if tree.root.is_null() {
                            return Ok(key);
                        }
                        let node =
                            Map::<WideKey<K>, WideValue<V>>::read_remove_node(storage, tree.root)?;
                        Ok(Map::<WideKey<K>, WideValue<V>>::key_at(&node, node.count / 2)?.0)
                    })?
                } else {
                    key
                };
                let old = tree.remove_entry(&key);
                assert_eq!(
                    old.as_ref().map(|(k, v)| (k.0, v.0.0)),
                    expected.remove(&key).map(|v| (key, v))
                );
                assert_eq!(ENCODES.get(), 0);
                old
            };
            assert_eq!(DECODES.get(), usize::from(removed.is_some()));
            assert_eq!((RETAINS.get(), RETIRES.get()), (0, retired));
            if let Some((_, value)) = removed {
                with_storage(|storage| value.retire(storage))?;
            }
            assert_eq!(tree.len(), expected.len());
            if turn % 127 == 0 {
                assert_eq!(
                    tree.iter()
                        .map(|(k, v)| (k.0, v.0.0))
                        .collect::<std::vec::Vec<_>>(),
                    expected
                        .iter()
                        .map(|(&k, &v)| (k, v))
                        .collect::<std::vec::Vec<_>>()
                );
            }
            Ok(())
        })
        .unwrap();
        if turn % 193 == 0 {
            tree = cdk_rsx_engine_hylix::decode(&cdk_rsx_engine_hylix::encode(&tree)).unwrap();
            arena = Arena::open(arena.into_memory(), [0x33; 32]).unwrap();
        }
    }
    using(&mut arena, || {
        while let Some((key, value)) = expected.pop_first() {
            DECODES.set(0);
            ENCODES.set(0);
            let (saved, removed) = tree.pop_first().unwrap();
            assert_eq!((saved.0, removed.0.0), (key, value));
            assert_eq!((DECODES.get(), ENCODES.get()), (1, 0));
            with_storage(|storage| removed.retire(storage))?;
        }
        assert!(tree.pop_first().is_none());
        assert!(tree.is_empty());
        Ok(())
    })
    .unwrap();
}

#[test]
fn removals_match_model_with_uneven_planes_and_decode_only_the_returned_value() {
    removal_model::<19, 37>(0x872e);
    removal_model::<53, 9>(0x379f);
    // The three-key minimum exceeds a segment and forces deep rebalancing.
    assert_eq!(Map::<WideKey<17>, WideValue<1537>>::node_keys(), 3);
    removal_model::<17, 1537>(0xaed3);
}

enum Shape {
    Leaf(&'static [u64]),
    Branch(&'static [u64], std::vec::Vec<Shape>),
}
fn build_shape(
    storage: &mut dyn Storage,
    shape: Shape,
    keys: &mut std::collections::BTreeMap<u64, u64>,
) -> Result<Block> {
    type Tree = Map<WideKey<17>, WideValue<1537>>;
    let (entries, children) = match shape {
        Shape::Leaf(entries) => (entries, vec![]),
        Shape::Branch(entries, children) => {
            let children = children
                .into_iter()
                .map(|shape| build_shape(storage, shape, keys))
                .collect::<Result<_>>()?;
            (entries, children)
        }
    };
    let entries = entries
        .iter()
        .map(|&key| {
            let value = 1000 + key % 31;
            assert!(keys.insert(key, value).is_none());
            (WideKey(key), WideValue(Observed(value)))
        })
        .collect();
    Tree::allocate_node(storage, &Node { entries, children })
}

#[test]
fn adversarial_removals_cover_both_rotations_merges_and_internal_replacements() {
    use Shape::{Branch as B, Leaf as L};
    use cdk_rsx_engine_hylix::{Arena, using};
    use cdk_rsx_platform::memory::VecMemory;
    // Root separators, sibling occupancy and target position force predecessor,
    // successor, left/right rotation, left/right merge and absent-key collapse.
    let cases = [
        (B(&[20], vec![L(&[5, 10]), L(&[30])]), 20),
        (B(&[20], vec![L(&[10]), L(&[30, 40])]), 20),
        (B(&[20], vec![L(&[10]), L(&[30])]), 20),
        (B(&[20], vec![L(&[5, 10]), L(&[30])]), 30),
        (B(&[20], vec![L(&[10]), L(&[30, 40])]), 10),
        (B(&[20, 40], vec![L(&[10]), L(&[30]), L(&[50])]), 50),
        (B(&[20, 40], vec![L(&[10]), L(&[30]), L(&[50])]), 10),
        (B(&[20], vec![L(&[10]), L(&[30])]), 25),
        (
            B(
                &[50],
                vec![
                    B(&[20, 35], vec![L(&[10]), L(&[25]), L(&[40])]),
                    B(&[70], vec![L(&[60]), L(&[80])]),
                ],
            ),
            80,
        ),
        (
            B(
                &[50],
                vec![
                    B(&[30], vec![L(&[20]), L(&[40])]),
                    B(&[70, 90], vec![L(&[60]), L(&[80]), L(&[100])]),
                ],
            ),
            20,
        ),
        (
            B(
                &[50],
                vec![
                    B(&[30], vec![L(&[20]), L(&[40])]),
                    B(&[70], vec![L(&[60]), L(&[80])]),
                ],
            ),
            20,
        ),
    ];
    for (shape, target) in cases {
        let mut arena = Arena::format(VecMemory::new(), [0x34; 32]).unwrap();
        using(&mut arena, || {
            let mut expected = std::collections::BTreeMap::new();
            let root = with_storage(|storage| build_shape(storage, shape, &mut expected))?;
            let mut tree = Map::<WideKey<17>, WideValue<1537>> {
                root,
                len: expected.len() as u64,
                marker: PhantomData,
            };
            DECODES.set(0);
            ENCODES.set(0);
            RETAINS.set(0);
            RETIRES.set(0);
            let removed = tree.remove_entry(&target);
            assert_eq!(
                removed.as_ref().map(|(k, v)| (k.0, v.0.0)),
                expected.remove(&target).map(|v| (target, v))
            );
            assert_eq!(
                (DECODES.get(), ENCODES.get()),
                (usize::from(removed.is_some()), 0)
            );
            assert_eq!((RETAINS.get(), RETIRES.get()), (0, 0));
            if let Some((_, value)) = removed {
                with_storage(|storage| value.retire(storage))?;
            }
            assert_eq!(
                tree.iter()
                    .map(|(k, v)| (k.0, v.0.0))
                    .collect::<std::vec::Vec<_>>(),
                expected
                    .iter()
                    .map(|(&k, &v)| (k, v))
                    .collect::<std::vec::Vec<_>>()
            );
            tree.clear();
            Ok(())
        })
        .unwrap();
    }
}

#[test]
fn malformed_returned_owner_rejects_before_closing_its_slot() {
    type Tree = Map<u64, Observed>;
    let mut storage = LoanedNode::new(5, true);
    let at = Tree::value_offset(5, 2);
    2000u64.encode(&mut storage.bytes[at..at + 8]);
    let mut node = Tree::read_remove_node(&storage, block(16)).unwrap();
    let before = node.bytes.clone();
    assert!(matches!(
        Tree::remove_from(&mut storage, block(16), &mut node, &2),
        Err(Error::Corrupt("unused map slot decoded"))
    ));
    assert_eq!(node.bytes, before);
    assert_eq!(storage.written_bytes, 0);
}

#[test]
fn leaf_removal_uses_one_live_encoded_workspace_and_no_reencode() {
    type Tree = Map<u64, Observed>;
    let mut storage = LoanedNode::new(5, true);
    DECODES.set(0);
    ENCODES.set(0);
    let (removed, allocations) = measured(|| {
        let mut node = Tree::read_remove_node(&storage, block(16))?;
        Tree::remove_from(&mut storage, block(16), &mut node, &2)
    });
    let (key, value) = removed.unwrap().unwrap();
    assert_eq!((key, value.0), (2, 1002));
    assert_eq!((DECODES.get(), ENCODES.get()), (1, 0));
    assert_eq!(
        (
            allocations.allocations,
            allocations.bytes,
            allocations.reallocations
        ),
        (1, 88, 0)
    );
    assert_eq!(
        (
            storage.visits.get(),
            storage.copied_bytes.get(),
            storage.written_bytes
        ),
        (1, 0, 72)
    );
    eprintln!("leaf removal: {allocations:?}; visits=1, published=72, value decode/encode=1/0");
}

#[test]
fn replacement_in_a_full_leaf_allocates_no_workspace_and_writes_only_its_value() {
    type Tree = Map<u64, Observed>;
    let mut storage = LoanedNode::new(Tree::CAPACITY, true);
    let mut tree = Tree {
        root: block(16),
        len: Tree::CAPACITY as u64,
        marker: PhantomData,
    };
    DECODES.set(0);
    ENCODES.set(0);
    let (result, allocations) = measured(|| tree.insert_in(&mut storage, 15, Observed(1001)));
    assert_eq!(result.unwrap().unwrap().0, 1015);
    assert_eq!(allocations.allocations, 0);
    assert_eq!(allocations.reallocations, 0);
    assert_eq!(storage.written_bytes, Observed::SIZE);
    assert_eq!(storage.visits.get(), 1);
    assert_eq!((DECODES.get(), ENCODES.get()), (1, 1));
    assert_eq!(tree.len(), Tree::CAPACITY);
}

thread_local! { static COMPARISONS: Cell<usize> = const { Cell::new(0) }; }
struct Compared(u64);
impl Codec for Compared {
    const __CODEC_POLICY: [u8; 32] = cdk_rsx_source_policy::source_policy!();
    const SIZE: usize = u64::SIZE;
    fn encode(&self, out: &mut [u8]) {
        self.0.encode(out);
    }
    fn decode(bytes: &[u8]) -> Result<Self> {
        Ok(Self(u64::decode(bytes)?))
    }
}
unsafe impl HylixValue for Compared {
    fn retire(self, _: &mut dyn Storage) -> Result<()> {
        Ok(())
    }
}
impl Key for Compared {
    fn compare(&self, other: &Self, _: &dyn Storage) -> Ordering {
        COMPARISONS.set(COMPARISONS.get() + 1);
        self.0.cmp(&other.0)
    }
}

/// Count the Map/provider boundary and reject writes while any ancestor or
/// comparator still holds an immutable view. Arena keeps its normal checks.
struct SearchStorage {
    arena: cdk_rsx_engine_hylix::Arena<cdk_rsx_platform::memory::VecMemory>,
    visits: Cell<usize>,
    pins: Cell<usize>,
    allocations: usize,
    writes: usize,
}
impl SearchStorage {
    fn new() -> Self {
        Self {
            arena: cdk_rsx_engine_hylix::Arena::format_with_config(
                cdk_rsx_platform::memory::VecMemory::new(),
                [0x34; 32],
                cdk_rsx_engine_hylix::WorkingSetConfig {
                    segment_bytes: 512,
                    max_segments: 1,
                    retain_clean: true,
                },
            )
            .unwrap(),
            visits: Cell::new(0),
            pins: Cell::new(0),
            allocations: 0,
            writes: 0,
        }
    }
}
impl Storage for SearchStorage {
    fn frame_begin(&self, writable: bool) -> Result<()> {
        self.arena.frame_begin(writable)
    }
    fn frame_finish(&mut self) -> Result<()> {
        assert_eq!(self.pins.get(), 0);
        self.arena.frame_finish()
    }
    fn frame_discard(&self) {
        self.arena.frame_discard();
    }
    fn allocate(&mut self, len: u64) -> Result<Block> {
        assert_eq!(self.pins.get(), 0);
        self.allocations += 1;
        self.arena.allocate(len)
    }
    fn deallocate(&mut self, block: Block) -> Result<()> {
        assert_eq!(self.pins.get(), 0);
        self.arena.deallocate(block)
    }
    fn resize(&mut self, block: Block, len: u64) -> Result<Block> {
        assert_eq!(self.pins.get(), 0);
        self.arena.resize(block, len)
    }
    fn len(&self, block: Block) -> Result<u64> {
        self.arena.len(block)
    }
    fn read(&self, block: Block, at: u64, out: &mut [u8]) -> Result<()> {
        self.arena.read(block, at, out)
    }
    fn read_with(
        &self,
        block: Block,
        at: u64,
        len: usize,
        visit: &mut dyn FnMut(&[u8]) -> Result<()>,
    ) -> Result<()> {
        self.visits.set(self.visits.get() + 1);
        self.arena.read_with(block, at, len, &mut |bytes| {
            struct Pin<'a>(&'a Cell<usize>);
            impl Drop for Pin<'_> {
                fn drop(&mut self) {
                    self.0.set(self.0.get() - 1);
                }
            }
            self.pins.set(self.pins.get() + 1);
            let _pin = Pin(&self.pins);
            visit(bytes)
        })
    }
    fn write(&mut self, block: Block, at: u64, bytes: &[u8]) -> Result<()> {
        assert_eq!(self.pins.get(), 0);
        self.writes += 1;
        self.arena.write(block, at, bytes)
    }
}

#[derive(Debug, Default)]
struct SearchCounts {
    lookup_reads: usize,
    insert_reads: usize,
    lookup_compares: usize,
    insert_compares: usize,
}
fn insertion_search_probe() -> SearchCounts {
    use cdk_rsx_engine_hylix::using;
    let mut storage = SearchStorage::new();
    let mut tree = Map::<Compared, u64>::new();
    let mut counts = SearchCounts::default();
    using(&mut storage, || {
        with_storage(|storage| {
            for key in (0..2048).map(|i| (i * 719) % 2048) {
                COMPARISONS.set(0);
                // Dynamic dispatch sees the exact same immutable tree image
                // for lookup and insertion; only the latter changes it.
                assert!(
                    tree.locate_by(storage, &|saved| saved.compare(&Compared(key), storage))?
                        .is_none()
                );
                counts.lookup_compares += COMPARISONS.get();
                COMPARISONS.set(0);
                assert!(tree.insert_in(storage, Compared(key), key + 1)?.is_none());
                counts.insert_compares += COMPARISONS.get();
            }
            Ok(())
        })?;
        assert_eq!(tree.len(), 2048);
        for (index, (key, value)) in tree.iter().enumerate() {
            assert_eq!((key.0, *value), (index as u64, index as u64 + 1));
        }
        tree.clear();
        Ok(())
    })
    .unwrap();
    // Separate boundary counters are measured on an already populated tree,
    // so the one-node empty insertion is not mistaken for a read omission.
    using(&mut storage, || {
        for key in 0..1024 {
            tree.insert(Compared(key * 2), key);
        }
        Ok(())
    })
    .unwrap();
    for key in (1..2048).step_by(2) {
        storage.visits.set(0);
        tree.locate_by(&storage, &|saved| saved.compare(&Compared(key), &storage))
            .unwrap();
        counts.lookup_reads += storage.visits.get();
        storage.visits.set(0);
        using(&mut storage, || {
            tree.insert(Compared(key), key);
            Ok(())
        })
        .unwrap();
        counts.insert_reads += storage.visits.get();
    }
    using(&mut storage, || {
        tree.clear();
        Ok(())
    })
    .unwrap();
    counts
}

#[test]
fn insertion_operation_probe() {
    eprintln!("insertion search counts: {:?}", insertion_search_probe());
}

#[test]
fn insertion_searches_each_node_once_and_releases_all_provider_loans() {
    let counts = insertion_search_probe();
    assert_eq!(counts.insert_compares, counts.lookup_compares);
    assert_eq!(counts.insert_reads, counts.lookup_reads);
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Width<const N: usize>(u64);
impl<const N: usize> Codec for Width<N> {
    const __CODEC_POLICY: [u8; 32] = cdk_rsx_source_policy::source_policy!();
    const SIZE: usize = N;
    fn encode(&self, out: &mut [u8]) {
        self.0.encode(&mut out[..8]);
    }
    fn decode(bytes: &[u8]) -> Result<Self> {
        if bytes.len() != N || bytes[8..].iter().any(|&byte| byte != 0) {
            return Err(Error::Corrupt("boundary codec padding"));
        }
        Ok(Self(u64::decode(&bytes[..8])?))
    }
}
unsafe impl<const N: usize> HylixValue for Width<N> {
    fn retire(self, _: &mut dyn Storage) -> Result<()> {
        Ok(())
    }
}

fn boundary_model<const N: usize>() {
    use cdk_rsx_engine_hylix::{Arena, using};
    use cdk_rsx_platform::memory::VecMemory;
    type Model = std::collections::BTreeMap<u64, u64>;
    for order in 0..3 {
        let mut arena = Arena::format(VecMemory::new(), [0x35; 32]).unwrap();
        let mut tree = Map::<Width<N>, Width<N>>::new();
        let mut model = Model::new();
        using(&mut arena, || {
            for turn in 0..768 {
                let key = match order {
                    0 => turn,
                    1 => 767 - turn,
                    _ => (turn * 719) % 768,
                };
                assert_eq!(
                    tree.insert(Width(key), Width(key + 1000)).map(|v| v.0),
                    model.insert(key, key + 1000)
                );
                if turn % 31 == 0 {
                    assert_eq!(
                        tree.iter()
                            .map(|(k, v)| (k.0, v.0))
                            .collect::<std::vec::Vec<_>>(),
                        model
                            .iter()
                            .map(|(&k, &v)| (k, v))
                            .collect::<std::vec::Vec<_>>()
                    );
                }
            }
            for key in (0..768).step_by(3) {
                assert_eq!(tree.remove(&Width(key)).map(|v| v.0), model.remove(&key));
            }
            for key in 0..1024 {
                assert_eq!(
                    tree.insert(Width(key), Width(key + 3000)).map(|v| v.0),
                    model.insert(key, key + 3000)
                );
            }
            Ok(())
        })
        .unwrap();
        let carrier = cdk_rsx_engine_hylix::encode(&tree);
        arena = Arena::open(arena.into_memory(), [0x35; 32]).unwrap();
        tree = cdk_rsx_engine_hylix::decode(&carrier).unwrap();
        using(&mut arena, || {
            while let Some((key, value)) = model.pop_first() {
                let removed = tree.pop_first().unwrap();
                assert_eq!((removed.0.0, removed.1.0), (key, value));
            }
            assert!(tree.is_empty());
            Ok(())
        })
        .unwrap();
    }
}

#[test]
fn insertion_and_removal_match_the_model_at_small_and_large_codec_capacities() {
    assert_eq!(Map::<Width<8>, Width<8>>::CAPACITY, 31);
    assert_eq!(Map::<Width<64>, Width<64>>::CAPACITY, 27);
    assert_eq!(Map::<Width<256>, Width<256>>::CAPACITY, 7);
    assert_eq!(Map::<Width<1024>, Width<1024>>::CAPACITY, 3);
    boundary_model::<8>();
    boundary_model::<64>();
    boundary_model::<256>();
    boundary_model::<1024>();
}
