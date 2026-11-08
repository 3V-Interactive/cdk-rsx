//! Hylix scoped owners, shared snapshots, cells and read-only frames.
//!
//! Header: cache config (see Counted). Fixed operations (op,a,b,c), op modulo12:
//! 0 rebuild the queue through a scoped owner; 1 the vector; 2 map edits through owners;
//! 3 the set; 4 replace the string; 5 discard temporaries of every shape, which must
//! retire them all; 6 replace an optional owner; 7 take, edit and restore the queue;
//! 8 shared aliases through snapshots; 9 shared cells through snapshots; 10 unique
//! cells including into_inner; 11 read everything in a read-only frame, then reopen.
//! The ledger proves each displaced or discarded owner retires exactly once.
use super::hylix_collections_support::*;
use crate::{MAX_STEPS, input::Input};
use cdk_rsx_collections::hylix::{
    self, Blob, Cell, Map, Queue, Set, Shared, SharedCell, String as HString, Vec as HVec, ownership,
};
use cdk_rsx_engine_hylix::{using, using_read};
use std::collections::{BTreeMap, BTreeSet, VecDeque};

#[derive(Clone)]
struct Row {
    bytes: Vec<u8>,
    id: Id,
}
fn row_of(blob: &Blob, bytes: Vec<u8>) -> Row {
    Row { id: identity(blob), bytes }
}
struct Fields {
    backlog: Queue<Blob>,
    list: HVec<Blob>,
    names: Map<u64, Blob>,
    tags: Set<u64>,
    label: HString,
    maybe: Option<Blob>,
    shared: Vec<Shared<Blob>>,
    cells: Vec<SharedCell<u64>>,
    unique: Option<Cell<u64>>,
}
#[derive(Default)]
struct Model {
    backlog: VecDeque<Row>,
    list: Vec<Row>,
    names: BTreeMap<u64, Row>,
    tags: BTreeSet<u64>,
    label: String,
    maybe: Option<Row>,
    shared: Option<Vec<u8>>,
    cell: u64,
    unique: u64,
}
fn check(f: &Fields, m: &Model, ledger: &Ledger) {
    assert_eq!(f.backlog.len(), m.backlog.len());
    for (i, row) in m.backlog.iter().enumerate() {
        let got = f.backlog.get(i).unwrap();
        assert_eq!((identity(&*got), got.to_transient()), (row.id, row.bytes.clone()));
    }
    assert_eq!(f.list.len(), m.list.len());
    for (i, row) in m.list.iter().enumerate() {
        let got = f.list.get(i).unwrap();
        assert_eq!((identity(&*got), got.to_transient()), (row.id, row.bytes.clone()));
    }
    assert_eq!(f.names.len(), m.names.len());
    let mut names = f.names.iter();
    for (k, row) in &m.names {
        let (key, got) = names.next().expect("map iterator ended early");
        assert_eq!(*key, *k);
        assert_eq!((identity(&*got), got.to_transient()), (row.id, row.bytes.clone()));
    }
    assert!(names.next().is_none());
    assert_eq!(f.tags.iter().map(|t| *t).collect::<Vec<_>>(), m.tags.iter().copied().collect::<Vec<_>>());
    assert_eq!(f.label.to_transient(), m.label);
    assert!(f.label.eq_str(&m.label));
    assert!(!f.label.eq_str(&format!("{}x", m.label)));
    match (&f.maybe, &m.maybe) {
        (Some(blob), Some(row)) => {
            assert_eq!((identity(blob), blob.to_transient()), (row.id, row.bytes.clone()));
        }
        (None, None) => {}
        _ => panic!("optional owner disagrees with the model"),
    }
    if let Some(bytes) = &m.shared {
        for alias in &f.shared {
            assert_eq!(alias.strong_count(), f.shared.len() as u64);
            assert_eq!(alias.read().to_transient(), *bytes);
            assert_eq!(alias.snapshot().strong_count(), f.shared.len() as u64);
            assert_eq!(alias.snapshot().clone().read().to_transient(), *bytes);
            assert!(Shared::ptr_eq(alias, &f.shared[0]));
        }
    }
    for alias in &f.cells {
        assert_eq!(*alias.read(), m.cell);
        assert_eq!(*alias.snapshot().read(), m.cell);
        assert_eq!(alias.strong_count(), f.cells.len() as u64);
        assert_eq!(alias.identity(), f.cells[0].identity());
        assert!(SharedCell::ptr_eq(alias, &f.cells[0]));
    }
    if let Some(cell) = &f.unique {
        assert_eq!(*cell.read(), m.unique);
    }
    let _ = ledger;
}
fn blob_bytes(a: u8, b: u8) -> Vec<u8> {
    pattern(1 + a as usize % 64, b)
}
pub fn run(data: &[u8]) {
    let mut input = Input::new(data);
    let mut storage = Counted::new(input.byte());
    let ledger = storage.ledger.clone();
    let mut m = Model::default();
    let mut f = using(&mut storage, || {
        Ok(Fields {
            backlog: Queue::new(),
            list: HVec::new(),
            names: Map::new(),
            tags: Set::new(),
            label: HString::from_str(""),
            maybe: None,
            shared: Vec::new(),
            cells: Vec::new(),
            unique: None,
        })
    })
    .unwrap();
    for step in 0..MAX_STEPS {
        let Some(op) = input.next() else { break };
        let (a, b, c) = (input.byte(), input.byte(), input.byte());
        let op = op % 12;
        if op == 11 {
            using_read(&storage, || {
                check(&f, &m, &ledger.borrow());
                Ok(())
            })
            .unwrap();
            storage.reopen();
            continue;
        }
        using(&mut storage, || {
            let gone = |row: &Row| assert!(!ledger.borrow().contains(row.id), "displaced owner lives on");
            match op {
                0 => {
                    let old = std::mem::take(&mut m.backlog);
                    let mut fresh = VecDeque::new();
                    ownership::scope(|o| {
                        let mut next = o.queue::<Blob>();
                        for i in 0..a % 9 {
                            let bytes = blob_bytes(b.wrapping_add(i), c);
                            let blob = o.blob(&bytes);
                            fresh.push_back(row_of(&blob, bytes));
                            next.push_back(blob);
                        }
                        if c & 1 != 0 && next.pop_front().is_some() {
                            fresh.pop_front();
                        }
                        if c & 2 != 0 && next.pop_back().is_some() {
                            fresh.pop_back();
                        }
                        let _displaced = next.replace(&mut f.backlog);
                    });
                    old.iter().for_each(gone);
                    m.backlog = fresh;
                }
                1 => {
                    let old = std::mem::take(&mut m.list);
                    let mut fresh = Vec::new();
                    ownership::scope(|o| {
                        let mut next = o.vector::<Blob>();
                        for i in 0..a % 9 {
                            let bytes = blob_bytes(b.wrapping_add(i), c);
                            let blob = o.blob(&bytes);
                            fresh.push(row_of(&blob, bytes));
                            next.push(blob);
                        }
                        if c & 1 != 0 && next.pop().is_some() {
                            fresh.pop();
                        }
                        let _displaced = next.replace(&mut f.list);
                    });
                    old.iter().for_each(gone);
                    m.list = fresh;
                }
                2 => {
                    let key = a as u64 % 32;
                    ownership::scope(|o| match c % 3 {
                        0 => {
                            let bytes = blob_bytes(b, c);
                            let blob = o.blob(&bytes);
                            let row = row_of(&blob, bytes);
                            let old = o.insert(&mut f.names, o.plain(key), blob);
                            let want = m.names.insert(key, row);
                            assert_eq!(old.is_some(), want.is_some());
                            drop(old);
                            want.iter().for_each(gone);
                        }
                        1 => {
                            let old = o.remove(&mut f.names, &key);
                            let want = m.names.remove(&key);
                            assert_eq!(old.is_some(), want.is_some());
                            drop(old);
                            want.iter().for_each(gone);
                        }
                        _ => {
                            let old = o.pop_first(&mut f.names);
                            let want = m.names.pop_first();
                            match (old, want) {
                                (Some(pair), Some((k, row))) => {
                                    let (owned_key, value) = pair.split();
                                    assert_eq!(*owned_key, k);
                                    assert_eq!(value.to_transient(), row.bytes);
                                    drop(value);
                                    gone(&row);
                                }
                                (None, None) => {}
                                _ => panic!("pop_first disagrees with the model"),
                            }
                        }
                    });
                }
                3 => {
                    let mut fresh = BTreeSet::new();
                    ownership::scope(|o| {
                        let mut next = o.set::<u64>();
                        for i in 0..a % 16 {
                            let tag = (b as u64 + i as u64 * 3) % 24;
                            assert_eq!(next.insert(o.plain(tag)), fresh.insert(tag));
                        }
                        if c & 1 != 0 {
                            let first = next.pop_first().map(|t| *t);
                            assert_eq!(first, fresh.pop_first());
                        }
                        let _displaced = next.replace(&mut f.tags);
                    });
                    m.tags = fresh;
                }
                4 => {
                    let text: String = (0..a % 12).map(|i| ["a", "é", "🦀"][(b as usize + i as usize) % 3]).collect();
                    ownership::scope(|o| {
                        let _displaced = o.string(&text).replace(&mut f.label);
                    });
                    let copy = f.label.copy();
                    assert_eq!(copy.to_transient(), text);
                    if !text.is_empty() {
                        assert_ne!(identity(&copy), identity(&f.label));
                    }
                    hylix::retire(copy);
                    m.label = text;
                }
                5 => {
                    let before = ledger.borrow().live_len();
                    ownership::scope(|o| {
                        let bytes = blob_bytes(a, b);
                        drop(o.blob(&bytes));
                        drop(o.string("temporary"));
                        drop(o.blob(&bytes).some());
                        drop(o.blob(&bytes).cell());
                        drop(o.blob(&bytes).shared());
                        drop(o.blob(&bytes).pair(o.string("second")));
                        let (first, second) = o.blob(&bytes).pair(o.blob(&bytes)).split();
                        drop(second);
                        let mut queue = o.queue::<Blob>();
                        queue.push_back(first);
                        queue.push_back(o.blob(&bytes));
                        drop(queue);
                        let mut vector = o.vector::<Blob>();
                        vector.push(o.blob(&bytes));
                        drop(vector);
                        let mut map = o.map::<u64, Blob>();
                        assert!(map.insert(o.plain(1), o.blob(&bytes)).is_none());
                        assert!(map.insert(o.plain(1), o.blob(&bytes)).is_some());
                        drop(map);
                        let mut set = o.set::<u64>();
                        set.insert(o.plain(c as u64));
                        drop(set);
                    });
                    assert_eq!(ledger.borrow().live_len(), before, "a discarded temporary leaked");
                }
                6 => {
                    let old = m.maybe.take();
                    if a & 1 == 0 {
                        let bytes = blob_bytes(b, c);
                        ownership::scope(|o| {
                            let blob = o.blob(&bytes);
                            m.maybe = Some(row_of(&blob, bytes.clone()));
                            let _displaced = blob.some().replace(&mut f.maybe);
                        });
                    } else {
                        ownership::scope(|o| drop(o.take(&mut f.maybe)));
                    }
                    old.iter().for_each(gone);
                }
                7 => {
                    ownership::scope(|o| {
                        let mut queue = o.take(&mut f.backlog);
                        assert_eq!(f.backlog.len(), 0, "take left the field populated");
                        if a & 1 == 0 {
                            let bytes = blob_bytes(b, c);
                            let blob = o.blob(&bytes);
                            m.backlog.push_back(row_of(&blob, bytes));
                            queue.push_back(blob);
                        } else if let Some(front) = queue.pop_front() {
                            let row = m.backlog.pop_front().unwrap();
                            assert_eq!(front.to_transient(), row.bytes);
                            drop(front);
                            gone(&row);
                        }
                        let _empty = queue.replace(&mut f.backlog);
                    });
                }
                8 => {
                    if f.shared.is_empty() || a & 7 == 0 {
                        let retired: Vec<_> = f.shared.drain(..).collect();
                        retired.into_iter().for_each(hylix::retire);
                        let bytes = blob_bytes(b, c);
                        f.shared.push(Shared::new(Blob::from_slice(&bytes)));
                        m.shared = Some(bytes);
                    } else if a & 1 == 0 && f.shared.len() < 8 {
                        let alias = f.shared[0].snapshot().clone().share();
                        f.shared.push(alias);
                    } else if f.shared.len() > 1 {
                        let alias = f.shared.pop().unwrap();
                        hylix::retire(alias);
                    }
                }
                9 => {
                    if f.cells.is_empty() {
                        m.cell = b as u64;
                        f.cells.push(SharedCell::new(m.cell));
                    } else if a & 3 == 0 && f.cells.len() < 8 {
                        let alias = f.cells[0].snapshot().share();
                        f.cells.push(alias);
                    } else if a & 3 == 1 {
                        m.cell = ((b as u64) << 8) | c as u64;
                        *f.cells[0].snapshot().edit() = m.cell;
                    } else {
                        let alias = f.cells.pop().unwrap();
                        hylix::retire(alias);
                    }
                }
                10 => match (f.unique.take(), a & 1) {
                    (None, _) => {
                        m.unique = b as u64;
                        f.unique = Some(Cell::new(m.unique));
                    }
                    (Some(cell), 0) => {
                        m.unique ^= c as u64;
                        *cell.edit() = m.unique;
                        f.unique = Some(cell);
                    }
                    (Some(cell), _) => assert_eq!(cell.into_inner(), m.unique),
                },
                _ => {}
            }
            if crate::full_check(step) {
                check(&f, &m, &ledger.borrow());
            }
            Ok(())
        })
        .unwrap();
    }
    using(&mut storage, || {
        check(&f, &m, &ledger.borrow());
        let Fields { backlog, list, names, tags, label, maybe, shared, cells, unique } = f;
        hylix::retire(backlog);
        hylix::retire(list);
        hylix::retire(names);
        hylix::retire(tags);
        hylix::retire(label);
        hylix::retire(maybe);
        shared.into_iter().for_each(hylix::retire);
        cells.into_iter().for_each(hylix::retire);
        if let Some(cell) = unique {
            cell.into_inner();
        }
        Ok(())
    })
    .unwrap();
    ledger.borrow().empty();
}
