//! Raw-Store mechanism probe with one module root, ordinary scope finalization,
//! automatic eight-unit cleanup and complete bounded final drain. Not an app or IC benchmark.
use cdk_rsx_store::{
    Memory, MemoryContract, Persistent, Result, Retained, Store, StoreId, VecMemory,
    module::Module, retained::Cell,
};
use std::{cell::Cell as Counter, rc::Rc, time::Instant};

#[derive(Clone, Copy, Default)]
struct Counts {
    read_calls: u64,
    read_bytes: u64,
    write_calls: u64,
    write_bytes: u64,
    loans: u64,
    mutable_loans: u64,
}
struct Measured {
    bytes: VecMemory,
    counts: Rc<Counter<Counts>>,
}
impl Measured {
    fn observe(&self, f: impl FnOnce(&mut Counts)) {
        let mut n = self.counts.get();
        f(&mut n);
        self.counts.set(n)
    }
}
// SAFETY: uniquely owned Vec backing; shared counters cannot change its bytes.
unsafe impl Memory for Measured {
    fn fresh_store_id(&self) -> Result<StoreId> {
        self.bytes.fresh_store_id()
    }
    fn expected_store_id(&self) -> Option<StoreId> {
        self.bytes.expected_store_id()
    }
    fn len(&self) -> u64 {
        self.bytes.len()
    }
    fn grow_to(&mut self, n: u64) -> Result<()> {
        self.bytes.grow_to(n)
    }
    fn read(&self, p: u64, out: &mut [u8]) -> Result<()> {
        self.observe(|n| {
            n.read_calls += 1;
            n.read_bytes += out.len() as u64
        });
        self.bytes.read(p, out)
    }
    fn write(&mut self, p: u64, data: &[u8]) -> Result<()> {
        self.observe(|n| {
            n.write_calls += 1;
            n.write_bytes += data.len() as u64
        });
        self.bytes.write(p, data)
    }
    fn with_retained_bytes<T>(
        &self,
        p: u64,
        n: usize,
        f: impl FnOnce(&[u8]) -> Result<T>,
    ) -> Result<T> {
        self.observe(|n| n.loans += 1);
        self.bytes.with_retained_bytes(p, n, f)
    }
    fn with_retained_bytes_mut<T>(
        &mut self,
        p: u64,
        n: usize,
        f: impl FnOnce(&mut [u8]) -> Result<T>,
    ) -> Result<T> {
        self.observe(|n| n.mutable_loans += 1);
        self.bytes.with_retained_bytes_mut(p, n, f)
    }
    fn with_retained_region<T>(
        &self,
        f: impl FnOnce(cdk_rsx_store::memory::RetainedRegion<'_>) -> Result<T>,
    ) -> Result<T> {
        self.observe(|n| n.loans += 1);
        self.bytes.with_retained_region(f)
    }
    fn with_retained_region_mut<T>(
        &mut self,
        f: impl FnOnce(cdk_rsx_store::memory::RetainedRegionMut<'_>) -> Result<T>,
    ) -> Result<T> {
        self.observe(|n| n.mutable_loans += 1);
        self.bytes.with_retained_region_mut(f)
    }
    fn with_retained_pair<T>(
        &mut self,
        a: (u64, usize),
        b: (u64, usize),
        f: impl FnOnce(&[u8], &mut [u8]) -> Result<T>,
    ) -> Result<T> {
        self.observe(|n| n.mutable_loans += 1);
        self.bytes.with_retained_pair(a, b, f)
    }
}
#[repr(C)]
#[derive(Clone, Copy, Retained)]
struct Head<const N: usize, const ANCHORS: usize> {
    sequence: u64,
    anchors: [Cell<u64>; ANCHORS],
    payload: [Cell<u64>; N],
}
mod memory {
    pub mod v1 {
        use super::super::*;
        #[derive(Persistent, MemoryContract)]
        pub struct Memory<const N: usize, const ANCHORS: usize> {
            pub head: Option<Cell<Head<N, ANCHORS>>>,
            pub a: Option<Cell<u64>>,
            pub b: Option<Cell<u64>>,
        }
    }
}
#[derive(Clone, Copy)]
struct Measurement {
    nanos: u128,
    counts: Counts,
}
fn measure<T>(
    counter: &Counter<Counts>,
    f: impl FnOnce() -> Result<T>,
) -> Result<(T, Measurement)> {
    counter.set(Counts::default());
    let start = Instant::now();
    let value = f()?;
    Ok((
        value,
        Measurement {
            nanos: start.elapsed().as_nanos(),
            counts: counter.get(),
        },
    ))
}
fn print_phase(name: &str, m: Measurement) {
    let n = m.counts;
    print!(
        "\"{name}\":{{\"nanos\":{},\"read_calls\":{},\"read_bytes\":{},\"write_calls\":{},\"write_bytes\":{},\"loans\":{},\"mutable_loans\":{}}}",
        m.nanos, n.read_calls, n.read_bytes, n.write_calls, n.write_bytes, n.loans, n.mutable_loans
    );
}
fn run<const N: usize, const ANCHORS: usize>(kind: &str, loops: usize) -> Result<()> {
    let counts = Rc::new(Counter::new(Counts::default()));
    let mut store = Store::format(Measured {
        bytes: VecMemory::new(),
        counts: counts.clone(),
    })?;
    let root = Module::<memory::v1::Memory<N, ANCHORS>>::create(&mut store, |_| {
        Ok(memory::v1::Memory {
            head: None,
            a: None,
            b: None,
        })
    })?;
    let baseline = store.stats()?.live_resources;
    let (_, populate) = measure(&counts, || {
        root.update(&mut store, |w, r| {
            let a = Cell::new(w, 11u64)?;
            let b = Cell::new(w, 22u64)?;
            let head = Cell::new(
                w,
                Head {
                    sequence: 0,
                    anchors: std::array::from_fn(|i| if i % 2 == 0 { a } else { b }),
                    payload: [a; N],
                },
            )?;
            r.a = Some(a);
            r.b = Some(b);
            r.head = Some(head);
            Ok(())
        })
    })?;
    let (_, updates) = measure(&counts, || {
        for step in 0..loops {
            root.update(&mut store, |w, r| {
                let handle = r.head.unwrap();
                let mut head = handle.get(w)?;
                head.sequence += 1;
                if kind != "unchanged" {
                    head.payload = [if step % 2 == 0 {
                        r.b.unwrap()
                    } else {
                        r.a.unwrap()
                    }; N];
                }
                handle.set(w, head)
            })?;
        }
        Ok(())
    })?;
    root.read(&store, |r, saved| {
        let head = saved.head.unwrap().get(r)?;
        assert_eq!(head.sequence, loops as u64);
        let a = saved.a.unwrap();
        let b = saved.b.unwrap();
        let in_a = kind == "unchanged" || loops % 2 == 0;
        assert!(
            head.payload
                .iter()
                .all(|child| *child == if in_a { a } else { b })
        );
        assert_eq!(a.get(r)?, 11);
        assert_eq!(b.get(r)?, 22);
        let anchor = ANCHORS as u64 / 2;
        use cdk_rsx_store::StoreRead;
        assert_eq!(
            r.inbound_refs(a.id())?,
            1 + anchor + if in_a { N as u64 } else { 0 }
        );
        assert_eq!(
            r.inbound_refs(b.id())?,
            1 + anchor + if !in_a { N as u64 } else { 0 }
        );
        Ok(())
    })?;
    let (units, cleanup) = measure(&counts, || {
        root.update(&mut store, |_, r| {
            r.head = None;
            r.a = None;
            r.b = None;
            Ok(())
        })?;
        let mut units = 0;
        loop {
            let progress = store.reclaim(root.owner(), 1)?;
            assert!(progress.work_units <= 1);
            units += progress.work_units;
            if !progress.pending {
                break;
            }
            assert!(units < 1000)
        }
        assert_eq!(store.stats()?.live_resources, baseline);
        Ok(units)
    })?;
    print!(
        "{{\"case\":\"{kind}\",\"multiplicity\":{N},\"anchors\":{ANCHORS},\"updates\":{loops},\"head_bytes\":{},\"reclaim_units\":{units},\"final_resources\":{baseline},\"total_nanos\":{},\"phases\":{{",
        size_of::<Head<N, ANCHORS>>(),
        populate.nanos + updates.nanos + cleanup.nanos
    );
    print_phase("populate", populate);
    print!(",");
    print_phase("updates", updates);
    print!(",");
    print_phase("cleanup", cleanup);
    println!("}}}}");
    Ok(())
}
fn main() -> Result<()> {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    let kind = &args[0];
    let multiplicity = args[1].parse::<usize>().unwrap();
    let loops = args[2].parse::<usize>().unwrap();
    assert!(matches!(kind.as_str(), "new" | "existing" | "unchanged"));
    macro_rules! dispatch {
        ($n:expr) => {
            if kind == "existing" {
                run::<$n, 2>(kind, loops)
            } else {
                run::<$n, 0>(kind, loops)
            }
        };
    }
    match multiplicity {
        1 => dispatch!(1),
        3 => dispatch!(3),
        8 => dispatch!(8),
        32 => dispatch!(32),
        _ => panic!("unsupported multiplicity"),
    }
}
