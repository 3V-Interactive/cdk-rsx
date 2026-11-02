//! Current-generation predecessor: the original four-table business schema.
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
pub struct CarOwner;
pub struct PassOwner;
pub struct PassCar;
pub struct LockPass;

const POLICY: [u8; 32] = cdk_rsx_memory_abi::semantic_contract(
    "ashroot-probe/schema-v1",
    &[include_str!("v1.rs"), include_str!("../api.rs")],
    &[if cfg!(feature = "mixed") {
        [0x61; 32]
    } else {
        [0x62; 32]
    }],
);

impl DatabaseSpec for Fleet {
    type Key = u64;
    type Tables = ashroot::list![People, Cars, Passes, Locks];
    const POLICY: [u8; 32] = POLICY;
}

#[cfg(feature = "mixed")]
type Stable = ashroot::backend::Hylix;
#[cfg(not(feature = "mixed"))]
type Stable = ashroot::backend::Nyxus;
#[cfg(feature = "mixed")]
type Slots = ashroot::backend::Minima;
#[cfg(not(feature = "mixed"))]
type Slots = ashroot::backend::Nyxus;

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
    ashroot::backend::Nyxus,
    ashroot::list![Descending<Score>, Unique<Name>, Ordered<CountryScore>]
);
table!(
    Cars,
    I1,
    Stable,
    ashroot::list![Foreign<CarOwner, People, Cascade>]
);
table!(
    Passes,
    I2,
    Slots,
    ashroot::list![
        Foreign<PassOwner, People, Cascade>,
        Foreign<PassCar, Cars, Cascade>
    ]
);
table!(
    Locks,
    I3,
    Stable,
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
