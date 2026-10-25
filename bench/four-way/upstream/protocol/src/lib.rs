//! Workloads are explicit and shared by the actual canister and typed driver.
use candid::{CandidType, Deserialize};
use serde::Serialize;

#[derive(CandidType, Deserialize, Serialize, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    NativeMap,
    NativeHash,
    NativeVec,
    StableMap,
    StableHash,
    StableDeque,
    EncodedRetainedMap,
    EncodedRetainedHash,
    EncodedRetainedDeque,
    HeapBTreeMap,
    HeapHashMap,
    HeapVec,
    HeapNativeMap,
    HeapNativeHash,
    HeapNativeVec,
}
impl Kind {
    pub const ALL: [Self; 15] = [
        Self::NativeMap,
        Self::NativeHash,
        Self::NativeVec,
        Self::StableMap,
        Self::StableHash,
        Self::StableDeque,
        Self::EncodedRetainedMap,
        Self::EncodedRetainedHash,
        Self::EncodedRetainedDeque,
        Self::HeapBTreeMap,
        Self::HeapHashMap,
        Self::HeapVec,
        Self::HeapNativeMap,
        Self::HeapNativeHash,
        Self::HeapNativeVec,
    ];
    pub fn name(self) -> &'static str {
        match self {
            Self::NativeMap => "native-map",
            Self::NativeHash => "native-hash",
            Self::NativeVec => "native-vec",
            Self::StableMap => "stable-map",
            Self::StableHash => "stable-hash",
            Self::StableDeque => "stable-deque",
            Self::EncodedRetainedMap => "encoded-retained-map",
            Self::EncodedRetainedHash => "encoded-retained-hash",
            Self::EncodedRetainedDeque => "encoded-retained-deque",
            Self::HeapNativeMap => "heap-native-map",
            Self::HeapNativeHash => "heap-native-hash",
            Self::HeapNativeVec => "heap-native-vec",
            Self::HeapBTreeMap => "heap-btree-map",
            Self::HeapHashMap => "heap-hash-map",
            Self::HeapVec => "heap-vec",
        }
    }
    pub fn heap(self) -> bool {
        matches!(
            self,
            Self::HeapBTreeMap
                | Self::HeapHashMap
                | Self::HeapVec
                | Self::HeapNativeMap
                | Self::HeapNativeHash
                | Self::HeapNativeVec
        )
    }
    pub fn sequence(self) -> bool {
        matches!(
            self,
            Self::NativeVec
                | Self::StableDeque
                | Self::EncodedRetainedDeque
                | Self::HeapVec
                | Self::HeapNativeVec
        )
    }
}
#[derive(CandidType, Deserialize, Serialize, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Operation {
    Get,
    Insert,
    GetBatch,
    WarmGetBatch,
    Scan,
}
#[derive(CandidType, Deserialize, Serialize, Clone, Debug)]
pub struct Request {
    pub kind: Kind,
    pub operation: Operation,
    pub keys: Vec<u64>,
    pub repeat: u32,
}
#[derive(CandidType, Deserialize, Serialize, Clone, Debug, Default, PartialEq, Eq)]
pub struct Outcome {
    pub checksum: u64,
    pub found: u64,
    pub operations: u64,
}
impl Outcome {
    pub fn consume(&mut self, value: Option<u64>) {
        self.operations += 1;
        if let Some(v) = value {
            self.found += 1;
            self.checksum = self.checksum.wrapping_add(v);
        }
    }
}
#[derive(CandidType, Deserialize, Serialize, Clone, Debug)]
pub struct Sample {
    pub body: u64,
    pub hot: u64,
    pub warmup: u64,
    pub outcome: Outcome,
}
#[derive(CandidType, Deserialize, Serialize, Clone, Debug)]
pub struct State {
    pub length: u64,
    pub revision: u64,
    pub counters: Vec<(String, u64)>,
}
pub fn value(key: u64) -> u64 {
    key.wrapping_mul(17).wrapping_add(23)
}
/// Identical shuffled insertion history for every keyed collection. Even keys
/// leave neighboring missing/new keys; sequences instead store value(index).
pub fn population(size: u64) -> Vec<u64> {
    let mut keys: Vec<_> = (0..size).map(|i| 2 * i).collect();
    let mut state = 0x243f6a8885a308d3u64;
    for i in (1..keys.len()).rev() {
        state = state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        keys.swap(i, (state % (i as u64 + 1)) as usize);
    }
    keys
}
