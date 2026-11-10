use cdk_rsx_engine_minima::{
    Arena, BLOCK_BYTES, Collection, Error, Fixed, FixedBytes, FixedText, NODE_BYTES, NodeBuffer,
    Result, Storage, Workspace, fixed_record,
};
use cdk_rsx_platform::memory::{Memory, VecMemory};
use std::{cell::RefCell, rc::Rc};

#[derive(Clone, Debug, PartialEq, Eq)]
enum Access {
    Read(u64, usize),
    Write(u64, usize),
    Grow(u64),
}
#[derive(Default)]
struct Observation {
    accesses: Vec<Access>,
    fail_write: bool,
    fail_grow: bool,
}
struct Counted {
    memory: VecMemory,
    observation: Rc<RefCell<Observation>>,
}
impl Counted {
    fn fresh() -> (Self, Rc<RefCell<Observation>>) {
        let observation = Rc::new(RefCell::new(Observation::default()));
        (
            Self {
                memory: VecMemory::new(),
                observation: observation.clone(),
            },
            observation,
        )
    }
}
// SAFETY: Counted uniquely owns its byte image; shared observation cannot alter
// its bytes. Failure controls require the documented whole-execution abort.
unsafe impl Memory for Counted {
    fn len(&self) -> u64 {
        self.memory.len()
    }
    fn grow_to(&mut self, bytes: u64) -> Result<()> {
        self.observation
            .borrow_mut()
            .accesses
            .push(Access::Grow(bytes));
        self.memory.grow_to(bytes)?;
        if self.observation.borrow().fail_grow {
            Err(Error::InvalidInput("injected provider grow"))
        } else {
            Ok(())
        }
    }
    fn read(&self, at: u64, out: &mut [u8]) -> Result<()> {
        self.observation
            .borrow_mut()
            .accesses
            .push(Access::Read(at, out.len()));
        self.memory.read(at, out)
    }
    fn write(&mut self, at: u64, bytes: &[u8]) -> Result<()> {
        self.observation
            .borrow_mut()
            .accesses
            .push(Access::Write(at, bytes.len()));
        self.memory.write(at, bytes)?;
        if self.observation.borrow().fail_write {
            Err(Error::InvalidInput("injected provider write"))
        } else {
            Ok(())
        }
    }
}

#[test]
fn exact_fixed_contracts_have_no_native_padding_or_lengths() {
    fixed_record! {
        key
        #[derive(Clone, Debug)]
        struct Row { flag: bool, id: u64, tag: FixedBytes<10> }
    }
    const _: () = assert!(Row::WIDTH == 19);
    let row = Row {
        flag: true,
        id: 0x0102_0304_0506_0708,
        tag: FixedBytes(*b"0123456789"),
    };
    let mut bytes = [0; Row::WIDTH];
    row.encode(&mut bytes);
    assert_eq!(&bytes[..9], &[1, 8, 7, 6, 5, 4, 3, 2, 1]);
    assert_eq!(&bytes[9..], b"0123456789");
    assert_eq!(Row::decode(&bytes).unwrap(), row);
    assert!(Row::decode(&bytes[..18]).is_err());
    assert_eq!(<[u64; 2]>::WIDTH, 16);
    let pair = (7u64, 9u64);
    let mut pair_bytes = [0; 16];
    pair.encode(&mut pair_bytes);
    assert_eq!(<(u64, u64)>::decode(&pair_bytes).unwrap(), pair);
    let empty: [(); 3] = [(); 3];
    empty.encode(&mut []);
    assert_eq!(<[(); 3]>::decode(&[]).unwrap(), empty);
    assert!(bool::decode(&[2]).is_err());
    let text = FixedText::<4>::new("éé").unwrap();
    assert_eq!(text.as_bytes(), &[0xc3, 0xa9, 0xc3, 0xa9]);
    assert!(FixedText::<4>::new("abc").is_err());
    assert!(FixedText::<4>::new("ééé").is_err());
    assert!(FixedText::<2>::decode(&[0xff, 0xff]).is_err());
    assert_ne!(FixedBytes::<4>::CONTRACT, FixedText::<4>::CONTRACT);
    assert_ne!(<(u64, u32)>::CONTRACT, <(u32, u64)>::CONTRACT);
}

#[test]
fn nodes_are_private_aligned_and_borrow_one_reusable_workspace() {
    let (memory, observed) = Counted::fresh();
    let mut arena = Arena::format(memory).unwrap();
    let root = arena.root();
    let mut first = Collection::new(&mut arena).unwrap();
    let mut second = Collection::new(&mut arena).unwrap();
    assert_eq!(root.allocated_blocks(), 0);
    first.ensure_nodes(&mut arena, 17).unwrap();
    second.ensure_nodes(&mut arena, 1).unwrap();
    assert_eq!(first.node_capacity(), 32);
    assert_eq!(root.allocated_blocks(), 3);
    first
        .write_at(&mut arena, NODE_BYTES as u64 * 16 + 19, &[3, 5, 7])
        .unwrap();
    second.write_at(&mut arena, 19, &[11, 13, 17]).unwrap();
    let mut buffer = NodeBuffer::new();
    let pointer = buffer.0.as_ptr() as usize;
    assert_eq!(core::mem::size_of::<NodeBuffer>(), NODE_BYTES);
    assert_eq!(core::mem::align_of::<NodeBuffer>(), 1);
    let mut workspace = Workspace::borrowed(&mut buffer);
    observed.borrow_mut().accesses.clear();
    let node = first.read_node(&arena, 16, &mut workspace).unwrap();
    assert_eq!(node.as_ptr() as usize, pointer);
    assert_eq!(&node[19..22], &[3, 5, 7]);
    let other = second.read_node(&arena, 0, &mut workspace).unwrap();
    assert_eq!(other.as_ptr() as usize, pointer);
    assert_eq!(&other[19..22], &[11, 13, 17]);
    assert_eq!(
        observed.borrow().accesses,
        vec![
            Access::Read(2 * BLOCK_BYTES, NODE_BYTES),
            Access::Read(3 * BLOCK_BYTES, NODE_BYTES)
        ]
    );
    assert_eq!(
        first.read_node(&arena, 32, &mut workspace).unwrap_err(),
        Error::Bounds
    );
    let (foreign, _) = Counted::fresh();
    let foreign = Arena::format(foreign).unwrap();
    assert!(first.read_node(&foreign, 0, &mut workspace).is_err());
    assert!(first.validate(&foreign).is_err());
}

#[test]
fn narrow_spans_fetch_only_the_requested_bytes() {
    let (memory, observed) = Counted::fresh();
    let mut arena = Arena::format(memory).unwrap();
    let mut collection = Collection::new(&mut arena).unwrap();
    collection.ensure_nodes(&mut arena, 17).unwrap();
    collection
        .write_at(&mut arena, 4096 + 32, &[29; 32])
        .unwrap();
    observed.borrow_mut().accesses.clear();
    let mut bytes = [0; 32];
    collection.read_at(&arena, 4096 + 32, &mut bytes).unwrap();
    assert_eq!(bytes, [29; 32]);
    assert_eq!(
        observed.borrow().accesses,
        vec![Access::Read(BLOCK_BYTES + 4096 + 32, 32)]
    );
    observed.borrow_mut().accesses.clear();
    collection
        .read_at(&arena, BLOCK_BYTES - 8, &mut bytes)
        .unwrap();
    assert_eq!(
        observed.borrow().accesses,
        vec![
            Access::Read(2 * BLOCK_BYTES - 8, 8),
            Access::Read(2 * BLOCK_BYTES, 24)
        ]
    );
    observed.borrow_mut().accesses.clear();
    assert_eq!(
        collection
            .read_at(&arena, 2 * BLOCK_BYTES, &mut bytes)
            .unwrap_err(),
        Error::Bounds
    );
    assert!(observed.borrow().accesses.is_empty());
}

#[test]
fn drop_returns_only_owned_whole_blocks_and_reuse_is_zeroed() {
    let (memory, observed) = Counted::fresh();
    let mut arena = Arena::format(memory).unwrap();
    let root = arena.root();
    let mut collection = Collection::new(&mut arena).unwrap();
    let old_id = collection.identity();
    collection.ensure_nodes(&mut arena, 17).unwrap();
    collection.write_at(&mut arena, 0, &[19; 32]).unwrap();
    let mut survivor = Collection::new(&mut arena).unwrap();
    survivor.ensure_nodes(&mut arena, 1).unwrap();
    survivor.write_at(&mut arena, 0, &[23; 32]).unwrap();
    observed.borrow_mut().accesses.clear();
    drop(collection);
    assert_eq!(root.allocated_blocks(), 1);
    assert!(observed.borrow().accesses.is_empty());
    assert!(arena.validate(old_id).is_err());
    let mut replacement = Collection::new(&mut arena).unwrap();
    assert_ne!(old_id, replacement.identity());
    replacement.ensure_nodes(&mut arena, 17).unwrap();
    let mut bytes = [1; 32];
    replacement.read_at(&arena, 0, &mut bytes).unwrap();
    assert_eq!(bytes, [0; 32]);
    survivor.read_at(&arena, 0, &mut bytes).unwrap();
    assert_eq!(bytes, [23; 32]);
    replacement.truncate_nodes(&mut arena, 1).unwrap();
    assert_eq!(root.allocated_blocks(), 2);
    drop(replacement);
    drop(survivor);
    assert_eq!(root.allocated_blocks(), 0);
}

#[test]
fn physical_provider_and_hylix_image_cannot_have_two_live_bindings() {
    let (memory, _) = Counted::fresh();
    let arena = Arena::format(memory).unwrap();
    let root = arena.root();
    let copy = arena.with_memory(|memory| Counted {
        memory: memory.memory.clone(),
        observation: Rc::new(RefCell::new(Observation::default())),
    });
    assert!(matches!(
        Arena::open(copy, root.clone()),
        Err(Error::InvalidInput("Minima provider already live"))
    ));
    let virtual_memory = arena.hylix_memory();
    assert!(
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| arena.hylix_memory())).is_err()
    );
    drop(virtual_memory);
    let virtual_memory = arena.hylix_memory();
    drop(virtual_memory);
    let memory = arena.into_memory().unwrap();
    let mut reopened = Arena::open(memory, root).unwrap();
    let mut collection = Collection::new(&mut reopened).unwrap();
    collection.ensure_nodes(&mut reopened, 1).unwrap();
}

#[test]
fn shared_hylix_virtual_pages_survive_interleaving_growth_and_restore() {
    use cdk_rsx_engine_hylix::Storage as HylixStorage;
    let (memory, observed) = Counted::fresh();
    let mut minima = Arena::format(memory).unwrap();
    let root = minima.root();
    let mut first = Collection::new(&mut minima).unwrap();
    first.ensure_nodes(&mut minima, 1).unwrap();
    first.write_at(&mut minima, 0, &[31; 32]).unwrap();
    let contract = [41; 32];
    let mut hylix = cdk_rsx_engine_hylix::Arena::format(minima.hylix_memory(), contract).unwrap();
    let block = hylix.allocate(100_000).unwrap();
    hylix.write(block, 65_530, &[47; 32]).unwrap();
    let mut second = Collection::new(&mut minima).unwrap();
    second.ensure_nodes(&mut minima, 17).unwrap();
    second.write_at(&mut minima, 0, &[53; 32]).unwrap();
    let mut bytes = [0; 32];
    first.read_at(&minima, 0, &mut bytes).unwrap();
    assert_eq!(bytes, [31; 32]);
    second.read_at(&minima, 0, &mut bytes).unwrap();
    assert_eq!(bytes, [53; 32]);
    hylix.read(block, 65_530, &mut bytes).unwrap();
    assert_eq!(bytes, [47; 32]);
    let physical_len = minima.with_memory(Memory::len);
    assert!(physical_len > hylix.capacity_bytes());
    drop(hylix.into_memory());
    let memory = minima.into_memory().unwrap();
    let minima = Arena::open(memory, root).unwrap();
    let hylix = cdk_rsx_engine_hylix::Arena::open(minima.hylix_memory(), contract).unwrap();
    observed.borrow_mut().accesses.clear();
    first.read_at(&minima, 0, &mut bytes).unwrap();
    assert_eq!(bytes, [31; 32]);
    assert_eq!(
        observed.borrow().accesses,
        vec![Access::Read(BLOCK_BYTES, 32)]
    );
    hylix.read(block, 65_530, &mut bytes).unwrap();
    assert_eq!(bytes, [47; 32]);
    second.read_at(&minima, 0, &mut bytes).unwrap();
    assert_eq!(bytes, [53; 32]);
}

#[test]
fn a_provider_error_after_changing_bytes_aborts_the_execution() {
    let (memory, observed) = Counted::fresh();
    let mut arena = Arena::format(memory).unwrap();
    let mut collection = Collection::new(&mut arena).unwrap();
    collection.ensure_nodes(&mut arena, 1).unwrap();
    observed.borrow_mut().fail_write = true;
    let failure = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        collection.write_at(&mut arena, 0, &[67; 32])
    }));
    assert!(failure.is_err());
    // Dispose this complete test image. A native host must restore a snapshot
    // before attempting to reuse either its bytes or retained descriptors.
}

#[test]
fn bulk_provider_error_after_growing_bytes_aborts_before_directory_admission() {
    let failure = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let (memory, observed) = Counted::fresh();
        let mut arena = Arena::format(memory).unwrap();
        let mut collection = Collection::new(&mut arena).unwrap();
        observed.borrow_mut().fail_grow = true;
        let _ = collection.ensure_nodes(&mut arena, 37 * 16);
        panic!("bulk growth failure returned");
    }));
    assert_eq!(
        failure.unwrap_err().downcast_ref::<Error>(),
        Some(&Error::InvalidInput("injected provider grow"))
    );
    // The complete native image was disposed during unwind. A real host must
    // restore its complete snapshot before reusing any retained descriptor.
}
