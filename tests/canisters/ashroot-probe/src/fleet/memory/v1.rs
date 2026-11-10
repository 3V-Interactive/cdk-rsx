//! Current-generation predecessor: the original four-table business schema.
use crate::api::Row;
use cdk_rsx_ashroot::{
    Cascade, DatabaseSpec, Descending, Foreign, I0, I1, I2, I3, Ordered, Restrict, TableSpec,
    Unique,
};

pub struct Fleet;
pub struct People;
pub struct Cars;
pub struct Passes;
pub struct Locks;

const POLICY: [u8; 32] = cdk_rsx_memory_abi::semantic_contract(
    "ashroot-probe/schema-v1",
    &[],
    &[
        cdk_rsx_source_policy::source_policy!("v1.rs", "../../api.rs"),
        if cfg!(feature = "mixed") {
            [0x61; 32]
        } else {
            [0x62; 32]
        },
    ],
);

impl DatabaseSpec for Fleet {
    type Key = u64;
    type Tables = cdk_rsx_ashroot::list![People, Cars, Passes, Locks];
    const POLICY: [u8; 32] = POLICY;
}

#[cfg(feature = "mixed")]
type Stable = cdk_rsx_ashroot::backend::Hylix;
#[cfg(not(feature = "mixed"))]
type Stable = cdk_rsx_ashroot::backend::Nyxus;
#[cfg(feature = "mixed")]
type Slots = cdk_rsx_ashroot::backend::Minima;
#[cfg(not(feature = "mixed"))]
type Slots = cdk_rsx_ashroot::backend::Nyxus;

macro_rules! table {
    ($name:ty, $position:ty, $backend:ty, $indexes:ty) => {
        // SAFETY: Row contains four scalar u64 fields and no aliases or interior
        // mutation. Every projection below is a pure field/tuple projection.
        // POLICY captures the complete row, schema and selected engine inputs.
        unsafe impl TableSpec for $name {
            type Key = u64;
            type Row = Row;
            type Backend = $backend;
            type Indexes = $indexes;
            type Position = $position;
            const POLICY: [u8; 32] = POLICY;
        }
    };
}
table!(
    People,
    I0,
    cdk_rsx_ashroot::backend::Nyxus,
    cdk_rsx_ashroot::list![Descending<Score>, Unique<Name>, Ordered<CountryScore>]
);
table!(
    Cars,
    I1,
    Stable,
    cdk_rsx_ashroot::list![Foreign<CarOwner, People, Cascade>]
);
table!(
    Passes,
    I2,
    Slots,
    cdk_rsx_ashroot::list![
        Foreign<PassOwner, People, Cascade>,
        Foreign<PassCar, Cars, Cascade>
    ]
);
table!(
    Locks,
    I3,
    Stable,
    cdk_rsx_ashroot::list![Foreign<LockPass, Passes, Restrict>]
);

cdk_rsx_ashroot::projection! { pub Score for People[I0] -> u64 {
    dependencies: [POLICY], project: |row| Ok(Some(row.score))
} }
cdk_rsx_ashroot::projection! { pub Name for People[I1] -> u64 {
    dependencies: [POLICY], project: |row| Ok(Some(row.name))
} }
cdk_rsx_ashroot::projection! { pub CountryScore for People[I2] -> (u64,u64) {
    dependencies: [POLICY], project: |row| Ok(Some((row.b, row.score)))
} }
cdk_rsx_ashroot::projection! { pub CarOwner for Cars[I0] -> u64 {
    dependencies: [POLICY], project: |row| Ok(Some(row.a))
} }
cdk_rsx_ashroot::projection! { pub PassOwner for Passes[I0] -> u64 {
    dependencies: [POLICY], project: |row| Ok(Some(row.a))
} }
cdk_rsx_ashroot::projection! { pub PassCar for Passes[I1] -> u64 {
    dependencies: [POLICY], project: |row| Ok(Some(row.b))
} }
cdk_rsx_ashroot::projection! { pub LockPass for Locks[I0] -> u64 {
    dependencies: [POLICY], project: |row| Ok(Some(row.a))
} }
