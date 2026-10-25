#[path = "../dense.rs"]
mod dense;
use cdk_rsx_store::{
    collections::{map::Map, sequence::Deque},
    memory::{Memory, VecMemory},
    *,
};
use std::{cell::RefCell, collections::BTreeSet, rc::Rc};
#[derive(Default)]
struct Meter {
    enabled: bool,
    reads: u64,
    writes: u64,
    read_bytes: u64,
    write_bytes: u64,
    regions: BTreeSet<u64>,
}
struct Traced {
    inner: VecMemory,
    meter: Rc<RefCell<Meter>>,
}
impl Traced {
    fn hit(&self, o: u64, n: usize, write: bool) {
        let mut m = self.meter.borrow_mut();
        if !m.enabled {
            return;
        }
        if write {
            m.writes += 1;
            m.write_bytes += n as u64
        } else {
            m.reads += 1;
            m.read_bytes += n as u64
        }
        if n > 0 {
            for r in o / 65536..=(o + n as u64 - 1) / 65536 {
                m.regions.insert(r);
            }
        }
    }
}
impl Memory for Traced {
    fn fresh_store_id(&self) -> Result<StoreId> {
        self.inner.fresh_store_id()
    }
    fn len(&self) -> u64 {
        self.inner.len()
    }
    fn grow_to(&mut self, n: u64) -> Result<()> {
        self.inner.grow_to(n)
    }
    fn read(&self, o: u64, b: &mut [u8]) -> Result<()> {
        self.hit(o, b.len(), false);
        self.inner.read(o, b)
    }
    fn write(&mut self, o: u64, b: &[u8]) -> Result<()> {
        self.hit(o, b.len(), true);
        self.inner.write(o, b)
    }
    fn with_bytes<T>(
        &self,
        o: u64,
        n: usize,
        s: &mut Vec<u8>,
        f: impl FnOnce(&[u8]) -> Result<T>,
    ) -> Result<T> {
        self.hit(o, n, false);
        self.inner.with_bytes(o, n, s, f)
    }
}
fn sample(m: &Rc<RefCell<Meter>>, name: &str, n: u64, backend: &str, ops: u64, f: impl FnOnce()) {
    *m.borrow_mut() = Meter {
        enabled: true,
        ..Default::default()
    };
    f();
    let x = m.borrow();
    println!(
        "{backend},{n},{name},{ops},{},{},{},{},{}",
        x.reads,
        x.writes,
        x.read_bytes,
        x.write_bytes,
        x.regions.len()
    );
}
fn main() {
    println!(
        "backend,population,case,operations,reads,writes,read_bytes,write_bytes,distinct_64k_regions"
    );
    for n in [10000u64, 100000] {
        for backend in [0, 1] {
            let meter = Rc::new(RefCell::new(Meter::default()));
            let mem = Traced {
                inner: VecMemory::new(),
                meter: meter.clone(),
            };
            if backend == 0 {
                let mut s = Store::format(mem).unwrap();
                let (map, q) = s
                    .write(OwnerId(1), |w| {
                        Ok((Map::<u64, u64>::new(w)?, Deque::<u64>::new(w)?))
                    })
                    .unwrap();
                for from in (0..n).step_by(512) {
                    s.write(OwnerId(1), |w| {
                        for i in from..(from + 512).min(n) {
                            let k = i * 7919 % n;
                            map.put(w, k, k * 3)?;
                        }
                        Ok(())
                    })
                    .unwrap();
                }
                for from in (0..n).step_by(512) {
                    s.write(OwnerId(1), |w| {
                        for i in from..(from + 512).min(n) {
                            q.push_back(w, i)?;
                        }
                        Ok(())
                    })
                    .unwrap();
                }
                for ops in [1, 32] {
                    sample(&meter, "map_hit", n, "current", ops, || {
                        s.read(OwnerId(1), |r| {
                            for i in 0..ops {
                                let k = (i * 313 + 17) % n;
                                assert_eq!(map.get(r, &k)?, Some(k * 3));
                            }
                            Ok(())
                        })
                        .unwrap()
                    });
                    sample(&meter, "deque_get", n, "current", ops, || {
                        s.read(OwnerId(1), |r| {
                            for i in 0..ops {
                                let k = (i * 313 + 17) % n;
                                assert_eq!(q.get(r, k)?, Some(k));
                            }
                            Ok(())
                        })
                        .unwrap()
                    });
                    sample(&meter, "map_replace", n, "current", ops, || {
                        s.write(OwnerId(1), |w| {
                            for i in 0..ops {
                                let k = (i * 313 + 17) % n;
                                map.put(w, k, k * 3)?;
                            }
                            Ok(())
                        })
                        .unwrap()
                    });
                }
            } else {
                let mut s = dense::Dense::new(mem).unwrap();
                let map = Map::<u64, u64>::new(&mut s).unwrap();
                let q = Deque::<u64>::new(&mut s).unwrap();
                for i in 0..n {
                    let k = i * 7919 % n;
                    map.put(&mut s, k, k * 3).unwrap();
                }
                for i in 0..n {
                    q.push_back(&mut s, i).unwrap();
                }
                for ops in [1, 32] {
                    sample(&meter, "map_hit", n, "dense", ops, || {
                        for i in 0..ops {
                            let k = (i * 313 + 17) % n;
                            assert_eq!(map.get(&s, &k).unwrap(), Some(k * 3));
                        }
                    });
                    sample(&meter, "deque_get", n, "dense", ops, || {
                        for i in 0..ops {
                            let k = (i * 313 + 17) % n;
                            assert_eq!(q.get(&s, k).unwrap(), Some(k));
                        }
                    });
                    sample(&meter, "map_replace", n, "dense", ops, || {
                        for i in 0..ops {
                            let k = (i * 313 + 17) % n;
                            map.put(&mut s, k, k * 3).unwrap();
                        }
                    });
                }
            }
        }
    }
}
