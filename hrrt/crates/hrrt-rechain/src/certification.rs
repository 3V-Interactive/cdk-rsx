//! Transient adaptive publication cache reconstructed from durable chain tips.
//! The host publishes returned digests with certified_data_set and registers
//! `deadline`/`publish_due` on the one shared Reactor scheduler.
use crate::{Stats, block::Hash};

use ic_certification::{AsHashTree, HashTree, NestedTree};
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
        self.tree.root_hash()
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
        let hash_tree = serde_cbor::to_vec(&tree).expect("finite certificate tree serialization");
        Some(Proof {
            hash_tree,
            tips,
            digest: self.digest(),
        })
    }
}
