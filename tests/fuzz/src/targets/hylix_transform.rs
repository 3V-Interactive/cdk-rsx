//! Consuming, synchronous collection migrations over real Hylix ownership.
//!
//! Header: cache config, source rows modulo129, displaced-target rows modulo9.
//! Up to128 fixed operations (op,a,b,c), op modulo8:
//! 0 values: remove obsolete Blob, add/remove a1024-byte field, add c to counter;
//!   odd a requests one source-node-sized scratch Blob (pattern b) in a mapper
//!   following a node release, while at least one later row is still unread;
//! 1 map: filter keys divisible by2+a%5; key=(old+b%16)/(1+c%8), add a to counter;
//! 2 insert key=a%192, data=b/c; 3 remove key=a%192; 4 pop_first;
//! 5 scalar edit key=a%192; 6 carrier/Arena reopen; 7 check inclusive range a..b.
//! map replaces a separately populated target, including exact retirement of
//! displaced rows. Later iterations reuse emptied sources/targets. Every row's
//! child payloads are checked immediately before its own conversion, and every
//! not-yet-visited row at FULL_CHECK_INTERVAL callbacks; the independent std model
//! checks filtering, collision winners and identities. Cleanup inspects each row
//! just before removing it and sweeps survivors at the same interval, so nothing
//! retires unseen. Checking every row after every step was quadratic in both places.
use super::hylix_collections_support::*;
use crate::{MAX_STEPS, input::Input};
use cdk_rsx_collections::hylix::{self, Blob, Map, Shared, ownership, transform};
use cdk_rsx_engine_hylix::{using, with_storage_read};
use std::collections::{BTreeMap, BTreeSet};

type Row = (u64, Shared<Blob>);
type Old = (Blob, Row);
type Wide = ([u8; 1024], Row);
#[derive(Clone)]
struct Model {
    scalar: u64,
    object: Id,
}
struct Tables {
    old: Map<u64, Old>,
    compact: Map<u64, Row>,
    wide: Map<u64, Wide>,
    sink: Map<u64, Row>,
    mode: u8,
    pad: u8,
}
impl Tables {
    fn remove(&mut self, key: &u64) -> bool {
        match self.mode {
            0 => self.old.remove(key).map(hylix::retire).is_some(),
            1 => self.compact.remove(key).map(hylix::retire).is_some(),
            _ => self.wide.remove(key).map(hylix::retire).is_some(),
        }
    }
    fn pop(&mut self) -> Option<u64> {
        match self.mode {
            0 => self.old.pop_first().map(|(k, v)| {
                hylix::retire(v);
                k
            }),
            1 => self.compact.pop_first().map(|(k, v)| {
                hylix::retire(v);
                k
            }),
            _ => self.wide.pop_first().map(|(k, v)| {
                hylix::retire(v);
                k
            }),
        }
    }
    /// Compare the one current row a cleanup step is about to retire.
    fn inspect_key(
        &self,
        key: u64,
        m: &Model,
        objects: &BTreeMap<Id, Payload>,
        obsolete: &BTreeMap<Id, Payload>,
    ) {
        match self.mode {
            0 => {
                let row = self.old.get(&key).expect("old row before removal");
                assert_eq!(leading_block(&row.0), obsolete[&m.object].token);
                assert_eq!(row.0.to_transient(), obsolete[&m.object].bytes);
                inspect(&row.1, m, objects);
            }
            1 => inspect(&self.compact.get(&key).expect("compact row before removal"), m, objects),
            _ => {
                let row = self.wide.get(&key).expect("wide row before removal");
                assert_eq!(row.0, [self.pad; 1024]);
                inspect(&row.1, m, objects);
            }
        }
    }
    fn reopen(&mut self) {
        self.old = transfer(std::mem::take(&mut self.old));
        self.compact = transfer(std::mem::take(&mut self.compact));
        self.wide = transfer(std::mem::take(&mut self.wide));
        self.sink = transfer(std::mem::take(&mut self.sink));
    }
}
fn blob_model(blob: &Blob, bytes: Vec<u8>) -> Payload {
    Payload {
        token: leading_block(blob),
        bytes,
    }
}
fn insert(
    t: &mut Tables,
    m: &mut BTreeMap<u64, Model>,
    objects: &mut BTreeMap<Id, Payload>,
    obsolete: &mut BTreeMap<Id, Payload>,
    key: u64,
    b: u8,
    c: u8,
) {
    let (owner, p) = new_shared(b, c);
    let oid = identity(&owner);
    assert!(objects.insert(oid, p).is_none());
    let scalar = ((b as u64) << 8) | c as u64;
    let replaced = match t.mode {
        0 => {
            let bytes = pattern(1 + c as usize % 37, b);
            let old = Blob::from_slice(&bytes);
            assert!(obsolete.insert(oid, blob_model(&old, bytes)).is_none());
            t.old
                .insert(key, (old, (scalar, owner)))
                .map(hylix::retire)
                .is_some()
        }
        1 => t
            .compact
            .insert(key, (scalar, owner))
            .map(hylix::retire)
            .is_some(),
        _ => t
            .wide
            .insert(key, ([t.pad; 1024], (scalar, owner)))
            .map(hylix::retire)
            .is_some(),
    };
    assert_eq!(
        replaced,
        m.insert(
            key,
            Model {
                scalar,
                object: oid
            }
        )
        .is_some()
    );
}
fn inspect(row: &Row, m: &Model, objects: &BTreeMap<Id, Payload>) {
    assert_eq!(row.0, m.scalar);
    assert_eq!(identity(&row.1), m.object);
    objects[&m.object].check(&row.1, 1);
}
fn check(
    t: &Tables,
    m: &BTreeMap<u64, Model>,
    sink: &BTreeMap<u64, Model>,
    objects: &mut BTreeMap<Id, Payload>,
    obsolete: &mut BTreeMap<Id, Payload>,
    ledger: &Ledger,
) {
    let live = m
        .values()
        .chain(sink.values())
        .map(|r| r.object)
        .collect::<BTreeSet<_>>();
    assert_eq!(live.len(), m.len() + sink.len());
    objects.retain(|key, p| {
        if live.contains(key) {
            assert!(ledger.contains(*key));
            assert!(ledger.contains(id(p.token)));
            true
        } else {
            assert!(
                !ledger.contains(*key),
                "filtered/replaced child record leaked"
            );
            p.retired(ledger);
            false
        }
    });
    obsolete.retain(|key, p| {
        if t.mode == 0 && m.values().any(|r| r.object == *key) {
            assert!(ledger.contains(id(p.token)));
            p.check_unread();
            true
        } else {
            p.retired(ledger);
            false
        }
    });
    match t.mode {
        0 => {
            assert_eq!(t.old.len(), m.len());
            assert!(t.compact.is_empty() && t.wide.is_empty());
            let mut actual = t.old.iter();
            for (mk, mr) in m {
                let (k, row) = actual.next().expect("old iterator ended before model");
                assert_eq!(*k, *mk);
                assert_eq!(leading_block(&row.0), obsolete[&mr.object].token);
                assert_eq!(row.0.to_transient(), obsolete[&mr.object].bytes);
                inspect(&row.1, mr, objects);
            }
            assert!(actual.next().is_none(), "iterator has unmodeled rows");
        }
        1 => {
            assert_eq!(t.compact.len(), m.len());
            assert!(t.old.is_empty() && t.wide.is_empty());
            let mut actual = t.compact.iter();
            for (mk, mr) in m {
                let (k, row) = actual.next().expect("compact iterator ended before model");
                assert_eq!(*k, *mk);
                inspect(&row, mr, objects);
            }
            assert!(actual.next().is_none(), "iterator has unmodeled rows");
        }
        _ => {
            assert_eq!(t.wide.len(), m.len());
            assert!(t.old.is_empty() && t.compact.is_empty());
            let mut actual = t.wide.iter();
            for (mk, mr) in m {
                let (k, row) = actual.next().expect("wide iterator ended before model");
                assert_eq!(*k, *mk);
                assert_eq!(row.0, [t.pad; 1024]);
                inspect(&row.1, mr, objects);
            }
            assert!(actual.next().is_none(), "iterator has unmodeled rows");
        }
    }
    assert_eq!(t.sink.len(), sink.len());
    let mut actual = t.sink.iter();
    for (mk, mr) in sink {
        let (k, row) = actual.next().expect("sink iterator ended before model");
        assert_eq!(*k, *mk);
        inspect(&row, mr, objects);
    }
    assert!(actual.next().is_none(), "sink iterator has unmodeled rows");
}
fn unread(
    order: &[Model],
    at: usize,
    objects: &BTreeMap<Id, Payload>,
    obsolete: &BTreeMap<Id, Payload>,
    ledger: &Ledger,
) {
    // The next row is always checked, so no damage is consumed unseen. A full sweep
    // at the interval reports damage sooner, without a quadratic cost per transform.
    let end = if at % crate::FULL_CHECK_INTERVAL == 0 { order.len() } else { at + 1 };
    for row in &order[at..end] {
        assert!(ledger.contains(row.object));
        let payload = &objects[&row.object];
        assert!(ledger.contains(id(payload.token)));
        payload.check_unread();
        if let Some(old) = obsolete.get(&row.object) {
            assert!(ledger.contains(id(old.token)));
            old.check_unread();
        }
    }
}

pub fn run(data: &[u8]) {
    exercise(data);
}

/// Smoke requires actual reuse for the authored witness. Arbitrary fuzz
/// inputs need not select this operation or get the same allocator placement.
pub fn assert_reuse_witness(data: &[u8]) {
    assert!(exercise(data), "missing mapper reuse with unread source rows");
}

fn exercise(data: &[u8]) -> bool {
    let mut reused_with_unread = false;
    let mut input = Input::new(data);
    let mut storage = Counted::new(input.byte());
    let ledger = storage.ledger.clone();
    let initial = input.byte() as usize % 129;
    let displaced = input.byte() % 9;
    let mut t = Tables {
        old: Map::new(),
        compact: Map::new(),
        wide: Map::new(),
        sink: Map::new(),
        mode: 0,
        pad: 0,
    };
    let mut m = BTreeMap::new();
    let mut sink = BTreeMap::new();
    let mut objects = BTreeMap::new();
    let mut obsolete = BTreeMap::new();
    using(&mut storage, || {
        for k in 0..initial {
            insert(
                &mut t,
                &mut m,
                &mut objects,
                &mut obsolete,
                ((k * 71) % 193) as u64,
                k as u8,
                (k * 13) as u8,
            );
        }
        for k in 0..displaced {
            let (owner, p) = new_shared(k, k + 19);
            let key = identity(&owner);
            objects.insert(key, p);
            t.sink.insert(k as u64, (k as u64, owner));
            sink.insert(
                k as u64,
                Model {
                    scalar: k as u64,
                    object: key,
                },
            );
        }
        check(&t, &m, &sink, &mut objects, &mut obsolete, &ledger.borrow());
        Ok(())
    })
    .unwrap();
    for step in 0..MAX_STEPS {
        let Some(op) = input.next() else { break };
        let a = input.byte();
        let b = input.byte();
        let c = input.byte();
        if op % 8 == 6 {
            t.reopen();
            storage.reopen();
        }
        using(&mut storage, || {
            match op % 8 {
                0 => {
                    let order = m.values().cloned().collect::<Vec<_>>();
                    let mut at = 0;
                    let width = match t.mode {
                        0 => Map::<u64, Old>::node_bytes(),
                        1 => Map::<u64, Row>::node_bytes(),
                        _ => Map::<u64, Wide>::node_bytes(),
                    };
                    let mut scratch_requested = a & 1 != 0;
                    ledger.borrow_mut().take_release();
                    let mut before_conversion = |at: usize| {
                        unread(&order, at, &objects, &obsolete, &ledger.borrow());
                        if !scratch_requested || at + 1 >= order.len() {
                            return;
                        }
                        // Only Drain frees node-sized blocks here. Obsolete Blobs
                        // retired by the previous callback are at most 37 bytes.
                        let Some((old, n)) = ledger.borrow_mut().take_release() else { return };
                        if n != width as u64 {
                            return;
                        }
                        scratch_requested = false;
                        let bytes = pattern(width, b);
                        let scratch = Blob::from_slice(&bytes);
                        let token = leading_block(&scratch);
                        assert!(ledger.borrow().contains(id(token)));
                        assert!(!ledger.borrow().contains(id(old)));
                        with_storage_read(|s| {
                            assert_eq!(s.len(token)?, n);
                            assert!(s.len(old).is_err());
                            Ok(())
                        })
                        .unwrap();
                        // Force a full suffix check while scratch is live.
                        unread(&order[at..], 0, &objects, &obsolete, &ledger.borrow());
                        assert_eq!(scratch.to_transient(), bytes);
                        if token.offset() == old.offset() {
                            assert_ne!(token.generation(), old.generation());
                            reused_with_unread = true;
                        }
                        hylix::retire(scratch);
                        assert!(!ledger.borrow().contains(id(token)));
                    };
                    ownership::scope(|o| match t.mode {
                        0 => {
                            transform::values(o, o.take(&mut t.old), |row| {
                                before_conversion(at);
                                let (old, row) = row.split();
                                drop(old);
                                let (counter, payload) = row.split();
                                assert_eq!(counter.into_plain(), order[at].scalar);
                                at += 1;
                                o.plain([c; 1024]).pair(
                                    o.plain(order[at - 1].scalar.wrapping_add(c as u64))
                                        .pair(payload),
                                )
                            })
                            .replace(&mut t.wide);
                            t.mode = 2;
                            t.pad = c;
                        }
                        1 => {
                            transform::values(o, o.take(&mut t.compact), |row| {
                                before_conversion(at);
                                let (counter, payload) = row.split();
                                assert_eq!(counter.into_plain(), order[at].scalar);
                                at += 1;
                                o.plain([c; 1024]).pair(
                                    o.plain(order[at - 1].scalar.wrapping_add(c as u64))
                                        .pair(payload),
                                )
                            })
                            .replace(&mut t.wide);
                            t.mode = 2;
                            t.pad = c;
                        }
                        _ => {
                            transform::values(o, o.take(&mut t.wide), |row| {
                                before_conversion(at);
                                let (padding, row) = row.split();
                                assert_eq!(padding.into_plain(), [t.pad; 1024]);
                                let (counter, payload) = row.split();
                                assert_eq!(counter.into_plain(), order[at].scalar);
                                at += 1;
                                o.plain(order[at - 1].scalar.wrapping_add(c as u64))
                                    .pair(payload)
                            })
                            .replace(&mut t.compact);
                            t.mode = 1;
                        }
                    });
                    assert_eq!(at, order.len());
                    for r in m.values_mut() {
                        r.scalar = r.scalar.wrapping_add(c as u64);
                    }
                }
                1 => {
                    let order = m.values().cloned().collect::<Vec<_>>();
                    let keys = m.keys().copied().collect::<Vec<_>>();
                    let mut at = 0;
                    let filter = 2 + (a as u64 % 5);
                    let shift = b as u64 % 16;
                    let divisor = 1 + c as u64 % 8;
                    ownership::scope(|o| match t.mode {
                        0 => {
                            transform::map(o, o.take(&mut t.old), |key, row| {
                                unread(&order, at, &objects, &obsolete, &ledger.borrow());
                                let key = key.into_plain();
                                assert_eq!(key, keys[at]);
                                let (old, row) = row.split();
                                drop(old);
                                let (counter, payload) = row.split();
                                assert_eq!(counter.into_plain(), order[at].scalar);
                                at += 1;
                                (key % filter != 0).then(|| {
                                    (
                                        o.plain((key + shift) / divisor),
                                        o.plain(order[at - 1].scalar.wrapping_add(a as u64))
                                            .pair(payload),
                                    )
                                })
                            })
                            .replace(&mut t.sink);
                        }
                        1 => {
                            transform::map(o, o.take(&mut t.compact), |key, row| {
                                unread(&order, at, &objects, &obsolete, &ledger.borrow());
                                let key = key.into_plain();
                                assert_eq!(key, keys[at]);
                                let (counter, payload) = row.split();
                                assert_eq!(counter.into_plain(), order[at].scalar);
                                at += 1;
                                (key % filter != 0).then(|| {
                                    (
                                        o.plain((key + shift) / divisor),
                                        o.plain(order[at - 1].scalar.wrapping_add(a as u64))
                                            .pair(payload),
                                    )
                                })
                            })
                            .replace(&mut t.sink);
                        }
                        _ => {
                            transform::map(o, o.take(&mut t.wide), |key, row| {
                                unread(&order, at, &objects, &obsolete, &ledger.borrow());
                                let key = key.into_plain();
                                assert_eq!(key, keys[at]);
                                let (pad, row) = row.split();
                                assert_eq!(pad.into_plain(), [t.pad; 1024]);
                                let (counter, payload) = row.split();
                                assert_eq!(counter.into_plain(), order[at].scalar);
                                at += 1;
                                (key % filter != 0).then(|| {
                                    (
                                        o.plain((key + shift) / divisor),
                                        o.plain(order[at - 1].scalar.wrapping_add(a as u64))
                                            .pair(payload),
                                    )
                                })
                            })
                            .replace(&mut t.sink);
                        }
                    });
                    assert_eq!(at, order.len());
                    let mut next = BTreeMap::new();
                    for (key, row) in &m {
                        if key % filter != 0 {
                            let mut row = row.clone();
                            row.scalar = row.scalar.wrapping_add(a as u64);
                            next.insert((key + shift) / divisor, row);
                        }
                    }
                    m = next;
                    sink.clear();
                    std::mem::swap(&mut t.compact, &mut t.sink);
                    t.mode = 1;
                }
                2 => {
                    if m.len() < 128 || m.contains_key(&(a as u64 % 192)) {
                        insert(
                            &mut t,
                            &mut m,
                            &mut objects,
                            &mut obsolete,
                            a as u64 % 192,
                            b,
                            c,
                        );
                    }
                }
                3 => {
                    let key = a as u64 % 192;
                    assert_eq!(t.remove(&key), m.remove(&key).is_some());
                }
                4 => assert_eq!(t.pop(), m.pop_first().map(|(k, _)| k)),
                5 => {
                    let key = a as u64 % 192;
                    if let Some(row) = m.get_mut(&key) {
                        row.scalar = row.scalar.wrapping_add(c as u64);
                        match t.mode {
                            0 => t.old.get_mut(&key).unwrap().1.0 = row.scalar,
                            1 => t.compact.get_mut(&key).unwrap().0 = row.scalar,
                            _ => t.wide.get_mut(&key).unwrap().1.0 = row.scalar,
                        }
                    }
                }
                7 => {
                    let lo = (a as u64).min(b as u64);
                    let hi = (a as u64).max(b as u64);
                    let expected = m
                        .range(lo..=hi)
                        .map(|(k, r)| (*k, r.scalar))
                        .collect::<Vec<_>>();
                    let actual = match t.mode {
                        0 => t
                            .old
                            .range(lo..=hi)
                            .map(|(k, r)| (*k, r.1.0))
                            .collect::<Vec<_>>(),
                        1 => t
                            .compact
                            .range(lo..=hi)
                            .map(|(k, r)| (*k, r.0))
                            .collect::<Vec<_>>(),
                        _ => t
                            .wide
                            .range(lo..=hi)
                            .map(|(k, r)| (*k, r.1.0))
                            .collect::<Vec<_>>(),
                    };
                    assert_eq!(actual, expected);
                }
                _ => {}
            }
            if crate::full_check(step) {
                check(&t, &m, &sink, &mut objects, &mut obsolete, &ledger.borrow());
            } else {
                // Later unread checks read every remaining entry, so retired ones
                // must leave each step. Their exact retirement is still asserted.
                obsolete.retain(|key, p| {
                    let live = t.mode == 0 && m.values().any(|r| r.object == *key);
                    if !live {
                        p.retired(&ledger.borrow());
                    }
                    live
                });
            }
            Ok(())
        })
        .unwrap();
    }
    using(&mut storage, || {
        let mut removed = 0;
        while !m.is_empty() {
            let key = *m.keys().nth(m.len() / 2).unwrap();
            t.inspect_key(key, &m[&key], &objects, &obsolete);
            assert!(t.remove(&key));
            m.remove(&key);
            if crate::full_check(removed) {
                check(&t, &m, &sink, &mut objects, &mut obsolete, &ledger.borrow());
            }
            removed += 1;
        }
        while let Some((key, model)) = sink.pop_first() {
            inspect(&t.sink.get(&key).expect("sink row before removal"), &model, &objects);
            hylix::retire(t.sink.remove(&key).unwrap());
            if crate::full_check(removed) {
                check(&t, &m, &sink, &mut objects, &mut obsolete, &ledger.borrow());
            }
            removed += 1;
        }
        // Skipped full checks leave retired objects unpruned; this one settles them.
        check(&t, &m, &sink, &mut objects, &mut obsolete, &ledger.borrow());
        assert!(objects.is_empty() && obsolete.is_empty());
        hylix::retire(t.old);
        hylix::retire(t.compact);
        hylix::retire(t.wide);
        hylix::retire(t.sink);
        Ok(())
    })
    .unwrap();
    ledger.borrow().empty();
    reused_with_unread
}
