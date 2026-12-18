//! One private owner per engine. Inspect the complete logical state through
//! point reads, sizes and ordered iteration after the edit guard has dropped.
use cdk_rsx_collections::{hylix, nyxus};
use cdk_rsx_engine_hylix::{Arena, decode, encode, using, using_read};
use cdk_rsx_platform::memory::VecMemory;
use std::collections::BTreeSet;

const N: usize = 43;
const ACTORS: [usize; 3] = [0, N / 2, N - 1];
const VALUES: [Option<u64>; 4] = [None, Some(0), Some(1), Some(u64::MAX)];
const CONTRACT: [u8; 32] = [71; 32];

// Unsigned order includes both endpoints and an interior key above i64::MAX.
fn key(i: usize) -> u64 {
    match i {
        0 => 0,
        i if i == N - 1 => u64::MAX,
        i => (1 << 63) + i as u64,
    }
}

#[derive(Clone, Copy, Debug)]
enum Op {
    Put(u64),
    Remove,
    Edit(u64),
    Mark(bool),
}

const OPS: [Op; 9] = [
    Op::Put(0),
    Op::Put(1),
    Op::Put(u64::MAX),
    Op::Remove,
    Op::Edit(0),
    Op::Edit(1),
    Op::Edit(u64::MAX),
    Op::Mark(true),
    Op::Mark(false),
];

#[derive(Clone, Copy, Debug)]
struct Call {
    i: usize,
    op: Op,
    allowed: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Reply {
    Refused,
    Old(Option<u64>),
    Changed(bool),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Projection {
    rows: [Option<u64>; N],
    members: [bool; N],
}

impl Projection {
    fn seed(state: usize, busy: bool) -> Self {
        let mut p = Self {
            rows: [None; N],
            members: [busy; N],
        };
        if busy {
            for i in 0..N {
                p.rows[i] = Some(100 + i as u64);
            }
        }
        // Three independent product states. Every account can be absent,
        // zero, one or MAX and independently marked or unmarked.
        for (shift, i) in ACTORS.into_iter().enumerate() {
            let code = state >> (3 * shift);
            p.rows[i] = VALUES[code & 3];
            p.members[i] = code & 4 != 0;
        }
        p
    }

    fn predict(&mut self, Call { i, op, allowed }: Call) -> Reply {
        if !allowed {
            return Reply::Refused;
        }
        let old = self.rows[i];
        match op {
            Op::Put(v) => self.rows[i] = Some(v),
            Op::Remove => self.rows[i] = None,
            Op::Edit(v) => self.rows[i] = old.map(|_| v),
            Op::Mark(b) => {
                let changed = self.members[i] != b;
                self.members[i] = b;
                return Reply::Changed(changed);
            }
        }
        Reply::Old(old)
    }
}

macro_rules! seed {
    ($rows:expr, $members:expr, $before:expr) => {{
        let p = $before;
        for i in (0..N).rev() {
            if let Some(value) = p.rows[i] {
                assert_eq!($rows.insert(key(i), value), None);
            }
            if p.members[i] {
                assert!($members.insert(key(i)));
            }
        }
    }};
}

macro_rules! project {
    ($rows:expr, $members:expr) => {{
        let rows = &$rows;
        let members = &$members;
        let p = Projection {
            rows: std::array::from_fn(|i| rows.get(&key(i)).as_deref().copied()),
            members: std::array::from_fn(|i| members.contains(&key(i))),
        };
        assert_eq!(rows.len(), p.rows.iter().flatten().count());
        assert_eq!(members.len(), p.members.iter().filter(|&&b| b).count());
        assert!(
            rows.iter()
                .map(|(k, v)| (*k, *v))
                .eq((0..N).filter_map(|i| p.rows[i].map(|v| (key(i), v))))
        );
        assert!(
            members
                .iter()
                .map(|k| *k)
                .eq((0..N).filter(|&i| p.members[i]).map(key))
        );
        p
    }};
}

mod ledger;
mod ordered;

// The SDK backends expose the same point operations. Actual reads use
// independent iterators as well as direct lookups at all 43 candidate keys.
macro_rules! owner {
    ($module:ident) => {
        #[derive(Default)]
        struct Owner {
            rows: $module::Map<u64, u64>,
            members: $module::Set<u64>,
        }

        impl Owner {
            fn seed(&mut self, p: Projection) {
                seed!(self.rows, self.members, p);
            }

            fn run(&mut self, calls: &[Call]) -> Reply {
                let reply = self.apply(calls[0]);
                for &call in &calls[1..] {
                    self.apply(call);
                }
                reply
            }

            fn apply(&mut self, Call { i, op, allowed }: Call) -> Reply {
                if !allowed {
                    return Reply::Refused;
                }
                let k = key(i);
                match op {
                    Op::Put(v) => Reply::Old(self.rows.insert(k, v)),
                    Op::Remove => Reply::Old(self.rows.remove(&k)),
                    Op::Edit(v) => {
                        // Hylix supplies an Edit guard, Nyxus an &mut u64.
                        Reply::Old(
                            self.rows
                                .get_mut(&k)
                                .as_deref_mut()
                                .map(|row| std::mem::replace(row, v)),
                        )
                    }
                    Op::Mark(true) => Reply::Changed(self.members.insert(k)),
                    Op::Mark(false) => Reply::Changed(self.members.remove(&k)),
                }
            }

            fn read(&self) -> Projection {
                project!(self.rows, self.members)
            }
        }
    };
}

fn heap(p: Projection, calls: &[Call]) -> (Reply, Projection) {
    owner!(nyxus);
    let mut owner = Owner::default();
    owner.seed(p);
    assert_eq!(owner.read(), p);
    (owner.run(calls), owner.read())
}

fn stable(p: Projection, calls: &[Call]) -> (Reply, Projection) {
    owner!(hylix);
    let mut owner = Owner::default();
    let mut arena = Arena::format(VecMemory::new(), CONTRACT).unwrap();
    using(&mut arena, || {
        owner.seed(p);
        Ok(())
    })
    .unwrap();
    assert_eq!(using_read(&arena, || Ok(owner.read())).unwrap(), p);
    let reply = using(&mut arena, || Ok(owner.run(calls))).unwrap();
    owner.rows = decode(&encode(&owner.rows)).unwrap();
    owner.members = decode(&encode(&owner.members)).unwrap();
    let mut arena = Arena::open(arena.into_memory(), CONTRACT).unwrap();
    let after = using_read(&arena, || Ok(owner.read())).unwrap();
    using(&mut arena, || {
        hylix::retire(owner.rows);
        hylix::retire(owner.members);
        Ok(())
    })
    .unwrap();
    (reply, after)
}

fn cell(value: Option<u64>) -> String {
    value.map_or_else(|| "empty".to_string(), |v| v.to_string())
}

fn exercise(name: &str, execute: fn(Projection, &[Call]) -> (Reply, Projection)) {
    let mut count = 0;
    let mut observations = BTreeSet::new();
    for busy in [false, true] {
        for state in 0..8usize.pow(3) {
            let before = Projection::seed(state, busy);
            for i in ACTORS {
                for (id, op) in OPS.into_iter().enumerate() {
                    for allowed in [false, true] {
                        let call = Call { i, op, allowed };
                        let (reply, after) = execute(before, &[call]);
                        let mut expected = before;
                        assert_eq!(reply, expected.predict(call), "{call:?}");
                        assert_eq!(after, expected, "{call:?}");
                        let returned = match reply {
                            Reply::Refused => "refused".to_string(),
                            Reply::Old(old) => cell(old),
                            Reply::Changed(b) => b.to_string(),
                        };
                        // Deduplicate only after comparing every other key.
                        observations.insert(format!(
                            "{} {id} {allowed} {} {} {returned} {} {}",
                            key(i),
                            cell(before.rows[i]),
                            before.members[i],
                            cell(after.rows[i]),
                            after.members[i],
                        ));
                        count += 1;
                    }
                }
            }
        }
    }
    assert_eq!(count, 55_296);
    assert_eq!(observations.len(), 432);

    // Check the observer with additional real writes hidden behind the same
    // refusal. Both mutations preserve both collection lengths.
    let before = Projection::seed(0, true);
    let denied = Call {
        i: 0,
        op: Op::Put(1),
        allowed: false,
    };
    let (reply, corrupted) = execute(
        before,
        &[
            denied,
            Call {
                i: 1,
                op: Op::Edit(0),
                allowed: true,
            },
        ],
    );
    assert_eq!(reply, Reply::Refused);
    assert_ne!(before.rows, corrupted.rows);
    let (reply, moved) = execute(
        before,
        &[
            denied,
            Call {
                i: 1,
                op: Op::Mark(false),
                allowed: true,
            },
            Call {
                i: 0,
                op: Op::Mark(true),
                allowed: true,
            },
        ],
    );
    assert_eq!(reply, Reply::Refused);
    assert_ne!(before.members, moved.members);

    let output = std::path::PathBuf::from(std::env::var_os("OWNER_OBSERVATIONS").unwrap());
    std::fs::write(
        output.join(name),
        observations.into_iter().collect::<Vec<_>>().join("\n"),
    )
    .unwrap();
}

#[test]
fn nyxus_owner() {
    exercise("nyxus.txt", heap);
}

#[test]
fn hylix_owner() {
    exercise("hylix.txt", stable);
}

#[test]
fn hylix_internal_keys() {
    // In the 43-key population a descending split promotes position 26
    // or 27, depending on which endpoint is present. Exercise both, with
    // the same complete before/after observer as the normal point cases.
    for seed in 0..8usize.pow(3) {
        let before = Projection::seed(seed, true);
        for i in [26, 27] {
            for op in [Op::Edit(0), Op::Put(u64::MAX), Op::Remove, Op::Mark(false)] {
                let call = Call {
                    i,
                    op,
                    allowed: true,
                };
                let mut expected = before;
                let reply = expected.predict(call);
                assert_eq!(
                    stable(before, &[call]),
                    (reply, expected),
                    "{seed} {call:?}"
                );
            }
        }
    }

    // Exercise every possible target on each side of the first two
    // descending splits, without deriving the expected rank from the SDK.
    for n in [31u64, 32, 47, 48] {
        for selected in 0..n {
            let mut rows = hylix::Map::<u64, u64>::new();
            let mut members = hylix::Set::<u64>::new();
            let mut arena = Arena::format(VecMemory::new(), CONTRACT).unwrap();
            let k = 2 * selected;
            using(&mut arena, || {
                for i in (0..n).rev() {
                    assert_eq!(rows.insert(2 * i, i), None);
                    assert!(members.insert(2 * i));
                }
                assert!(rows.get_mut(&(k + 1)).is_none());
                assert!(!members.remove(&(k + 1)));
                *rows.get_mut(&k).unwrap() = u64::MAX;
                assert_eq!(rows.insert(k, 1000), Some(u64::MAX));
                Ok(())
            })
            .unwrap();
            for removed in [false, true] {
                rows = decode(&encode(&rows)).unwrap();
                members = decode(&encode(&members)).unwrap();
                arena = Arena::open(arena.into_memory(), CONTRACT).unwrap();
                using_read(&arena, || {
                    let live = (0..n).filter(|&i| !removed || i != selected);
                    let expected = live
                        .clone()
                        .map(|i| (2 * i, if i == selected { 1000 } else { i }));
                    assert!(rows.iter().map(|(key, value)| (*key, *value)).eq(expected));
                    assert!(members.iter().map(|key| *key).eq(live.map(|i| 2 * i)));
                    assert_eq!(rows.len(), (n - u64::from(removed)) as usize);
                    assert_eq!(members.len(), rows.len());
                    assert_eq!(rows.get(&k).as_deref().copied(), (!removed).then_some(1000));
                    assert_eq!(members.contains(&k), !removed);
                    Ok(())
                })
                .unwrap();
                if !removed {
                    using(&mut arena, || {
                        assert_eq!(rows.remove(&k), Some(1000));
                        assert!(members.remove(&k));
                        Ok(())
                    })
                    .unwrap();
                }
            }
            using(&mut arena, || {
                hylix::retire(rows);
                hylix::retire(members);
                Ok(())
            })
            .unwrap();
        }
    }
}
