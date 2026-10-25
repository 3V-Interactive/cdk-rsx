//! Native structural-footprint diagnostic, not an IC timing benchmark.
//! Every case creates a fresh rooted Actor whose saved memory owns one Deque.
//! Production and experiment manifests compile this exact same input file.
use cdk_rsx_store::{
    Codec, Error, HybridMemory, MemoryContract, Persistent, Result, Storage, Store, VecMemory,
    binding::Actor, collections::sequence::Deque, module::Module,
};

const ENTRIES: u64 = 32_000;
const BATCH: usize = 512;
type Backend = HybridMemory<VecMemory, VecMemory>;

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
    let storage = if storage == Storage::Retained { "retained" } else { "stable" };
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
) -> Result<()> {
    actor.read(&store, |queue| { assert_eq!(queue.len()?, 0); Ok(()) })?;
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
                    pub struct Memory { pub data: Deque<$ty> }
                }
            }
            pub fn run(label: &str, storage: Storage) -> Result<()> {
                let mut store = Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new()))?;
                let root = Module::create(&mut store, |tx| {
                    Ok(memory::v1::Memory {
                        data: cdk_rsx_store::storage::with_storage(tx, storage, |tx| Deque::new(tx))?,
                    })
                })?;
                let actor = Actor::bind(&store, root, |_, saved| Ok(saved.data))?;
                measure(label, stringify!($module), storage, store, actor, $value)
            }
        }
    };
}
case!(u64_value, u64, |index| index);
case!(fixed_object64, Fixed64, fixed64);
case!(variable_inline64, Variable<64>, variable::<64>);
case!(external1024, Variable<1024>, variable::<1024>);

fn main() -> Result<()> {
    let label = std::env::args().nth(1).expect("production or affinity label");
    assert_eq!(Fixed64::OBJECT_SIZE, Some(64));
    assert_eq!(Variable::<64>::OBJECT_SIZE, None);
    assert_eq!(Variable::<1024>::OBJECT_SIZE, None);
    println!("variant,codec,storage,phase,len,codec_max_size,codec_fixed_size,object_size,sequence_slot_bytes,chunk_bytes,allocated_bytes,allocated_blocks,private_slots,private_slot_bytes,pool_reserved_bytes,group_reserved_bytes,logical_bytes,physical_bytes");
    for storage in [Storage::Retained, Storage::Stable] {
        u64_value::run(&label, storage)?;
        fixed_object64::run(&label, storage)?;
        variable_inline64::run(&label, storage)?;
        external1024::run(&label, storage)?;
    }
    Ok(())
}
