//! Successor adds an age index; the engine companion explicitly recodes rows.
use crate::api::Row;
use ashroot::{
    Cascade, DatabaseSpec, Descending, Foreign, I0, I1, I2, I3, Ordered, Projection, Restrict,
    TableSpec, Unique,
};

pub struct Fleet;
pub struct People;
pub struct Cars;
pub struct Passes;
pub struct Locks;
pub struct Score;
pub struct Name;
pub struct CountryScore;
pub struct Age;
pub struct CarOwner;
pub struct PassOwner;
pub struct PassCar;
pub struct LockPass;

const POLICY: [u8; 32] = cdk_rsx_memory_abi::semantic_contract(
    "ashroot-probe/schema-v2",
    &[include_str!("v2.rs"), include_str!("../api.rs")],
    &[
        if cfg!(feature = "mixed") {
            [0x61; 32]
        } else {
            [0x62; 32]
        },
        if cfg!(feature = "v2-engine") {
            [0x71; 32]
        } else {
            [0x72; 32]
        },
        if cfg!(feature = "v2-unique-age") {
            [0x81; 32]
        } else {
            [0x82; 32]
        },
    ],
);

impl DatabaseSpec for Fleet {
    type Key = u64;
    type Tables = ashroot::list![People, Cars, Passes, Locks];
    const POLICY: [u8; 32] = POLICY;
}

#[cfg(feature = "v2-engine")]
type PeopleBackend = ashroot::backend::Hylix;
#[cfg(not(feature = "v2-engine"))]
type PeopleBackend = ashroot::backend::Nyxus;
#[cfg(feature = "v2-engine")]
type CarsBackend = ashroot::backend::Minima;
#[cfg(all(feature = "mixed", not(feature = "v2-engine")))]
type CarsBackend = ashroot::backend::Hylix;
#[cfg(not(feature = "mixed"))]
type CarsBackend = ashroot::backend::Nyxus;
#[cfg(all(feature = "mixed", not(feature = "v2-engine")))]
type PassesBackend = ashroot::backend::Minima;
#[cfg(any(not(feature = "mixed"), feature = "v2-engine"))]
type PassesBackend = ashroot::backend::Nyxus;
#[cfg(feature = "mixed")]
type LocksBackend = ashroot::backend::Hylix;
#[cfg(not(feature = "mixed"))]
type LocksBackend = ashroot::backend::Nyxus;

#[cfg(feature = "v2-unique-age")]
type AgeIndex = Unique<Age>;
#[cfg(not(feature = "v2-unique-age"))]
type AgeIndex = Ordered<Age>;

macro_rules! table {
    ($name:ty, $position:ty, $backend:ty, $indexes:ty) => {
        // SAFETY: every Row is four immutable resource-free scalar fields;
        // projection/validation has no effects or aliases. POLICY captures all
        // row/schema inputs and every selected engine/uniqueness configuration.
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
    PeopleBackend,
    ashroot::list![
        Descending<Score>,
        Unique<Name>,
        Ordered<CountryScore>,
        AgeIndex
    ]
);
table!(
    Cars,
    I1,
    CarsBackend,
    ashroot::list![Foreign<CarOwner, People, Cascade>]
);
table!(
    Passes,
    I2,
    PassesBackend,
    ashroot::list![
        Foreign<PassOwner, People, Cascade>,
        Foreign<PassCar, Cars, Cascade>
    ]
);
table!(
    Locks,
    I3,
    LocksBackend,
    ashroot::list![Foreign<LockPass, Passes, Restrict>]
);

macro_rules! field {
    ($projection:ty, $table:ty, $position:ty, $field:ident) => {
        impl Projection<$table> for $projection {
            type Key = u64;
            type Position = $position;
            const POLICY: [u8; 32] = POLICY;
            fn project(row: &Row) -> ashroot::Result<Option<u64>> {
                Ok(Some(row.$field))
            }
        }
    };
}
field!(Score, People, I0, score);
field!(Name, People, I1, name);
field!(Age, People, I3, a);
field!(CarOwner, Cars, I0, a);
field!(PassOwner, Passes, I0, a);
field!(PassCar, Passes, I1, b);
field!(LockPass, Locks, I0, a);
impl Projection<People> for CountryScore {
    type Key = (u64, u64);
    type Position = I2;
    const POLICY: [u8; 32] = POLICY;
    fn project(row: &Row) -> ashroot::Result<Option<Self::Key>> {
        Ok(Some((row.b, row.score)))
    }
}
