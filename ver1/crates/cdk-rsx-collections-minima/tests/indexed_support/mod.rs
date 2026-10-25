#![allow(dead_code)]
use cdk_rsx_engine_minima::{Arena, Result};
use cdk_rsx_platform::memory::{Memory, VecMemory};
use std::{cell::RefCell, rc::Rc};

#[derive(Default, Debug, Clone, PartialEq, Eq)]
pub struct Counts {
    pub reads: Vec<(u64, usize)>,
    pub writes: Vec<(u64, usize)>,
    pub grows: usize,
}
impl Counts {
    pub fn read_bytes(&self) -> usize {
        self.reads.iter().map(|(_, len)| len).sum()
    }
    pub fn write_bytes(&self) -> usize {
        self.writes.iter().map(|(_, len)| len).sum()
    }
    pub fn assert_span_reads(&self, width: usize, records: usize) {
        assert_eq!(self.reads.len(), records, "{self:?}");
        assert!(
            self.reads
                .iter()
                .all(|(at, len)| *len == width && at / 4096 == (at + *len as u64 - 1) / 4096),
            "{self:?}"
        );
    }
    pub fn assert_node_reads(&self, nodes: usize) {
        assert_eq!(self.reads.len(), nodes, "{self:?}");
        assert!(
            self.reads
                .iter()
                .all(|(at, len)| at % 4096 == 0 && *len == 4096),
            "{self:?}"
        );
    }
    pub fn assert_record_writes(&self, width: usize, records: usize) {
        assert_eq!(self.writes.len(), records, "{self:?}");
        assert!(
            self.writes
                .iter()
                .all(|(at, len)| *len == width && at / 4096 == (at + *len as u64 - 1) / 4096),
            "{self:?}"
        );
    }
}

#[derive(Clone, Default)]
pub struct Counter(Rc<RefCell<Counts>>);
impl Counter {
    pub fn reset(&self) {
        *self.0.borrow_mut() = Counts::default();
    }
    pub fn counts(&self) -> Counts {
        self.0.borrow().clone()
    }
}

pub struct CountingMemory {
    bytes: VecMemory,
    counter: Counter,
}
// SAFETY: this wrapper owns its VecMemory exclusively. Shared aliases expose
// only observation counters; all byte operations forward unchanged.
unsafe impl Memory for CountingMemory {
    fn len(&self) -> u64 {
        self.bytes.len()
    }
    fn grow_to(&mut self, new_len: u64) -> Result<()> {
        self.counter.0.borrow_mut().grows += 1;
        self.bytes.grow_to(new_len)
    }
    fn read(&self, at: u64, out: &mut [u8]) -> Result<()> {
        self.counter.0.borrow_mut().reads.push((at, out.len()));
        self.bytes.read(at, out)
    }
    fn write(&mut self, at: u64, input: &[u8]) -> Result<()> {
        self.counter.0.borrow_mut().writes.push((at, input.len()));
        self.bytes.write(at, input)
    }
}

pub fn storage() -> (Arena<CountingMemory>, Counter) {
    let counter = Counter::default();
    let memory = CountingMemory {
        bytes: VecMemory::new(),
        counter: counter.clone(),
    };
    (Arena::format(memory).unwrap(), counter)
}

pub fn random(state: &mut u64) -> u64 {
    *state ^= *state << 13;
    *state ^= *state >> 7;
    *state ^= *state << 17;
    *state
}
