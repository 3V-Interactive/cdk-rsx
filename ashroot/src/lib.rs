//! Optional owner-private tables, maintained indexes and synchronous relationships.
#![feature(rustc_attrs, core_intrinsics)]
#![allow(internal_features)]
#![deny(unsafe_op_in_unsafe_fn)]

pub mod backend;
mod database;
pub mod index;
pub mod key;
mod macros;
pub mod migration;
pub mod planner;
pub mod query;
mod schema;

pub use database::{Database, Memory, TableRead};
pub use index::{
    Cascade, Descending, Foreign, NullableProjection, Ordered, Projection, Restrict, SetNull,
    Unique,
};
pub use key::{Desc, Key, PrimaryKey, Text};
pub use schema::{
    Cons, DatabaseSpec, I0, I1, I2, I3, I4, I5, I6, I7, List, Next, Nil, Position, TableSpec,
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RemoveOutcome {
    pub deleted: usize,
    pub nullified: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PutOutcome {
    Inserted,
    Replaced,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BatchCounts {
    pub inserted: usize,
    pub replaced: usize,
}
impl BatchCounts {
    pub fn len(&self) -> usize {
        self.inserted
            .checked_add(self.replaced)
            .expect("Ashroot batch count overflow")
    }
    pub fn is_empty(&self) -> bool {
        self.inserted == 0 && self.replaced == 0
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BatchError<K> {
    pub completed: BatchCounts,
    pub key: Option<K>,
    pub error: Error,
}
impl<K> From<BatchError<K>> for Error {
    fn from(error: BatchError<K>) -> Self {
        error.error
    }
}

pub type Result<T> = core::result::Result<T, Error>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    Store(cdk_rsx_store::Error),
    DuplicatePrimary,
    MissingRow,
    Unique { index: usize },
    MissingParent { table: usize },
    Restricted { table: usize },
    Limit,
    InvalidKey,
    Resource,
    Corrupt,
}
impl From<cdk_rsx_store::Error> for Error {
    fn from(error: cdk_rsx_store::Error) -> Self {
        Self::Store(error)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum DeleteRule {
    Restrict,
    Cascade,
    SetNull,
}

#[derive(Clone, Copy, Debug)]
pub struct Limits {
    pub rows: usize,
    pub edges: usize,
    pub bytes: usize,
}
impl Default for Limits {
    fn default() -> Self {
        Self {
            rows: 1024,
            edges: 4096,
            bytes: 1 << 20,
        }
    }
}
impl Limits {
    /// Controlled owner-local work may use the platform's execution/memory
    /// budgets directly. Public request processing should select finite bounds.
    pub const fn unbounded() -> Self {
        Self {
            rows: usize::MAX,
            edges: usize::MAX,
            bytes: usize::MAX,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct RowId<K> {
    pub table: usize,
    pub key: K,
}

pub(crate) fn invariant(ok: bool) {
    assert!(ok, "Ashroot storage invariant");
}

pub(crate) const POLICY: [u8; 32] = cdk_rsx_source_policy::source_policy!(
    "lib.rs",
    "key.rs",
    "index.rs",
    "schema.rs",
    "database.rs",
    "planner.rs",
    "query.rs",
    "migration.rs",
    "macros.rs",
    "backend/mod.rs"
);

#[doc(hidden)]
pub mod __private {
    pub const MEMORY_POLICY: [u8; 32] = crate::POLICY;
    pub use crate::schema::Tables;
    #[cfg(feature = "hylix")]
    pub use cdk_rsx_collections::hylix::ownership::{Owned, Owners};
    #[cfg(feature = "hylix")]
    pub use cdk_rsx_engine_hylix::{
        Codec, Error as HylixError, HylixValue, Result as HylixResult, Storage as HylixStorage,
    };
    #[cfg(feature = "minima")]
    pub use cdk_rsx_engine_minima::{Error as MinimaError, Fixed, Result as MinimaResult};
    pub use cdk_rsx_engine_nyxus::NyxusData;
    pub use cdk_rsx_memory_abi::CatalogGroup;
    pub use cdk_rsx_memory_abi::semantic_contract;
    pub use cdk_rsx_store::{
        ChildSlot, Identity, MemoryKey, ModuleChildren, ModuleMemory, Result as StoreResult, memory,
    };
}
