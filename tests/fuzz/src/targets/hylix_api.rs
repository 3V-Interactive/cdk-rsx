//! Hylix collection APIs that the ownership targets do not call directly, against
//! std models and the exact-block ledger.
//!
//! Header: cache config (see Counted), initial Queue rows modulo97, which crosses
//! the 64-item prefix window. Up to128 fixed operations (op,a,b,c), op modulo16:
//! 0/1 push_back/push_front(scalar=a,len=b,seed=c); 2/3 pop_front/pop_back + retire;
//! 4 front/back reads and front_mut/back_mut scalar edit; 5 for_each_prefix(max=a,
//! accept=b) with nested Blob reads; 6 retire_front_while(max=a,accept=b); 7 Queue
//! get/get_mut(a); 8 Vec insert(a) or remove(a) by c&1; 9 Vec push, pop, first, last,
//! last_mut by a%5; 10 Vec into_transient/from_transient, reserve_exact(b%9);
//! 11 Map insert(a%64) or remove by c&1; 12 get_by, contains_by, get_mut_by(a%64);
//! 13 range and range_keys(a%64,b%64,c: start/end bound kinds) including reversed;
//! 14 Blob from_reader(len,scratch), read_range and copy; 15 carrier and Arena reopen.
//! Also: wide Queue elements beyond the 4,080-byte window and Vec::get_field.
//! Survivors are fully checked every fourth operation and at each reopen; each
//! operation has its own exact assertions, keeping throughput useful.
use super::hylix_collections_support::*;
use crate::{MAX_STEPS, input::Input};
use cdk_rsx_collections::hylix::{self, Blob, Map, Queue, Vec as HVec};
use cdk_rsx_engine_hylix::using;
use std::{
    cell::RefCell,
    collections::{BTreeMap, VecDeque},
    ops::Bound,
    rc::Rc,
};

type Row = (u64, Blob);
const WIDE: usize = 5000;
const MAX_WIDE: usize = 12;
const MAX_ROWS: usize = 192;

#[derive(cdk_rsx_engine_hylix::Codec, cdk_rsx_engine_hylix::HylixValue)]
struct Projected {
    head: u64,
    pad: [u8; 3],
    tail: u64,
}

#[derive(Clone)]
struct M {
    scalar: u64,
    bytes: Vec<u8>,
    id: Id,
}
fn row(scalar: u64, len: u8, seed: u8) -> (Row, M) {
    let bytes = pattern(1 + len as usize % 40, seed);
    let blob = Blob::from_slice(&bytes);
    let id = identity(&blob);
    (
        (scalar, blob),
        M {
            scalar,
            bytes,
            id,
        },
    )
}
fn same(r: &Row, m: &M) {
    assert_eq!(r.0, m.scalar);
    assert_eq!(identity(&r.1), m.id);
    assert_eq!(r.1.len(), m.bytes.len());
    assert_eq!(r.1.to_transient(), m.bytes);
}
fn gone(row: Row, m: &M, ledger: &Rc<RefCell<Ledger>>) {
    same(&row, m);
    hylix::retire(row);
    assert!(!ledger.borrow().contains(m.id), "row payload must retire");
}

#[derive(Default)]
struct State {
    q: Queue<Row>,
    mq: VecDeque<M>,
    v: HVec<Row>,
    mv: Vec<M>,
    map: Map<u64, Row>,
    mm: BTreeMap<u64, M>,
    wide: Queue<[u8; WIDE]>,
    mw: VecDeque<u8>,
    fields: HVec<Projected>,
    mf: Vec<(u64, u8, u64)>,
}
impl State {
    fn rows(&self) -> usize {
        self.mq.len() + self.mv.len() + self.mm.len()
    }
    fn check(&self) {
        assert_eq!(self.q.len(), self.mq.len());
        assert!(self.q.capacity() >= self.q.len());
        for (i, m) in self.mq.iter().enumerate() {
            same(&self.q.get(i).unwrap(), m);
        }
        assert!(self.q.get(self.mq.len()).is_none());
        assert_eq!(self.v.len(), self.mv.len());
        for (i, m) in self.mv.iter().enumerate() {
            same(&self.v.get(i).unwrap(), m);
        }
        assert_eq!(self.map.len(), self.mm.len());
        let mut actual = self.map.iter();
        for (k, m) in &self.mm {
            let (key, value) = actual.next().expect("map iterator ended before model");
            assert_eq!(*key, *k);
            same(&value, m);
        }
        assert!(actual.next().is_none());
        let mut seen = 0;
        let count = self.wide.for_each_prefix(usize::MAX, |value| {
            assert!(value.iter().all(|&b| b == self.mw[seen]));
            seen += 1;
            true
        });
        assert_eq!(count, self.mw.len());
        for (i, m) in self.mf.iter().enumerate() {
            assert_eq!(*self.fields.get_field(i, Projected::FIELDS.head).unwrap(), m.0);
            assert_eq!(*self.fields.get_field(i, Projected::FIELDS.tail).unwrap(), m.2);
            let whole = self.fields.get(i).unwrap();
            assert_eq!((whole.head, whole.pad, whole.tail), (m.0, [m.1; 3], m.2));
        }
        assert!(self.fields.get_field(self.mf.len(), Projected::FIELDS.head).is_none());
    }
    fn reopen(&mut self) {
        self.q = transfer(std::mem::take(&mut self.q));
        self.v = transfer(std::mem::take(&mut self.v));
        self.map = transfer(std::mem::take(&mut self.map));
        self.wide = transfer(std::mem::take(&mut self.wide));
        self.fields = transfer(std::mem::take(&mut self.fields));
    }
}
fn bound(kind: u8, key: u64) -> Bound<u64> {
    match kind % 3 {
        0 => Bound::Unbounded,
        1 => Bound::Included(key),
        _ => Bound::Excluded(key),
    }
}
fn within(key: u64, low: Bound<u64>, high: Bound<u64>) -> bool {
    (match low {
        Bound::Unbounded => true,
        Bound::Included(v) => key >= v,
        Bound::Excluded(v) => key > v,
    }) && match high {
        Bound::Unbounded => true,
        Bound::Included(v) => key <= v,
        Bound::Excluded(v) => key < v,
    }
}

pub fn run(data: &[u8]) {
    let mut input = Input::new(data);
    let mut storage = Counted::new(input.byte());
    let ledger = storage.ledger.clone();
    let initial = input.byte() % 97;
    let mut s = State::default();
    using(&mut storage, || {
        for i in 0..initial {
            let (r, m) = row(i as u64, i, i);
            s.q.push_back(r);
            s.mq.push_back(m);
        }
        s.check();
        Ok(())
    })
    .unwrap();
    for step in 0..MAX_STEPS {
        let Some(op) = input.next() else { break };
        let (a, b, c) = (input.byte(), input.byte(), input.byte());
        let room = s.rows() < MAX_ROWS;
        let op = op % 16;
        using(&mut storage, || {
            match op {
                0 | 1 if room => {
                    let (r, m) = row(a as u64, b, c);
                    if op == 0 {
                        s.q.push_back(r);
                        s.mq.push_back(m);
                    } else {
                        s.q.push_front(r);
                        s.mq.push_front(m);
                    }
                }
                2 => match (s.q.pop_front(), s.mq.pop_front()) {
                    (Some(r), Some(m)) => gone(r, &m, &ledger),
                    (None, None) => {}
                    _ => panic!("pop_front disagrees with model"),
                },
                3 => match (s.q.pop_back(), s.mq.pop_back()) {
                    (Some(r), Some(m)) => gone(r, &m, &ledger),
                    (None, None) => {}
                    _ => panic!("pop_back disagrees with model"),
                },
                4 => {
                    assert_eq!(s.q.front().is_some(), !s.mq.is_empty());
                    if let Some(m) = s.mq.front() {
                        same(&s.q.front().unwrap(), m);
                        same(&s.q.back().unwrap(), s.mq.back().unwrap());
                    }
                    if !s.mq.is_empty() {
                        let value = (a as u64) << 8 | b as u64;
                        if c & 1 == 0 {
                            s.q.front_mut().unwrap().0 = value;
                            s.mq.front_mut().unwrap().scalar = value;
                        } else {
                            s.q.back_mut().unwrap().0 = value;
                            s.mq.back_mut().unwrap().scalar = value;
                        }
                    }
                }
                5 => {
                    let (max, accept) = (a as usize % 70, b as usize % 70);
                    let mut at = 0;
                    let count = s.q.for_each_prefix(max, |value| {
                        // The documented nested read happens during the provider loan.
                        same(value, &s.mq[at]);
                        at += 1;
                        at <= accept
                    });
                    let bound = max.min(s.mq.len());
                    assert_eq!(count, bound.min(accept));
                }
                6 => {
                    let (max, accept) = (a as usize % 70, b as usize % 70);
                    let mut at = 0;
                    let expected = max.min(s.mq.len()).min(accept);
                    let removed = s.q.retire_front_while(max, |value| {
                        same(value, &s.mq[at]);
                        at += 1;
                        at <= accept
                    });
                    assert_eq!(removed, expected);
                    for _ in 0..removed {
                        let m = s.mq.pop_front().unwrap();
                        assert!(!ledger.borrow().contains(m.id), "accepted row must retire");
                    }
                }
                7 if !s.mq.is_empty() => {
                    let i = a as usize % s.mq.len();
                    same(&s.q.get(i).unwrap(), &s.mq[i]);
                    let value = (b as u64) << 8 | c as u64;
                    s.q.get_mut(i).unwrap().0 = value;
                    s.mq[i].scalar = value;
                }
                8 => {
                    if c & 1 == 0 && room {
                        let i = a as usize % (s.mv.len() + 1);
                        let (r, m) = row(b as u64, b, c);
                        s.v.insert(i, r);
                        s.mv.insert(i, m);
                    } else if !s.mv.is_empty() {
                        let i = a as usize % s.mv.len();
                        let r = s.v.remove(i);
                        let m = s.mv.remove(i);
                        gone(r, &m, &ledger);
                    }
                }
                9 => match a % 5 {
                    0 if room => {
                        let (r, m) = row(b as u64, b, c);
                        s.v.push(r);
                        s.mv.push(m);
                    }
                    1 => match (s.v.pop(), s.mv.pop()) {
                        (Some(r), Some(m)) => gone(r, &m, &ledger),
                        (None, None) => {}
                        _ => panic!("Vec pop disagrees with model"),
                    },
                    2 => {
                        assert_eq!(s.v.first().is_some(), !s.mv.is_empty());
                        if let Some(m) = s.mv.first() {
                            same(&s.v.first().unwrap(), m);
                        }
                    }
                    3 => {
                        if let Some(m) = s.mv.last() {
                            same(&s.v.last().unwrap(), m);
                        }
                    }
                    _ => {
                        if let Some(m) = s.mv.last_mut() {
                            m.scalar = b as u64;
                            s.v.last_mut().unwrap().0 = b as u64;
                        }
                    }
                },
                10 => {
                    let rows = std::mem::take(&mut s.v).into_transient();
                    assert_eq!(rows.len(), s.mv.len());
                    for (r, m) in rows.iter().zip(&s.mv) {
                        same(r, m);
                    }
                    s.v = HVec::from_transient(rows);
                    s.v.reserve_exact(b as usize % 9);
                    assert_eq!(s.v.capacity(), s.mv.len() + b as usize % 9);
                }
                11 => {
                    let key = a as u64 % 64;
                    if c & 1 == 0 {
                        if room || s.mm.contains_key(&key) {
                            let (r, m) = row(b as u64, b, c);
                            match (s.map.insert(key, r), s.mm.insert(key, m)) {
                                (Some(r), Some(m)) => gone(r, &m, &ledger),
                                (None, None) => {}
                                _ => panic!("Map insert disagrees with model"),
                            }
                        }
                    } else {
                        match (s.map.remove(&key), s.mm.remove(&key)) {
                            (Some(r), Some(m)) => gone(r, &m, &ledger),
                            (None, None) => {}
                            _ => panic!("Map remove disagrees with model"),
                        }
                    }
                }
                12 => {
                    let key = a as u64 % 64;
                    let expected = s.mm.get(&key).cloned();
                    assert_eq!(s.map.contains_by(|k| k.cmp(&key)), expected.is_some());
                    assert_eq!(s.map.contains_key(&key), expected.is_some());
                    assert_eq!(s.map.get_by(|k| k.cmp(&key)).is_some(), expected.is_some());
                    if let Some(m) = expected {
                        same(&s.map.get_by(|k| k.cmp(&key)).unwrap(), &m);
                        same(&s.map.get(&key).unwrap(), &m);
                        s.map.get_mut_by(|k| k.cmp(&key)).unwrap().0 = b as u64;
                        s.mm.get_mut(&key).unwrap().scalar = b as u64;
                        assert_eq!(s.map.get(&key).unwrap().0, b as u64);
                    } else {
                        assert!(s.map.get_mut_by(|k| k.cmp(&key)).is_none());
                    }
                }
                13 => {
                    let low = bound(c, a as u64 % 64);
                    let high = bound(c / 3, b as u64 % 64);
                    let expected: Vec<u64> = s
                        .mm
                        .keys()
                        .copied()
                        .filter(|k| within(*k, low, high))
                        .collect();
                    let mut actual = Vec::new();
                    for (key, value) in s.map.range((low, high)) {
                        same(&value, &s.mm[&*key]);
                        actual.push(*key);
                    }
                    assert_eq!(actual, expected, "range {low:?}..{high:?}");
                    let keys: Vec<u64> = s.map.range_keys((low, high)).map(|k| *k).collect();
                    assert_eq!(keys, expected, "range_keys {low:?}..{high:?}");
                }
                14 => {
                    let len = (a as usize) * 37 + b as usize % 2;
                    let source = pattern(len, c);
                    let mut scratch = vec![0xa5; 1 + b as usize % 17];
                    let blob = Blob::from_reader(len, &mut scratch, |at, out| {
                        out.copy_from_slice(&source[at..at + out.len()]);
                        Ok(())
                    });
                    assert_eq!(blob.len(), len);
                    assert_eq!(blob.to_transient(), source);
                    let start = if len == 0 { 0 } else { b as usize % len };
                    let mut out = vec![0; (len - start).min(c as usize)];
                    blob.read_range(start, &mut out);
                    assert_eq!(out, source[start..start + out.len()]);
                    let copy = blob.copy();
                    assert_eq!(copy.to_transient(), source);
                    if len != 0 {
                        assert_ne!(identity(&copy), identity(&blob));
                    }
                    hylix::retire(copy);
                    hylix::retire(blob);
                }
                15 => s.reopen(),
                _ => {
                    // Fallthrough for guarded arms: exercise bounded wide and field rows.
                    if b & 1 == 0 && s.mw.len() < MAX_WIDE {
                        s.wide.push_back([c; WIDE]);
                        s.mw.push_back(c);
                    } else if s.wide.pop_front().is_some() {
                        s.mw.pop_front();
                    }
                    if b & 2 == 0 && s.mf.len() < 32 {
                        s.fields.push(Projected {
                            head: a as u64,
                            pad: [c; 3],
                            tail: !(a as u64),
                        });
                        s.mf.push((a as u64, c, !(a as u64)));
                    } else if s.fields.pop().is_some() {
                        s.mf.pop();
                    }
                }
            }
            if op == 15 || step % 4 == 3 {
                s.check();
            }
            Ok(())
        })
        .unwrap();
        if op == 15 {
            storage.reopen();
        }
    }
    using(&mut storage, || {
        s.check();
        let State { q, mq, v, mv, map, mm, wide, fields, .. } = s;
        hylix::retire(q);
        hylix::retire(v);
        hylix::retire(map);
        hylix::retire(wide);
        hylix::retire(fields);
        for m in mq.iter().chain(&mv).chain(mm.values()) {
            assert!(!ledger.borrow().contains(m.id), "carrier retirement must reach rows");
        }
        Ok(())
    })
    .unwrap();
    ledger.borrow().empty();
}
