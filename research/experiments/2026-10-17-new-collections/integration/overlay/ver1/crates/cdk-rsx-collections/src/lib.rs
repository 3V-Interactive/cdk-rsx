//! Persistent data structures built on the public cdk-rsx Store extension API.
//!
//! Handles compose through codecs and root attachments. Scoped views expose the
//! same operations without passing a Store through application methods. Custom
//! collection crates use exactly the same Store capabilities as these built-ins.

pub mod binding;
pub mod blob;
pub mod bloom;
pub mod cell;
pub mod hash_map;
pub mod hashing;
pub mod log;
pub mod map;
pub mod nodes;
pub mod radix;
pub mod sequence;
pub mod spatial;
pub mod upgrade;

pub use blob::{Blob, BlobBuilder};
pub use bloom::{BloomConfig, BloomFilter, BloomInfo};
pub use cell::Cell;
pub use hash_map::{HashMap, HashSet};
pub use hashing::StableHash;
pub use log::AppendLog;
pub use map::{Map, Set};
pub use nodes::{NodeId, NodeStore};
pub use radix::RadixMap;
pub use sequence::{Deque, HistoryRing};
pub use spatial::{RTree, Rect};
pub use upgrade::UpgradeCollections;
