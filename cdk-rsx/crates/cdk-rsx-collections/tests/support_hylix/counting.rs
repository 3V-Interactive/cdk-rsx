use cdk_rsx_platform::memory::{Memory, VecMemory};
use cdk_rsx_engine_hylix::{Arena, Block, Result, Storage, decode, encode, using, using_read};
use std::{cell::Cell, collections::BTreeMap, rc::Rc};

const CONTRACT: [u8; 32] = [49; 32];
#[derive(Clone, Copy, Debug, Default)]
struct Io {
    reads: u64,
    read_bytes: u64,
    writes: u64,
    write_bytes: u64,
}
#[derive(Clone)]
struct Metered {
    memory: VecMemory,
    io: Rc<Cell<Io>>,
    panic_write_len: Rc<Cell<Option<usize>>>,
}
// SAFETY: VecMemory deep-clones its exclusive image. Shared counters cannot
// alter bytes and every memory operation delegates the original bounds checks.
unsafe impl Memory for Metered {
    fn len(&self) -> u64 {
        self.memory.len()
    }
    fn grow_to(&mut self, len: u64) -> Result<()> {
        self.memory.grow_to(len)
    }
    fn read(&self, at: u64, out: &mut [u8]) -> Result<()> {
        let mut io = self.io.get();
        io.reads += 1;
        io.read_bytes += out.len() as u64;
        self.io.set(io);
        self.memory.read(at, out)
    }
    fn write(&mut self, at: u64, bytes: &[u8]) -> Result<()> {
        let mut io = self.io.get();
        io.writes += 1;
        io.write_bytes += bytes.len() as u64;
        self.io.set(io);
        self.memory.write(at, bytes)?;
        if self.panic_write_len.get() == Some(bytes.len()) {
            self.panic_write_len.set(None);
            panic!("injected write after persisted mutation");
        }
        Ok(())
    }
}
#[derive(Clone, Debug, Default)]
struct Counts {
    live: BTreeMap<(u64, u64), u64>,
    bytes: u64,
    peak_bytes: u64,
    allocated: u64,
    retired: u64,
}
struct Counted {
    arena: Option<Arena<Metered>>,
    counts: Counts,
    io: Rc<Cell<Io>>,
    panic_write_len: Rc<Cell<Option<usize>>>,
}
struct Snapshot {
    memory: Metered,
    counts: Counts,
}
impl Counted {
    fn fresh() -> Self {
        let io = Rc::new(Cell::new(Io::default()));
        let panic_write_len = Rc::new(Cell::new(None));
        let memory = Metered {
            memory: VecMemory::new(),
            io: io.clone(),
            panic_write_len: panic_write_len.clone(),
        };
        Self {
            arena: Some(Arena::format(memory, CONTRACT).unwrap()),
            counts: Counts::default(),
            io,
            panic_write_len,
        }
    }
    fn arena(&self) -> &Arena<Metered> {
        self.arena.as_ref().unwrap()
    }
    fn arena_mut(&mut self) -> &mut Arena<Metered> {
        self.arena.as_mut().unwrap()
    }
    fn snapshot(&mut self) -> Snapshot {
        let memory = self.arena.take().unwrap().into_memory();
        let snapshot = Snapshot {
            memory: memory.clone(),
            counts: self.counts.clone(),
        };
        self.arena = Some(Arena::open(memory, CONTRACT).unwrap());
        snapshot
    }
    fn restore(&mut self, snapshot: Snapshot) {
        self.arena = Some(Arena::open(snapshot.memory, CONTRACT).unwrap());
        self.counts = snapshot.counts;
    }
    fn reset_measurement(&mut self) {
        self.counts.peak_bytes = self.counts.bytes;
        self.io.set(Io::default());
    }
    fn allocated(&mut self, block: Block, len: u64) {
        if block.is_null() {
            return;
        }
        assert!(
            self.counts
                .live
                .insert((block.offset(), block.generation()), len)
                .is_none()
        );
        self.counts.bytes += len;
        self.counts.peak_bytes = self.counts.peak_bytes.max(self.counts.bytes);
        self.counts.allocated += 1;
    }
    fn retired(&mut self, block: Block) {
        if block.is_null() {
            return;
        }
        self.counts.bytes -= self
            .counts
            .live
            .remove(&(block.offset(), block.generation()))
            .expect("actual owning edge retired once");
        self.counts.retired += 1;
    }
    fn assert_empty(&self) {
        assert!(self.counts.live.is_empty(), "{:?}", self.counts);
        assert_eq!(self.counts.bytes, 0);
        assert_eq!(self.counts.allocated, self.counts.retired);
    }
}
impl Storage for Counted {
    fn frame_begin(&self, writable: bool) -> cdk_rsx_engine_hylix::Result<()> { self.arena().frame_begin(writable) }
    fn frame_finish(&mut self) -> cdk_rsx_engine_hylix::Result<()> { self.arena_mut().frame_finish() }
    fn frame_discard(&self) { self.arena().frame_discard(); }

    fn allocate(&mut self, len: u64) -> Result<Block> {
        let block = self.arena_mut().allocate(len)?;
        self.allocated(block, len);
        Ok(block)
    }
    fn deallocate(&mut self, block: Block) -> Result<()> {
        self.arena_mut().deallocate(block)?;
        self.retired(block);
        Ok(())
    }
    fn resize(&mut self, block: Block, len: u64) -> Result<Block> {
        let next = self.arena_mut().resize(block, len)?;
        self.retired(block);
        self.allocated(next, len);
        Ok(next)
    }
    fn len(&self, block: Block) -> Result<u64> {
        self.arena().len(block)
    }
    fn read(&self, block: Block, at: u64, out: &mut [u8]) -> Result<()> {
        self.arena().read(block, at, out)
    }
    fn write(&mut self, block: Block, at: u64, bytes: &[u8]) -> Result<()> {
        self.arena_mut().write(block, at, bytes)
    }
}

type Row = (u64, Shared<Blob>);
fn populated(storage: &mut Counted, rows: u64) -> Map<u64, Row> {
    let mut source = Map::new();
    using(storage, || {
        ownership::scope(|o| {
            let mut map = o.map();
            for key in 0..rows {
                map.insert(
                    o.plain(key),
                    o.plain(key).pair(o.blob(&key.to_le_bytes()).shared()),
                );
            }
            map.replace(&mut source);
        });
        Ok(())
    })
    .unwrap();
    source
}
