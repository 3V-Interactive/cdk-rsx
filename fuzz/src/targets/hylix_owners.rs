//! Vec/Queue movement and SharedCell<(_, Shared<Blob>)> ownership histories.
//!
//! Header: cache config, initial distinct cells modulo13. Operations are fixed
//! (op,a,b,c): op modulo13; a%3 selects Vec/Queue/loose, b selects its member.
//! 0 new cell; 1 share selected cell; 2 move edge; 3 retire edge; 4 edit scalar;
//! 5 replace nested Blob owner; 6 new cell sharing nested Blob; 7 Blob anchor;
//! 8 retire Blob anchor; 9 lawful conflicting-loan refusals/nonfinal retire;
//! 10 reserve/truncate/clear; 11 transfer carriers and reopen Arena;
//! 12 hold reads of every loose cell (including the >4-loan overflow path).
//! c selects destination/order, or payload/amount. At most32 cell edges,
//! 16 distinct cells and16 Blob anchors; each operation and each individual
//! cleanup release checks survivors.
use super::hylix_collections_support::*;
use crate::{MAX_STEPS, input::Input};
use cdk_rsx_collections::hylix::{self, Blob, Queue, Shared, SharedCell, Vec as HVec};
use cdk_rsx_engine_hylix::using;
use std::collections::BTreeMap;

type Cell = SharedCell<(u64, Shared<Blob>)>;
struct Actual {
    v: HVec<Cell>,
    q: Queue<Cell>,
    l: Vec<Cell>,
}
#[derive(Default)]
struct Sequences {
    v: Vec<Id>,
    q: Vec<Id>,
    l: Vec<Id>,
}
struct CellModel {
    scalar: u64,
    blob: Id,
}
impl Actual {
    fn count(&self) -> usize {
        self.v.len() + self.q.len() + self.l.len()
    }
    fn with<R>(
        &self,
        m: &Sequences,
        place: u8,
        index: u8,
        f: impl FnOnce(&Cell) -> R,
    ) -> Option<R> {
        let expected = match place % 3 {
            0 => &m.v,
            1 => &m.q,
            _ => &m.l,
        };
        if expected.is_empty() {
            return None;
        }
        let at = index as usize % expected.len();
        let visit = |cell: &Cell| {
            assert_eq!(identity(cell), expected[at], "selected sequence identity");
            f(cell)
        };
        Some(match place % 3 {
            0 => visit(&self.v.get(at).unwrap()),
            1 => visit(&self.q.get(at).unwrap()),
            _ => visit(&self.l[at]),
        })
    }
    fn push(&mut self, m: &mut Sequences, place: u8, order: u8, owner: Cell) {
        let key = identity(&owner);
        match place % 3 {
            0 => {
                let at = order as usize % (self.v.len() + 1);
                self.v.insert(at, owner);
                m.v.insert(at, key);
            }
            1 => {
                if order & 1 == 0 {
                    self.q.push_front(owner);
                    m.q.insert(0, key);
                } else {
                    self.q.push_back(owner);
                    m.q.push(key);
                }
            }
            _ => {
                self.l.push(owner);
                m.l.push(key);
            }
        }
    }
    fn take(&mut self, m: &mut Sequences, place: u8, index: u8) -> Option<Cell> {
        let (owner, key) = match place % 3 {
            0 => {
                if self.v.is_empty() {
                    return None;
                }
                let at = index as usize % self.v.len();
                (self.v.remove(at), m.v.remove(at))
            }
            1 => {
                if self.q.is_empty() {
                    return None;
                }
                if index & 1 == 0 {
                    (self.q.pop_front().unwrap(), m.q.remove(0))
                } else {
                    (self.q.pop_back().unwrap(), m.q.pop().unwrap())
                }
            }
            _ => {
                if self.l.is_empty() {
                    return None;
                }
                let at = index as usize % self.l.len();
                (self.l.remove(at), m.l.remove(at))
            }
        };
        assert_eq!(identity(&owner), key);
        Some(owner)
    }
}
fn check(
    a: &Actual,
    m: &Sequences,
    cells: &mut BTreeMap<Id, CellModel>,
    blobs: &mut BTreeMap<Id, Payload>,
    anchors: &[(Shared<Blob>, Id)],
    ledger: &Ledger,
) {
    let mut refs = BTreeMap::<Id, usize>::new();
    for key in m.v.iter().chain(&m.q).chain(&m.l) {
        *refs.entry(*key).or_default() += 1;
    }
    cells.retain(|key, _| {
        if refs.contains_key(key) {
            assert!(ledger.contains(*key));
            true
        } else {
            assert!(!ledger.contains(*key), "cell last-owner retirement");
            false
        }
    });
    let mut br = BTreeMap::<Id, usize>::new();
    for model in cells.values() {
        *br.entry(model.blob).or_default() += 1;
    }
    for (_, key) in anchors {
        *br.entry(*key).or_default() += 1;
    }
    blobs.retain(|key, p| {
        if br.contains_key(key) {
            assert!(ledger.contains(*key));
            assert!(ledger.contains(id(p.token)));
            true
        } else {
            assert!(!ledger.contains(*key), "nested last-owner retirement");
            p.retired(ledger);
            false
        }
    });
    let inspect = |owner: &Cell, key: Id| {
        assert_eq!(identity(owner), key);
        assert_eq!(owner.strong_count(), refs[&key] as u64);
        let row = owner.read();
        let cm = &cells[&key];
        assert_eq!(row.0, cm.scalar);
        assert_eq!(identity(&row.1), cm.blob);
        blobs[&cm.blob].check(&row.1, br[&cm.blob]);
    };
    assert_eq!(a.v.len(), m.v.len());
    assert_eq!(a.q.len(), m.q.len());
    assert_eq!(a.l.len(), m.l.len());
    let mut actual = a.v.iter();
    for key in &m.v {
        let v = actual.next().expect("sequence iterator ended before model");
        inspect(&v, *key);
    }
    assert!(
        actual.next().is_none(),
        "sequence iterator has unmodeled edges"
    );
    let mut actual = a.q.iter();
    for key in &m.q {
        let v = actual.next().expect("sequence iterator ended before model");
        inspect(&v, *key);
    }
    assert!(
        actual.next().is_none(),
        "sequence iterator has unmodeled edges"
    );
    let mut actual = a.l.iter();
    for key in &m.l {
        let v = actual.next().expect("sequence iterator ended before model");
        inspect(v, *key);
    }
    assert!(
        actual.next().is_none(),
        "sequence iterator has unmodeled edges"
    );
    for (owner, key) in anchors {
        assert_eq!(identity(owner), *key);
        blobs[key].check(owner, br[key]);
    }
}
fn new_cell(
    a: &mut Actual,
    m: &mut Sequences,
    cells: &mut BTreeMap<Id, CellModel>,
    blobs: &mut BTreeMap<Id, Payload>,
    place: u8,
    seed: u8,
) {
    let (blob, p) = new_shared(seed, seed.wrapping_mul(13));
    let bid = identity(&blob);
    assert!(blobs.insert(bid, p).is_none());
    let cell = Cell::new((seed as u64, blob));
    assert!(
        cells
            .insert(
                identity(&cell),
                CellModel {
                    scalar: seed as u64,
                    blob: bid
                }
            )
            .is_none()
    );
    a.push(m, place, seed, cell);
}
pub fn run(data: &[u8]) {
    let mut input = Input::new(data);
    let mut storage = Counted::new(input.byte());
    let ledger = storage.ledger.clone();
    let initial = input.byte() % 13;
    let mut a = Actual {
        v: HVec::new(),
        q: Queue::new(),
        l: Vec::new(),
    };
    let mut m = Sequences::default();
    let mut cells = BTreeMap::new();
    let mut blobs = BTreeMap::new();
    let mut anchors = Vec::new();
    using(&mut storage, || {
        for k in 0..initial {
            new_cell(&mut a, &mut m, &mut cells, &mut blobs, 2, k);
        }
        check(&a, &m, &mut cells, &mut blobs, &anchors, &ledger.borrow());
        Ok(())
    })
    .unwrap();
    for _ in 0..MAX_STEPS {
        let Some(op) = input.next() else { break };
        let place = input.byte();
        let index = input.byte();
        let c = input.byte();
        if op % 13 == 11 {
            a.v = transfer(a.v);
            a.q = transfer(a.q);
            a.l = a.l.into_iter().map(transfer).collect();
            storage.reopen();
        }
        using(&mut storage, || {
            match op % 13 {
                0 => {
                    if a.count() < 32 && cells.len() < 16 {
                        new_cell(&mut a, &mut m, &mut cells, &mut blobs, c, index);
                    }
                }
                1 => {
                    if a.count() < 32 {
                        if let Some(owner) = a.with(&m, place, index, |cell| {
                            let owner = cell.share();
                            assert_eq!(identity(&owner), identity(cell));
                            owner
                        }) {
                            a.push(&mut m, c, index, owner);
                        }
                    }
                }
                2 => {
                    if let Some(owner) = a.take(&mut m, place, index) {
                        a.push(&mut m, c, index, owner);
                    }
                }
                3 => {
                    if let Some(owner) = a.take(&mut m, place, index) {
                        hylix::retire(owner);
                    }
                }
                4 => {
                    a.with(&m, place, index, |cell| {
                        let key = identity(cell);
                        let mut row = cell.edit();
                        let model = cells.get_mut(&key).unwrap();
                        assert_eq!(row.0, model.scalar);
                        model.scalar = model.scalar.wrapping_add(c as u64);
                        row.0 = model.scalar;
                    });
                }
                5 => {
                    a.with(&m, place, index, |cell| {
                        let (blob, p) = new_shared(c, index);
                        let bid = identity(&blob);
                        assert!(blobs.insert(bid, p).is_none());
                        let mut row = cell.edit();
                        assert_eq!(identity(&row.1), cells[&identity(cell)].blob);
                        hylix::replace(&mut row.1, blob);
                        cells.get_mut(&identity(cell)).unwrap().blob = bid;
                    });
                }
                6 => {
                    if a.count() < 32 && cells.len() < 16 {
                        if let Some((scalar, blob)) = a.with(&m, place, index, |cell| {
                            let row = cell.read();
                            let model = &cells[&identity(cell)];
                            assert_eq!(row.0, model.scalar);
                            assert_eq!(identity(&row.1), model.blob);
                            let blob = row.1.share();
                            assert_eq!(identity(&blob), model.blob);
                            (model.scalar.wrapping_add(c as u64), blob)
                        }) {
                            let bid = identity(&blob);
                            let owner = Cell::new((scalar, blob));
                            assert!(
                                cells
                                    .insert(identity(&owner), CellModel { scalar, blob: bid })
                                    .is_none()
                            );
                            a.push(&mut m, c, index, owner);
                        }
                    }
                }
                7 => {
                    if anchors.len() < 16 {
                        if let Some(blob) = a.with(&m, place, index, |cell| {
                            let blob = cell.read().1.share();
                            assert_eq!(identity(&blob), cells[&identity(cell)].blob);
                            blob
                        }) {
                            let key = identity(&blob);
                            anchors.push((blob, key));
                        }
                    }
                }
                8 => {
                    if !anchors.is_empty() {
                        let (blob, _) = anchors.remove(index as usize % anchors.len());
                        hylix::retire(blob);
                    }
                }
                9 => {
                    a.with(&m, place, index, |cell| {
                        let first = cell.read();
                        let second = cell.read();
                        assert!(cell.try_edit().is_err());
                        let alias = cell.share();
                        hylix::retire(alias);
                        drop(second);
                        drop(first);
                        let mut writer = cell.edit();
                        assert!(cell.try_read().is_err());
                        assert!(cell.try_edit().is_err());
                        let alias = cell.share();
                        hylix::retire(alias);
                        let model = cells.get_mut(&identity(cell)).unwrap();
                        assert_eq!(writer.0, model.scalar);
                        model.scalar = model.scalar.wrapping_add(c as u64);
                        writer.0 = model.scalar;
                    });
                }
                10 => match c % 4 {
                    0 => a.v.reserve_exact(index as usize % 33),
                    1 => a.q.reserve(index as usize % 33),
                    2 => {
                        let n = index as usize % (a.v.len() + 1);
                        a.v.truncate(n);
                        m.v.truncate(n);
                    }
                    _ => {
                        a.q.clear();
                        m.q.clear();
                    }
                },
                12 => {
                    let guards = a.l.iter().map(|cell| cell.read()).collect::<Vec<_>>();
                    for cell in &a.l {
                        assert!(cell.try_edit().is_err());
                    }
                    for guard in &guards {
                        assert!(blobs.contains_key(&identity(&guard.1)));
                    }
                    drop(guards);
                }
                _ => {}
            }
            check(&a, &m, &mut cells, &mut blobs, &anchors, &ledger.borrow());
            Ok(())
        })
        .unwrap();
    }
    using(&mut storage, || {
        let mut turn = 0u8;
        while a.count() != 0 {
            let place = turn % 3;
            turn = turn.wrapping_add(1);
            if let Some(owner) = a.take(&mut m, place, turn) {
                hylix::retire(owner);
                check(&a, &m, &mut cells, &mut blobs, &anchors, &ledger.borrow());
            }
        }
        while !anchors.is_empty() {
            let (owner, _) = anchors.remove(anchors.len() / 2);
            hylix::retire(owner);
            check(&a, &m, &mut cells, &mut blobs, &anchors, &ledger.borrow());
        }
        assert!(cells.is_empty());
        assert!(blobs.is_empty());
        hylix::retire(a.v);
        hylix::retire(a.q);
        Ok(())
    })
    .unwrap();
    ledger.borrow().empty();
}
