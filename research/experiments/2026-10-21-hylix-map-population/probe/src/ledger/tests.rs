use super::*;
use cdk_rsx_engine_hylix::Arena;
use cdk_rsx_platform::VecMemory;
use cdk_rsx_store::Store;
use std::collections::BTreeMap;

#[test]
fn ledger_mutations_match_every_row_of_an_independent_model() {
    let store = Store::default().with_hylix(Arena::format(VecMemory::new(), [0x65; 32]).unwrap()).unwrap();
    let actor = store.install(&Mem::KEY, |scope| memory::new(scope)).unwrap();
    let ledger = actor.read(|_, root| Ok(Ledger::bind(root))).unwrap();
    actor.with(|scope, _| ledger.view(scope).seed(0, 513)).unwrap();
    let mut expected: BTreeMap<u64, u64> = (0..513).map(|key| (key, key * 3)).collect();
    let mut sum = 0;
    for index in 0..64 {
        let from = (17 + index * 23) % 513;
        let to = (from + 1) % 513;
        let old_from = expected[&from]; let old_to = expected[&to];
        sum += old_from + old_to + from * 6 + 3;
        let amount = old_from.min(1);
        expected.insert(from, old_from - amount); expected.insert(to, old_to + amount);
    }
    assert_eq!(actor.with(|scope, _| ledger.view(scope).transfer(17, 23, 64)).unwrap(), sum);
    let keys: Vec<_> = (0..48).map(|index| (17 + index * 71) % 513).collect();
    let removed: Vec<_> = keys.iter().map(|key| expected.remove_entry(key)).collect();
    let reply = actor.with(|scope, _| ledger.view(scope).remove(keys)).unwrap();
    assert_eq!(reply.removed, removed);
    assert_eq!(reply.lengths, [expected.len() as u64, 513, 513]);
    for index in 0..16 {
        let first = index % 2 == 0;
        let keys: Vec<_> = if first {
            expected.keys().take(3).copied().collect()
        } else {
            expected.keys().rev().take(3).copied().collect()
        };
        let removed: Vec<_> = keys.iter().map(|key| expected.remove_entry(key)).collect();
        let reply = actor.with(|scope, _| if first {
            ledger.view(scope).pop_first(3)
        } else {
            ledger.view(scope).remove(keys)
        }).unwrap();
        assert_eq!(reply.removed, removed);
        assert_eq!(reply.lengths, [expected.len() as u64, 513, 513]);
    }
    let reply = actor.with(|scope, _| ledger.view(scope).remove(vec![9_000, 9_000])).unwrap();
    assert_eq!(reply.removed, [None, None]);
    assert_eq!(reply.lengths, [expected.len() as u64, 513, 513]);
    actor.read(|scope, _| {
        let view = ledger.view(scope);
        assert_eq!(view.entries(0, 0, 4096)?, expected.into_iter().collect::<Vec<_>>());
        for plane in [1, 2] {
            assert_eq!(view.entries(plane, 0, 4096)?,
                (0..513).map(|key| (key, key * 3 + plane as u64)).collect::<Vec<_>>());
        }
        Ok(())
    }).unwrap();
}

#[test]
fn disjoint_chunks_in_nonmonotone_order_preserve_all_three_populations() {
    let store = Store::default().with_hylix(Arena::format(VecMemory::new(), [0x66; 32]).unwrap()).unwrap();
    let actor = store.install(&Mem::KEY, |scope| memory::new(scope)).unwrap();
    let ledger = actor.read(|_, root| Ok(Ledger::bind(root))).unwrap();
    for (index, start) in [0, 2000, 1000].into_iter().enumerate() {
        actor.with(|scope, _| ledger.view(scope).seed(start, 1000)).unwrap();
        assert_eq!(actor.read(|scope, _| ledger.view(scope).lengths()).unwrap(),
            [((index + 1) * 1000) as u64; 3]);
    }
    actor.read(|scope, _| {
        let view = ledger.view(scope);
        for plane in 0..3 {
            let expected: Vec<_> = (0..3000).map(|key| (key, key * 3 + plane as u64)).collect();
            assert_eq!(view.entries(plane, 0, 4096)?, expected);
        }
        Ok(())
    }).unwrap();
}
