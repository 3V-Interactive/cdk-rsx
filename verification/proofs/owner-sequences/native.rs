//! One logical sequence backed independently by both collections on both engines.
#![cfg(test)]
use cdk_rsx_collections::{hylix, nyxus};
use cdk_rsx_engine_hylix::{Arena, using};
use cdk_rsx_platform::memory::VecMemory;
use graph::Outcome::{self, Busy, Commit, Refusal};

#[allow(dead_code)]
mod graph {
    include!(env!("CDK_RSX_GRAPH_HELPER"));
}

#[derive(Default)]
struct Owner {
    stable: hylix::Vec<i32>,
    heap: nyxus::Vec<i32>,
    ring: hylix::Queue<i32>,
    queue: nyxus::Queue<i32>,
}

impl Drop for Owner {
    fn drop(&mut self) {
        hylix::retire(std::mem::take(&mut self.stable));
        hylix::retire(std::mem::take(&mut self.ring));
    }
}

impl Owner {
    fn image(&self) -> Vec<i32> {
        let v = self.stable.to_transient();
        assert_eq!(v.as_slice(), self.heap.as_slice());
        assert!(self.queue.iter().copied().eq(v.iter().copied()));
        assert_eq!(v, self.ring.to_transient());
        let mut encoded = vec![i32::try_from(v.len()).unwrap()];
        encoded.extend(v);
        encoded
    }

    fn step(&mut self, &(op, x): &(i32, i32)) -> (Outcome, Vec<i32>) {
        let mut reply = vec![];
        let n = self.heap.len();
        let mid = n / 2;
        let i = usize::try_from(x).unwrap();
        match op {
            1..=3 if n == 3 => return (Busy, reply),
            1 => {
                self.heap.insert(0, x);
                self.stable.insert(0, x);
                self.ring.push_front(x);
                self.queue.push_front(x);
            }
            2 => {
                self.heap.push(x);
                self.stable.push(x);
                self.ring.push_back(x);
                self.queue.push_back(x);
            }
            3 => {
                self.heap.insert(mid, x);
                self.stable.insert(mid, x);
                self.queue.insert(mid, x);
                // Hylix Queue has no arbitrary insert. Move the front
                // temporarily, independently of the Vec used for checking.
                let front = (0..mid)
                    .map(|_| self.ring.pop_front().unwrap())
                    .collect::<Vec<_>>();
                self.ring.push_front(x);
                for item in front.into_iter().rev() {
                    self.ring.push_front(item);
                }
            }
            4 if n == 0 => return (Refusal, reply),
            4 => {
                self.heap[mid] = x;
                *self.stable.get_mut(mid).unwrap() = x;
                self.queue[mid] = x;
                *self.ring.get_mut(mid).unwrap() = x;
            }
            5 if i >= n => return (Refusal, reply),
            5 => {
                let v = self.heap.remove(i);
                assert_eq!(self.stable.remove(i), v);
                assert_eq!(self.queue.remove(i), Some(v));
                let front = (0..i)
                    .map(|_| self.ring.pop_front().unwrap())
                    .collect::<Vec<_>>();
                assert_eq!(self.ring.pop_front(), Some(v));
                for item in front.into_iter().rev() {
                    self.ring.push_front(item);
                }
                reply.push(v);
            }
            6 => {
                let prefix = self.ring.for_each_prefix(i, |&v| v == 0);
                assert_eq!(self.ring.retire_front_while(i, |&v| v == 0), prefix);
                while reply.len() < i && self.queue.front() == Some(&0) {
                    reply.push(self.queue.pop_front().unwrap());
                    assert_eq!(self.stable.remove(0), 0);
                    self.heap.remove(0);
                }
                assert_eq!(prefix, reply.len());
            }
            7 => {
                self.heap.truncate(i);
                self.stable.truncate(i);
                self.queue.truncate(i);
                while self.ring.len() > i {
                    self.ring.pop_back();
                }
            }
            8 => {
                let v = self.heap.get(i).copied();
                assert_eq!(self.stable.get(i).as_deref().copied(), v);
                assert_eq!(self.queue.get(i).copied(), v);
                assert_eq!(self.ring.get(i).as_deref().copied(), v);
                reply.extend(v);
            }
            9 => {
                let v = self.ring.pop_front();
                assert_eq!(self.queue.pop_front(), v);
                if n != 0 {
                    assert_eq!(Some(self.stable.remove(0)), v);
                    assert_eq!(Some(self.heap.remove(0)), v);
                }
                reply.extend(v);
            }
            10 => {
                let v = self.ring.pop_back();
                assert_eq!(self.queue.pop_back(), v);
                assert_eq!(self.stable.pop(), v);
                assert_eq!(self.heap.pop(), v);
                reply.extend(v);
            }
            _ => unreachable!(),
        }
        (Commit, reply)
    }
}

#[test]
fn compare_sequences() {
    let wrong_end = std::env::var("SEQUENCE_WRONG_END").unwrap() == "1";
    let actions: Vec<_> = (1..=10)
        .flat_map(|op| {
            let end = match op {
                1..=4 => 1,
                5..=8 => 3,
                _ => 0,
            };
            (0..=end).map(move |x| (op, x))
        })
        .collect();
    let mut arena = Arena::format(VecMemory::new(), [88; 32]).unwrap();
    using(&mut arena, || {
        graph::explore(
            Owner::default,
            &actions,
            |&(op, x)| vec![op, x],
            Owner::image,
            |s, a| {
                // Both engines agree on the wrong operation. The independent
                // graph must still expose the changed reply and successor.
                if wrong_end && a.0 == 9 {
                    s.step(&(10, 0))
                } else {
                    s.step(a)
                }
            },
        );

        // A separate wrapped prefix crosses both the ring boundary and
        // Hylix's 64-item read window. Exercise the first refusal as well.
        let mut ring = hylix::Queue::<u64>::with_capacity(150);
        let cap = ring.capacity();
        for v in 0..cap {
            ring.push_back(v as u64);
        }
        for v in 0..cap - 32 {
            assert_eq!(ring.pop_front(), Some(v as u64));
        }
        for v in cap..cap + 96 {
            ring.push_back(v as u64);
        }
        let accept = |v: &u64| *v != (cap + 43) as u64;
        assert_eq!(ring.for_each_prefix(100, accept), 75);
        assert_eq!(ring.retire_front_while(100, accept), 75);
        assert_eq!(ring.capacity(), cap);
        assert!(
            ring.iter()
                .map(|v| *v)
                .eq((cap + 43..cap + 96).map(|v| v as u64))
        );
        hylix::retire(ring);
        Ok(())
    })
    .unwrap();
}
