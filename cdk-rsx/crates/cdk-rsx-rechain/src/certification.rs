//! Transient adaptive publication cache reconstructed from durable chain tips.
//! The host publishes returned digests with certified_data_set and registers
//! `deadline`/`publish_due` on the one shared Reactor scheduler.
use crate::{Stats, block::Hash};

use ic_certification::{AsHashTree, HashTree, NestedTree, fork, pruned};
use std::collections::{BTreeMap, BTreeSet};
const SECOND: u64 = 1_000_000_000;
const CREDIT: u64 = 250_000_000;
const ENTER: u64 = 750_000_000;
const RESUME: u64 = 250_000_000;
#[derive(
    Clone, Copy, Debug, PartialEq, Eq, cdk_rsx::WireType, serde::Deserialize, serde::Serialize,
)]
pub enum Tip {
    Empty,
    Unrecorded,
    Tip { index: u64, hash: Hash },
}
impl From<&Stats> for Tip {
    fn from(s: &Stats) -> Self {
        if !s.recorded {
            Self::Unrecorded
        } else {
            match s.phash {
                Some(hash) => Self::Tip {
                    index: s.next_index - 1,
                    hash,
                },
                None => Self::Empty,
            }
        }
    }
}
#[derive(Default)]
pub struct Publisher {
    tree: NestedTree<Vec<u8>, Vec<u8>>,
    application_root: Option<Hash>,
    published: BTreeMap<u8, Tip>,
    latest: BTreeMap<u8, Tip>,
    dirty: BTreeSet<u8>,
    until: u64,
    hot: bool,
    deadline: Option<u64>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Proof {
    pub hash_tree: Vec<u8>,
    pub tips: Vec<(u8, Tip)>,
    pub digest: Hash,
}
/// An application witness must reveal the exact branch most recently registered
/// with this publisher. It cannot replace the certified-root owner.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ApplicationWitnessError {
    NotRegistered,
    RootMismatch,
}
fn path(id: u8, name: &[u8]) -> Vec<Vec<u8>> {
    vec![
        b"rechain".to_vec(),
        b"chains".to_vec(),
        vec![id],
        name.to_vec(),
    ]
}
fn uleb(mut n: u64) -> Vec<u8> {
    let mut out = Vec::new();
    loop {
        let byte = (n & 127) as u8;
        n >>= 7;
        out.push(byte | if n > 0 { 128 } else { 0 });
        if n == 0 {
            return out;
        }
    }
}
impl Publisher {
    /// Startup needs at most one small tip per registered chain, not log replay.
    pub fn restore(tips: impl IntoIterator<Item = (u8, Tip)>) -> Self {
        let mut p = Self::default();
        for (id, tip) in tips {
            p.register(id, tip);
        }
        p
    }
    fn put(&mut self, id: u8, tip: Tip) {
        let state = match tip {
            Tip::Empty => 0,
            Tip::Unrecorded => 1,
            Tip::Tip { .. } => 2,
        };
        self.tree.insert(&path(id, b"state"), vec![state]);
        match tip {
            Tip::Tip { index, hash } => {
                self.tree
                    .insert(&path(id, b"last_block_index"), uleb(index));
                self.tree
                    .insert(&path(id, b"last_block_hash"), hash.to_vec());
            }
            _ => {
                self.tree.delete(&path(id, b"last_block_index"));
                self.tree.delete(&path(id, b"last_block_hash"));
            }
        }
        self.published.insert(id, tip);
    }
    /// A new chain publishes only its own tip, preserving others' deferred state.
    pub fn register(&mut self, id: u8, tip: Tip) -> Hash {
        self.latest.insert(id, tip);
        self.put(id, tip);
        self.digest()
    }
    pub fn digest(&self) -> Hash {
        let rechain_root = self.tree.root_hash();
        match self.application_root {
            Some(application_root) => fork(pruned(application_root), pruned(rechain_root)).digest(),
            None => rechain_root,
        }
    }
    /// Register the complete application subtree, including its top-level
    /// label. HTTP certification supplies a tree already labeled `http_expr`.
    /// The application branch sorts before this publisher's `rechain` branch.
    /// Re-register after restoring the transient publisher from durable tips.
    pub fn set_application_root(&mut self, root: Hash) -> Hash {
        self.application_root = Some(root);
        self.digest()
    }
    /// Combine the application's witness with the current published Rechain
    /// sibling. The returned witness and every tip proof share `digest()`.
    pub fn application_witness(
        &self,
        witness: HashTree,
    ) -> core::result::Result<HashTree, ApplicationWitnessError> {
        let root = self
            .application_root
            .ok_or(ApplicationWitnessError::NotRegistered)?;
        if witness.digest() != root {
            return Err(ApplicationWitnessError::RootMismatch);
        }
        Ok(fork(witness, pruned(self.tree.root_hash())))
    }
    pub fn deadline(&self) -> Option<u64> {
        self.deadline
    }
    pub fn deferred(&self) -> bool {
        self.hot
    }
    pub fn recorded(&mut self, id: u8, tip: Tip, now: u64) -> Option<Hash> {
        if tip == Tip::Unrecorded {
            return None;
        }
        self.latest.insert(id, tip);
        self.dirty.insert(id);
        self.until = self
            .until
            .max(now)
            .saturating_add(CREDIT)
            .min(now.saturating_add(SECOND));
        let score = self.until.saturating_sub(now);
        self.hot = if self.hot {
            score > RESUME
        } else {
            score >= ENTER
        };
        if !self.hot {
            self.deadline = None;
            Some(self.publish())
        } else {
            self.deadline.get_or_insert(now.saturating_add(SECOND));
            None
        }
    }
    fn publish(&mut self) -> Hash {
        for id in std::mem::take(&mut self.dirty) {
            self.put(id, self.latest[&id]);
        }
        self.digest()
    }
    pub fn publish_due(&mut self, now: u64) -> Option<Hash> {
        if !self.deadline.is_some_and(|at| at <= now) {
            return None;
        }
        self.deadline = None;
        if self.until.saturating_sub(now) <= RESUME {
            self.hot = false
        }
        Some(self.publish())
    }
    pub fn proof(&self, selected: Option<u8>) -> Option<Proof> {
        let tips = match selected {
            Some(id) => vec![(id, *self.published.get(&id)?)],
            None => self.published.iter().map(|(id, t)| (*id, *t)).collect(),
        };
        let tree: HashTree = match selected {
            Some(id) => self
                .tree
                .witness(&[b"rechain".to_vec(), b"chains".to_vec(), vec![id]]),
            None => self.tree.as_hash_tree(),
        };
        let tree = match self.application_root {
            Some(application_root) => fork(pruned(application_root), tree),
            None => tree,
        };
        let hash_tree = serde_cbor::to_vec(&tree).expect("finite certificate tree serialization");
        Some(Proof {
            hash_tree,
            tips,
            digest: self.digest(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ic_certification::{labeled, leaf};

    fn application(value: u8) -> HashTree {
        labeled(b"http_expr".to_vec(), leaf(vec![value]))
    }
    fn assert_proofs(p: &Publisher, application: &HashTree) {
        assert_eq!(
            p.application_witness(application.clone()).unwrap().digest(),
            p.digest()
        );
        for selected in [None, Some(0)] {
            let proof = p.proof(selected).unwrap();
            let tree: HashTree = serde_cbor::from_slice(&proof.hash_tree).unwrap();
            assert_eq!(tree.digest(), proof.digest);
            assert_eq!(proof.digest, p.digest());
        }
    }

    #[test]
    fn chain_only_publication_keeps_its_direct_root_and_witness() {
        let p = Publisher::restore([(0, Tip::Empty), (1, Tip::Unrecorded)]);
        assert_eq!(p.digest(), p.tree.root_hash());
        for selected in [None, Some(0), Some(1)] {
            let proof = p.proof(selected).unwrap();
            let tree: HashTree = serde_cbor::from_slice(&proof.hash_tree).unwrap();
            assert_eq!(tree.digest(), p.tree.root_hash());
            assert_eq!(proof.digest, tree.digest());
        }
    }

    #[test]
    fn application_and_selected_tip_witnesses_share_one_root() {
        let mut p = Publisher::restore([(0, Tip::Empty)]);
        let chain_root = p.digest();
        let app = application(1);
        let combined = p.set_application_root(app.digest());
        assert_ne!(combined, chain_root);
        assert_eq!(combined, fork(app.clone(), pruned(chain_root)).digest());
        assert_proofs(&p, &app);
        assert_eq!(p.proof(Some(0)).unwrap().tips, vec![(0, Tip::Empty)]);
        assert_eq!(p.proof(Some(99)), None);
    }

    #[test]
    fn alternating_app_and_deferred_rechain_publications_keep_both_proofs_current() {
        let mut p = Publisher::restore([(0, Tip::Empty)]);
        let first = application(1);
        p.set_application_root(first.digest());
        for index in 0..2 {
            let published = p.recorded(
                0,
                Tip::Tip {
                    index,
                    hash: [index as u8; 32],
                },
                0,
            );
            assert_eq!(published, Some(p.digest()));
            assert_proofs(&p, &first);
        }
        assert_eq!(
            p.recorded(
                0,
                Tip::Tip {
                    index: 2,
                    hash: [2; 32]
                },
                0
            ),
            None
        );
        let deadline = p.deadline();
        let next = application(2);
        p.set_application_root(next.digest());
        assert_eq!(
            p.deadline(),
            deadline,
            "Application publication cannot flush deferred tips"
        );
        assert_eq!(
            p.proof(Some(0)).unwrap().tips,
            vec![(
                0,
                Tip::Tip {
                    index: 1,
                    hash: [1; 32]
                }
            )]
        );
        assert_eq!(
            p.application_witness(first),
            Err(ApplicationWitnessError::RootMismatch)
        );
        assert_proofs(&p, &next);
        assert_eq!(p.publish_due(999_999_999), None);
        assert_eq!(p.publish_due(1_000_000_000), Some(p.digest()));
        assert_eq!(
            p.proof(Some(0)).unwrap().tips,
            vec![(
                0,
                Tip::Tip {
                    index: 2,
                    hash: [2; 32]
                }
            )]
        );
        assert_proofs(&p, &next);
        assert_eq!(p.register(1, Tip::Unrecorded), p.digest());
        assert_proofs(&p, &next);
    }

    #[test]
    fn only_the_registered_application_root_can_supply_a_witness() {
        let mut p = Publisher::restore([(0, Tip::Unrecorded)]);
        let app = application(3);
        assert_eq!(
            p.application_witness(app.clone()),
            Err(ApplicationWitnessError::NotRegistered)
        );
        p.set_application_root(app.digest());
        let before = p.digest();
        assert_eq!(
            p.application_witness(application(4)),
            Err(ApplicationWitnessError::RootMismatch)
        );
        assert_eq!(p.digest(), before);
        assert_eq!(p.recorded(0, Tip::Unrecorded, 0), None);
        assert_proofs(&p, &app);
    }

    #[test]
    fn restoring_tips_then_registering_application_reconstructs_the_same_root() {
        let tip = Tip::Tip {
            index: 5,
            hash: [7; 32],
        };
        let mut p = Publisher::restore([(0, tip)]);
        let app = application(9);
        let expected = p.set_application_root(app.digest());
        let mut restored = Publisher::restore(p.proof(None).unwrap().tips);
        assert_eq!(
            restored.application_witness(app.clone()),
            Err(ApplicationWitnessError::NotRegistered)
        );
        assert_eq!(restored.set_application_root(app.digest()), expected);
        assert_proofs(&restored, &app);
    }
}
