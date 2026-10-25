//! Native bounded-affinity boundary and wide-value qualification.
//! Six codecs, 32k entries, empty/full/drained StoreStats and 32 indexed reads.
//! Both manifests compile this identical input. No native timings or IC claims.
use cdk_rsx_store::{
    binding::Actor, collections::sequence::Deque, module::Module, Codec, Error, HybridMemory,
    Memory as MemoryBackend, MemoryContract, Persistent, Result, Storage, Store, StoreId,
    VecMemory,
};

const ENTRIES: u64 = 32_000;
const BATCH: usize = 512;
type Backend = HybridMemory<Memory, Memory>;
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};
#[derive(Clone, Copy)]
struct Event {
    phase: u8,
    step: u64,
    index: u64,
    kind: char,
    storage: char,
    offset: u64,
    len: usize,
}
#[derive(Clone)]
struct Trace {
    phase: Rc<Cell<u8>>,
    step: Rc<Cell<u64>>,
    index: Rc<Cell<u64>>,
    events: Rc<RefCell<Vec<Event>>>,
}
impl Trace {
    fn new() -> Self {
        Self {
            phase: Rc::new(Cell::new(0)),
            step: Rc::new(Cell::new(0)),
            index: Rc::new(Cell::new(0)),
            events: Rc::new(RefCell::new(Vec::new())),
        }
    }
    fn record(&self, kind: char, storage: char, offset: u64, len: usize) {
        if self.phase.get() != 0 {
            self.events.borrow_mut().push(Event {
                phase: self.phase.get(),
                step: self.step.get(),
                index: self.index.get(),
                kind,
                storage,
                offset,
                len,
            });
        }
    }
    fn save(&self, directory: &str, label: &str, codec: &str, storage: Storage) {
        let placement = if storage == Storage::Retained {
            "retained"
        } else {
            "stable"
        };
        let mut csv=String::from("order,phase,step,index,kind,storage,store_offset,physical_offset,bytes,region_4k_first,region_4k_last,region_64k_first,region_64k_last\n");
        for (order, e) in self.events.borrow().iter().enumerate() {
            let physical = e.offset
                + if e.storage == 'r' {
                    16 * 1024 * 1024 + 64
                } else {
                    0
                };
            let last = physical + (e.len as u64).saturating_sub(1);
            csv += &format!(
                "{order},{},{},{},{},{},{},{physical},{},{},{},{},{}\n",
                e.phase,
                e.step,
                e.index,
                e.kind,
                e.storage,
                e.offset,
                e.len,
                physical / 4096,
                last / 4096,
                physical / 65536,
                last / 65536
            );
        }
        std::fs::write(
            format!("{directory}/{label}-{codec}-{placement}-indexed32.csv"),
            csv,
        )
        .unwrap();
    }
}
#[derive(Clone)]
struct Memory {
    inner: VecMemory,
    trace: Trace,
    storage: char,
}
impl MemoryBackend for Memory {
    fn fresh_store_id(&self) -> Result<StoreId> {
        Ok(StoreId::from_bytes(*b"icrm.canister.01"))
    }
    fn len(&self) -> u64 {
        self.inner.len()
    }
    fn grow_to(&mut self, len: u64) -> Result<()> {
        self.inner.grow_to(len)
    }
    fn read(&self, offset: u64, out: &mut [u8]) -> Result<()> {
        self.trace.record('r', self.storage, offset, out.len());
        self.inner.read(offset, out)
    }
    fn write(&mut self, offset: u64, bytes: &[u8]) -> Result<()> {
        self.trace.record('w', self.storage, offset, bytes.len());
        self.inner.write(offset, bytes)
    }
    fn with_bytes<T>(
        &self,
        offset: u64,
        len: usize,
        scratch: &mut Vec<u8>,
        f: impl FnOnce(&[u8]) -> Result<T>,
    ) -> Result<T> {
        self.trace.record('r', self.storage, offset, len);
        self.inner.with_bytes(offset, len, scratch, f)
    }
}

#[derive(Debug, PartialEq, Eq, Persistent)]
pub struct FixedBytes<const N: usize> {
    bytes: [u8; N],
}
fn fixed_bytes<const N: usize>(index: u64) -> FixedBytes<N> {
    let mut bytes = [(index % 251) as u8; N];
    let width = N.min(8);
    bytes[..width].copy_from_slice(&index.to_le_bytes()[..width]);
    FixedBytes { bytes }
}

#[derive(Debug, PartialEq, Eq, Persistent)]
pub struct Fixed64 {
    words: [u64; 8],
}
fn fixed64(index: u64) -> Fixed64 {
    Fixed64 { words: [index; 8] }
}

/// A genuinely bounded-variable codec: lengths 8..=N are valid, with no fixed
/// object ABI. This fixture fills every value to its N-byte bound.
#[derive(Debug, PartialEq, Eq)]
pub struct Variable<const N: usize>(Vec<u8>);
impl<const N: usize> Codec for Variable<N> {
    const SCHEMA: u64 = 0x6166_6669_6e69_7479 ^ N as u64;
    const MAX_SIZE: usize = N;
    const REFERENCE_DEPTH: Option<u32> = Some(0);
    fn encode(&self, out: &mut Vec<u8>) -> Result<()> {
        if !(8..=N).contains(&self.0.len()) {
            return Err(Error::Codec("variable fixture width"));
        }
        out.extend_from_slice(&self.0);
        Ok(())
    }
    fn decode(bytes: &[u8]) -> Result<Self> {
        if !(8..=N).contains(&bytes.len()) {
            return Err(Error::Codec("variable fixture width"));
        }
        Ok(Self(bytes.to_vec()))
    }
}
fn variable<const N: usize>(index: u64) -> Variable<N> {
    let mut bytes = vec![(index % 251) as u8; N];
    bytes[..8].copy_from_slice(&index.to_le_bytes());
    Variable(bytes)
}

fn snapshot<T: Codec>(
    label: &str,
    codec: &str,
    storage: Storage,
    phase: &str,
    len: u64,
    store: &Store<Backend>,
) -> Result<()> {
    let stats = store.stats()?;
    let storage = if storage == Storage::Retained {
        "retained"
    } else {
        "stable"
    };
    let object_size = T::OBJECT_SIZE.map(|x| x.to_string()).unwrap_or_default();
    let fixed_size = T::FIXED_SIZE.map(|x| x.to_string()).unwrap_or_default();
    let slot_bytes = match T::OBJECT_SIZE {
        Some(size) if size <= 64 => size,
        _ if T::MAX_SIZE <= 64 => 8 + T::MAX_SIZE,
        _ => 16,
    };
    println!(
        "{label},{codec},{storage},{phase},{len},{},{fixed_size},{object_size},{slot_bytes},{},{},{},{},{},{},{},{},{}",
        T::MAX_SIZE,
        16 + 32 * slot_bytes,
        stats.allocated_bytes,
        stats.allocated_blocks,
        stats.private_slots,
        stats.private_slot_bytes,
        stats.pool_reserved_bytes,
        stats.group_reserved_bytes,
        stats.logical_bytes,
        stats.physical_bytes,
    );
    Ok(())
}

fn measure<T: Codec + std::fmt::Debug + PartialEq, R: MemoryContract>(
    label: &str,
    codec: &str,
    storage: Storage,
    mut store: Store<Backend>,
    actor: Actor<R, Deque<T>>,
    value: fn(u64) -> T,
    trace: Trace,
    directory: &str,
) -> Result<()> {
    actor.read(&store, |queue| {
        assert_eq!(queue.len()?, 0);
        Ok(())
    })?;
    snapshot::<T>(label, codec, storage, "empty", 0, &store)?;
    for start in (0..ENTRIES).step_by(BATCH) {
        store = Store::open(store.into_memory())?;
        actor.update(&mut store, |queue| {
            for index in start..(start + BATCH as u64).min(ENTRIES) {
                queue.push_back(value(index))?;
            }
            Ok(())
        })?;
    }
    actor.read(&store, |queue| {
        assert_eq!(queue.len()?, ENTRIES);
        for index in [0, 31, 32, 1023, 1024, ENTRIES - 1] {
            assert_eq!(queue.get(index)?, Some(value(index)));
        }
        Ok(())
    })?;
    snapshot::<T>(label, codec, storage, "full", ENTRIES, &store)?;
    let saved_memory = store.into_memory();
    trace.phase.set(1);
    let mut store = Store::open(saved_memory)?;
    actor.read(&store, |queue| {
        trace.phase.set(2);
        for step in 0..32 {
            let index = step * (ENTRIES - 1) / 31;
            trace.step.set(step + 1);
            trace.index.set(index);
            assert_eq!(queue.get(index)?, Some(value(index)));
        }
        trace.phase.set(3);
        Ok(())
    })?;
    trace.phase.set(0);
    trace.save(directory, label, codec, storage);
    for start in (0..ENTRIES).step_by(BATCH) {
        store = Store::open(store.into_memory())?;
        actor.update(&mut store, |queue| {
            for index in start..(start + BATCH as u64).min(ENTRIES) {
                assert_eq!(queue.pop_front()?, Some(value(index)));
            }
            Ok(())
        })?;
    }
    actor.read(&store, |queue| {
        assert_eq!(queue.len()?, 0);
        assert_eq!(queue.get(0)?, None);
        Ok(())
    })?;
    let drained = store.stats()?;
    assert_eq!(drained.private_slots, 0);
    assert_eq!(drained.private_slot_bytes, 0);
    snapshot::<T>(label, codec, storage, "drained", 0, &store)?;
    store = Store::open(store.into_memory())?;
    assert_eq!(store.stats()?, drained);
    Ok(())
}

macro_rules! case {
    ($module:ident, $ty:ty, $value:expr) => {
        mod $module {
            use super::*;
            pub mod memory {
                pub mod v1 {
                    use super::super::*;
                    #[derive(Persistent, MemoryContract)]
                    pub struct Memory {
                        pub data: Deque<$ty>,
                    }
                }
            }
            pub fn run(label: &str, storage: Storage, directory: &str) -> Result<()> {
                let trace = Trace::new();
                let retained = Memory {
                    inner: VecMemory::new(),
                    trace: trace.clone(),
                    storage: 'r',
                };
                let stable = Memory {
                    inner: VecMemory::new(),
                    trace: trace.clone(),
                    storage: 's',
                };
                let mut store = Store::format(HybridMemory::new(retained, stable))?;
                let root = Module::create(&mut store, |tx| {
                    Ok(memory::v1::Memory {
                        data: cdk_rsx_store::storage::with_storage(tx, storage, |tx| {
                            Deque::new(tx)
                        })?,
                    })
                })?;
                let actor = Actor::bind(&store, root, |_, saved| Ok(saved.data))?;
                measure(
                    label,
                    stringify!($module),
                    storage,
                    store,
                    actor,
                    $value,
                    trace,
                    directory,
                )
            }
        }
    };
}
case!(fixed_object7, FixedBytes<7>, fixed_bytes::<7>);
case!(fixed_object8, FixedBytes<8>, fixed_bytes::<8>);
case!(fixed_object15, FixedBytes<15>, fixed_bytes::<15>);
case!(fixed_object16, FixedBytes<16>, fixed_bytes::<16>);
case!(fixed_object64, Fixed64, fixed64);
case!(variable_inline64, Variable<64>, variable::<64>);

fn main() -> Result<()> {
    let label = std::env::args()
        .nth(1)
        .expect("production or bounded label");
    let directory = std::env::args().nth(2).expect("output directory");
    assert_eq!(FixedBytes::<7>::OBJECT_SIZE, Some(7));
    assert_eq!(FixedBytes::<8>::OBJECT_SIZE, Some(8));
    assert_eq!(FixedBytes::<15>::OBJECT_SIZE, Some(15));
    assert_eq!(FixedBytes::<16>::OBJECT_SIZE, Some(16));
    assert_eq!(Fixed64::OBJECT_SIZE, Some(64));
    assert_eq!(Variable::<64>::OBJECT_SIZE, None);
    println!("variant,codec,storage,phase,len,codec_max_size,codec_fixed_size,object_size,sequence_slot_bytes,chunk_bytes,allocated_bytes,allocated_blocks,private_slots,private_slot_bytes,pool_reserved_bytes,group_reserved_bytes,logical_bytes,physical_bytes");
    for storage in [Storage::Retained, Storage::Stable] {
        fixed_object7::run(&label, storage, &directory)?;
        fixed_object8::run(&label, storage, &directory)?;
        fixed_object15::run(&label, storage, &directory)?;
        fixed_object16::run(&label, storage, &directory)?;
        fixed_object64::run(&label, storage, &directory)?;
        variable_inline64::run(&label, storage, &directory)?;
    }
    Ok(())
}
