//! Actual owned-key Map and scalar Set against std ordered models.
//!
//! Header: cache config:u8, initial rows:u8 modulo97. Then up to128 fixed
//! four-byte operations (op,a,b,c), missing operands zero. op modulo12:
//! 0/1 put key=a%128,counter=(b<<8)|c; op 1 with c bit7 transfers the
//! full balance from a to b (both keys must exist); 2 remove; 3 remove_entry;
//! 4 pop_first; 5 edit scalar/padding; 6 inclusive bounded range a..b;
//! 7 Set(insert/remove/pop/range selected by c%4); 8 retain row as alias;
//! 9 retire alias a; 10 clear map or Set (a%2); 11 carrier+Arena reopen.
//! Padded nested values deliberately lower tree fanout so bounded histories
//! reach splits, both deletion directions and root shrink. Keys own storage.
//! A second Set indexes funded rows, including transitions to/from stored zero.
use super::hylix_collections_support::*;
use crate::{MAX_STEPS, input::Input};
use cdk_rsx_collections::hylix::{self, Blob, Map, Set, Shared, String as HString};
use cdk_rsx_engine_hylix::using;
use std::collections::{BTreeMap, BTreeSet};
use std::ops::Bound;

type Row = (u64, Shared<Blob>, [u8; 512]);
#[derive(Clone)]
struct Model {
    key: u64,
    scalar: u64,
    object: Id,
    pad: u8,
}
impl Model {
    fn check(&self, row: &Row) {
        assert_eq!(row.0, self.scalar);
        assert_eq!(identity(&row.1), self.object);
        assert_eq!(row.2, [self.pad; 512]);
    }
}
#[derive(Default)]
struct Coverage {
    miss_collapsed: bool,
    debit_funded_zero_on_collapse: bool,
    reopened: bool,
}

fn index(funded: &mut Set<u64>, key: u64, scalar: u64) {
    if scalar == 0 {
        funded.remove(&key);
    } else {
        funded.insert(key);
    }
}
fn retire_pair(pair: (HString, Row), text: &str, m: &Model, funded: &mut Set<u64>) {
    assert_eq!(pair.0.to_transient(), text);
    m.check(&pair.1);
    assert_eq!(funded.remove(&m.key), m.scalar != 0);
    hylix::retire(pair);
}
fn name(k: u8) -> String {
    format!(
        "key-{:03}-{}",
        k % 128,
        "x".repeat((k as usize % 128) * 7 % 31)
    )
}
fn refs(m: &BTreeMap<String, Model>, anchors: &[(Shared<Blob>, Id)]) -> BTreeMap<Id, usize> {
    let mut r = BTreeMap::new();
    for x in m.values() {
        *r.entry(x.object).or_default() += 1;
    }
    for (_, x) in anchors {
        *r.entry(*x).or_default() += 1;
    }
    r
}
fn check(
    map: &Map<HString, Row>,
    funded: &Set<u64>,
    set: &Set<u64>,
    model: &BTreeMap<String, Model>,
    sm: &BTreeSet<u64>,
    anchors: &[(Shared<Blob>, Id)],
    objects: &mut BTreeMap<Id, Payload>,
    ledger: &Ledger,
) {
    let refs = refs(model, anchors);
    objects.retain(|key, p| {
        if !refs.contains_key(key) {
            assert!(!ledger.contains(*key), "shared record leaked");
            p.retired(ledger);
            false
        } else {
            assert!(ledger.contains(*key));
            assert!(ledger.contains(id(p.token)));
            true
        }
    });
    assert_eq!(map.len(), model.len());
    assert_eq!(map.is_empty(), model.is_empty());
    let root = leading_block(map);
    assert_eq!(root.is_null(), model.is_empty());
    if !root.is_null() {
        assert!(ledger.contains(id(root)));
    }
    let positive = model.values().filter(|m| m.scalar > 0).map(|m| m.key);
    assert_eq!(funded.len(), positive.clone().count());
    assert!(funded.iter().map(|n| *n).eq(positive));
    // Stored length alone does not prove that traversal reaches every row.
    let mut actual = map.iter();
    for (text, m) in model {
        let (k, v) = actual.next().expect("map iterator ended before model");
        assert_eq!(k.to_transient(), *text);
        m.check(&v);
        objects[&m.object].check(&v.1, refs[&m.object]);
        let found = map.get(text.as_str()).unwrap();
        m.check(&found);
    }
    assert!(actual.next().is_none(), "map iterator has unmodeled rows");
    for (v, key) in anchors {
        assert_eq!(identity(v), *key);
        objects[key].check(v, refs[key]);
    }
    assert_eq!(set.len(), sm.len());
    assert_eq!(
        set.iter().map(|x| *x).collect::<Vec<_>>(),
        sm.iter().copied().collect::<Vec<_>>()
    );
}
fn put(
    map: &mut Map<HString, Row>,
    funded: &mut Set<u64>,
    model: &mut BTreeMap<String, Model>,
    objects: &mut BTreeMap<Id, Payload>,
    key: u8,
    a: u8,
    b: u8,
) {
    let text = name(key);
    let (owner, p) = new_shared(a, b);
    let oid = identity(&owner);
    assert!(objects.insert(oid, p).is_none());
    let scalar = ((a as u64) << 8) | b as u64;
    let key = (key % 128) as u64;
    let old = map.insert(HString::from_str(&text), (scalar, owner, [b; 512]));
    index(funded, key, scalar);
    let previous = model.insert(
        text,
        Model {
            key,
            scalar,
            object: oid,
            pad: b,
        },
    );
    assert_eq!(old.is_some(), previous.is_some());
    if let Some(old) = old {
        previous.unwrap().check(&old);
        hylix::retire(old);
    }
}

pub fn run(data: &[u8]) {
    exercise(data);
}
pub fn check_deletion_seed(data: &[u8]) {
    let seen = exercise(data);
    assert!(
        seen.miss_collapsed,
        "missing-key merge did not retire both nodes"
    );
    assert!(
        seen.debit_funded_zero_on_collapse,
        "full debit must fund a stored zero and collapse the root"
    );
    assert!(seen.reopened, "depleted map must reopen");
}
fn exercise(data: &[u8]) -> Coverage {
    let mut coverage = Coverage::default();
    let mut input = Input::new(data);
    let mut storage = Counted::new(input.byte());
    let ledger = storage.ledger.clone();
    let initial = input.byte() as usize % 97;
    let mut map = Map::<HString, Row>::new();
    let mut funded = Set::<u64>::new();
    let mut set = Set::<u64>::new();
    let mut model = BTreeMap::new();
    let mut sm = BTreeSet::new();
    let mut objects = BTreeMap::new();
    let mut anchors = Vec::new();
    using(&mut storage, || {
        for k in 0..initial {
            put(
                &mut map,
                &mut funded,
                &mut model,
                &mut objects,
                ((k * 37) % 128) as u8,
                k as u8,
                (k * 13) as u8,
            );
            assert!(set.insert(k as u64));
            sm.insert(k as u64);
        }
        check(
            &map,
            &funded,
            &set,
            &model,
            &sm,
            &anchors,
            &mut objects,
            &ledger.borrow(),
        );
        Ok(())
    })
    .unwrap();
    for step in 0..MAX_STEPS {
        let Some(op) = input.next() else { break };
        let a = input.byte();
        let b = input.byte();
        let c = input.byte();
        if op % 12 == 11 {
            map = transfer(map);
            funded = transfer(funded);
            set = transfer(set);
            storage.reopen();
        }
        using(&mut storage, || {
            match op % 12 {
                1 if c & 128 != 0 => {
                    let (from, to) = (name(a), name(b));
                    if from != to
                        && model.contains_key(&to)
                        && model.get(&from).is_some_and(|m| m.scalar > 0)
                    {
                        let before = identity(&map);
                        let previous = model.remove(&from).unwrap();
                        let pair = map.remove_entry(from.as_str()).unwrap();
                        let amount = pair.1.0;
                        retire_pair(pair, &from, &previous, &mut funded);
                        if before != identity(&map) {
                            assert!(!ledger.borrow().contains(before));
                            coverage.debit_funded_zero_on_collapse |= model[&to].scalar == 0;
                        }
                        let mut credit = map.get_mut(to.as_str()).unwrap();
                        credit.0 = credit.0.checked_add(amount).unwrap();
                        index(&mut funded, (b % 128) as u64, credit.0);
                        let target = model.get_mut(&to).unwrap();
                        target.scalar += previous.scalar;
                        target.check(&credit);
                    }
                }
                0 | 1 => put(&mut map, &mut funded, &mut model, &mut objects, a, b, c),
                2 => {
                    let text = name(a);
                    let before = identity(&map);
                    let live = ledger.borrow().live_len();
                    let old = map.remove(text.as_str());
                    let previous = model.remove(&text);
                    assert_eq!(old.is_some(), previous.is_some());
                    if let Some(x) = old {
                        let m = previous.unwrap();
                        m.check(&x);
                        assert_eq!(funded.remove(&m.key), m.scalar != 0);
                        hylix::retire(x);
                    } else if before != identity(&map) {
                        // Merging two minimal leaves retires one sibling and
                        // the old root. Further internal merges can retire more.
                        assert!(!ledger.borrow().contains(before));
                        assert!(ledger.borrow().live_len() + 2 <= live);
                        coverage.miss_collapsed |= ledger.borrow().live_len() + 2 == live
                            && model.len() == Map::<HString, Row>::node_keys();
                    }
                }
                3 => {
                    let text = name(a);
                    let old = map.remove_entry(text.as_str());
                    let previous = model.remove(&text);
                    assert_eq!(old.is_some(), previous.is_some());
                    if let Some(pair) = old {
                        retire_pair(pair, &text, &previous.unwrap(), &mut funded);
                    }
                }
                4 => {
                    let old = map.pop_first();
                    let m = model.pop_first();
                    assert_eq!(old.is_some(), m.is_some());
                    if let (Some(pair), Some((text, m))) = (old, m) {
                        retire_pair(pair, &text, &m, &mut funded);
                    }
                }
                5 => {
                    let text = name(a);
                    if let Some(m) = model.get_mut(&text) {
                        let mut row = map.get_mut(text.as_str()).unwrap();
                        row.0 = row.0.wrapping_add(b as u64);
                        row.2 = [c; 512];
                        index(&mut funded, m.key, row.0);
                        m.scalar = m.scalar.wrapping_add(b as u64);
                        m.pad = c;
                    } else {
                        assert!(map.get_mut(text.as_str()).is_none());
                    }
                }
                6 => {
                    let lower = name((a % 128).min(b % 128));
                    let upper = name((a % 128).max(b % 128));
                    let lo = HString::from_str(&lower);
                    let hi = HString::from_str(&upper);
                    let actual = map
                        .range((Bound::Included(&lo), Bound::Included(&hi)))
                        .map(|(k, v)| (k.to_transient(), v.0))
                        .collect::<Vec<_>>();
                    let expected = model
                        .range(lower..=upper)
                        .map(|(k, v)| (k.clone(), v.scalar))
                        .collect::<Vec<_>>();
                    assert_eq!(actual, expected);
                    hylix::retire((lo, hi));
                }
                7 => {
                    let key = a as u64;
                    match c % 4 {
                        0 => assert_eq!(set.insert(key), sm.insert(key)),
                        1 => assert_eq!(set.remove(&key), sm.remove(&key)),
                        2 => assert_eq!(set.pop_first(), sm.pop_first()),
                        _ => {
                            let lo = key.min(b as u64);
                            let hi = key.max(b as u64);
                            assert_eq!(
                                set.range(lo..=hi).map(|x| *x).collect::<Vec<_>>(),
                                sm.range(lo..=hi).copied().collect::<Vec<_>>()
                            );
                        }
                    }
                }
                8 => {
                    if anchors.len() < 16 {
                        let text = name(a);
                        if let Some(row) = map.get(text.as_str()) {
                            anchors.push((row.1.share(), model[&text].object));
                        }
                    }
                }
                9 => {
                    if !anchors.is_empty() {
                        let (owner, _) = anchors.remove(a as usize % anchors.len());
                        hylix::retire(owner);
                    }
                }
                10 => {
                    if a & 1 == 0 {
                        map.clear();
                        funded.clear();
                        model.clear();
                    } else {
                        set.clear();
                        sm.clear();
                    }
                }
                _ => {
                    coverage.reopened |=
                        coverage.miss_collapsed && coverage.debit_funded_zero_on_collapse
                }
            }
            if crate::full_check(step) || op % 12 == 11 || (op % 12 == 1 && c & 128 != 0) {
                check(
                    &map,
                    &funded,
                    &set,
                    &model,
                    &sm,
                    &anchors,
                    &mut objects,
                    &ledger.borrow(),
                );
            }
            Ok(())
        })
        .unwrap();
    }
    using(&mut storage, || {
        // Remove interior rows, checking every remaining edge after
        // each exact owner retirement, including aliases which outlive rows.
        while !model.is_empty() {
            let text = model.keys().nth(model.len() / 2).unwrap().clone();
            let pair = map.remove_entry(text.as_str()).unwrap();
            let m = model.remove(&text).unwrap();
            retire_pair(pair, &text, &m, &mut funded);
            check(
                &map,
                &funded,
                &set,
                &model,
                &sm,
                &anchors,
                &mut objects,
                &ledger.borrow(),
            );
        }
        while let Some(key) = sm.pop_first() {
            assert_eq!(set.pop_first(), Some(key));
            check(
                &map,
                &funded,
                &set,
                &model,
                &sm,
                &anchors,
                &mut objects,
                &ledger.borrow(),
            );
        }
        while !anchors.is_empty() {
            let (owner, _) = anchors.remove(anchors.len() / 2);
            hylix::retire(owner);
            check(
                &map,
                &funded,
                &set,
                &model,
                &sm,
                &anchors,
                &mut objects,
                &ledger.borrow(),
            );
        }
        // Skipped full checks leave retired objects unpruned; this one settles them.
        check(
            &map,
            &funded,
            &set,
            &model,
            &sm,
            &anchors,
            &mut objects,
            &ledger.borrow(),
        );
        hylix::retire(map);
        hylix::retire(funded);
        hylix::retire(set);
        assert!(objects.is_empty());
        Ok(())
    })
    .unwrap();
    ledger.borrow().empty();
    coverage
}
