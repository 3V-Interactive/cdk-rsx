//! Check observable point updates using only a private owner's public operations.
//! The oracle is a flat array, independent of the tree and its iterator.
use cdk_rsx::Principal;
use cdk_rsx_collections::nyxus::{Map, Set};

const KEYS: usize = 32;
const ACTORS: [usize; 4] = [0, 7, 17, 31];
const VALUES: [Option<u64>; 4] = [None, Some(0), Some(1), Some(u64::MAX)];

fn principal(index: usize) -> Principal {
    Principal::from_slice(&[index as u8])
}

mod owner {
    use super::*;

    #[derive(Default)]
    pub(super) struct Accounts {
        balances: Map<Principal, u64>,
        voters: Set<Principal>,
    }

    impl Accounts {
        pub(super) fn balance(&self, id: Principal) -> Option<u64> {
            self.balances.get(&id).copied()
        }

        pub(super) fn voted(&self, id: Principal) -> bool {
            self.voters.contains(&id)
        }

        pub(super) fn put(&mut self, id: Principal, amount: Option<u64>) -> Option<u64> {
            match amount {
                Some(value) => self.balances.insert(id, value),
                None => self.balances.remove(&id),
            }
        }

        pub(super) fn mark(&mut self, id: Principal, present: bool) -> bool {
            if present {
                self.voters.insert(id)
            } else {
                self.voters.remove(&id)
            }
        }

        pub(super) fn sizes(&self) -> (usize, usize) {
            (self.balances.len(), self.voters.len())
        }
    }
}

#[derive(Clone, Copy, Default)]
struct Projection {
    balances: [Option<u64>; KEYS],
    voters: [bool; KEYS],
}

impl Projection {
    fn seed(&self) -> owner::Accounts {
        let mut owner = owner::Accounts::default();
        for key in (0..KEYS).rev() {
            if let Some(value) = self.balances[key] {
                assert_eq!(owner.put(principal(key), Some(value)), None);
            }
            if self.voters[key] {
                assert!(owner.mark(principal(key), true));
            }
        }
        assert!(self.matches(&owner));
        owner
    }

    fn matches(&self, owner: &owner::Accounts) -> bool {
        let rows = self.balances.iter().flatten().count();
        let votes = self.voters.iter().filter(|v| **v).count();
        owner.sizes() == (rows, votes)
            && (0..KEYS).all(|key| {
                owner.balance(principal(key)) == self.balances[key]
                    && owner.voted(principal(key)) == self.voters[key]
            })
    }
}

#[test]
fn point_updates_preserve_other_keys_and_the_other_collection() {
    let (mut writes, mut marks) = (0, 0);
    for populated in [false, true] {
        let mut base = Projection::default();
        if populated {
            // Unrelated keys interleave with the four selected actors.
            for key in 0..KEYS {
                if !ACTORS.contains(&key) {
                    base.balances[key] = Some(100 + key as u64);
                    base.voters[key] = true;
                }
            }
        }
        for state in 0..4usize.pow(4) {
            let mut before = base;
            for (index, key) in ACTORS.into_iter().enumerate() {
                before.balances[key] = VALUES[(state >> (2 * index)) & 3];
            }
            for key in ACTORS {
                for value in VALUES {
                    let mut owner = before.seed();
                    let old = owner.put(principal(key), value);
                    assert_eq!(old, before.balances[key]);
                    let mut expected = before;
                    expected.balances[key] = value;
                    assert!(expected.matches(&owner));
                    writes += 1;
                }
            }
        }
        for mask in 0..16 {
            let mut before = base;
            for (index, key) in ACTORS.into_iter().enumerate() {
                before.voters[key] = mask & (1 << index) != 0;
            }
            for key in ACTORS {
                for present in [false, true] {
                    let mut owner = before.seed();
                    let changed = owner.mark(principal(key), present);
                    assert_eq!(changed, before.voters[key] != present);
                    let mut expected = before;
                    expected.voters[key] = present;
                    assert!(expected.matches(&owner));
                    marks += 1;
                }
            }
        }
    }
    assert_eq!((writes, marks), (8192, 256));

    // Negative controls leave both cardinalities unchanged. Check that the
    // observer still catches an unrelated write or a moved membership.
    let mut before = Projection::default();
    before.balances[7] = Some(1);
    before.voters[17] = true;
    let mut owner = before.seed();
    owner.put(principal(7), Some(0));
    assert!(!before.matches(&owner));
    let mut owner = before.seed();
    owner.mark(principal(17), false);
    owner.mark(principal(31), true);
    assert!(!before.matches(&owner));
}
