#[logic(open)]
fn updated<K, I>(entries: FSet<(K,I)>, id: I, old: Option<K>, new: Option<K>) -> FSet<(K,I)> {
    if old == new { entries } else {
        let without = match old { Some(key) => entries.remove((key,id)), None => entries };
        match new { Some(key) => without.insert((key,id)), None => without }
    }
}

// An owning consumer with concrete key/id meanings and supplied lawful storage.
// It does not construct or prove the physical/engine origin of that storage.
#[requires(storage.contents() == FSet::singleton((99,42)))]
#[ensures(result.contents() == FSet::singleton((99,42)))]
#[ensures(result.additions() == storage.additions() + 2)]
#[ensures(result.removals() == storage.removals() + 2)]
pub fn owning_lifecycle<S: OrderedStorage<u64,u64>>(mut storage: S) -> S {
    apply_checked(&mut storage, 17, Change { old: None, new: Some(11) });
    apply_checked(&mut storage, 17, Change { old: Some(11), new: Some(11) });
    apply_checked(&mut storage, 17, Change { old: Some(11), new: Some(23) });
    apply_checked(&mut storage, 17, Change { old: Some(23), new: None });
    storage
}

#[ensures((^storage).contents() == (*storage).contents())]
#[ensures((^storage).additions() == (*storage).additions())]
#[ensures((^storage).removals() == (*storage).removals())]
pub fn unchanged_key<S: OrderedStorage<u64,u64>>(storage: &mut S, id: u64, key: Option<u64>) {
    apply_checked(storage, id, Change { old: key, new: key });
}
