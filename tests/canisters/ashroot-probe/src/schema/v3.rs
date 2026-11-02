//! New source generation: reordered/added/dropped tables and changed policies.
use crate::api::Row;
use ashroot::{
    Cascade, DatabaseSpec, Descending, Foreign, I0, I1, I2, I3, I4, NullableProjection, Ordered,
    Projection, SetNull, TableSpec, Unique,
};
ashroot::record! { pub struct CarRow {
    pub has_owner: bool, pub owner: u64, pub score: u64, pub name: u64,
} }
impl CarRow {
    pub fn dto(&self) -> Row {
        Row {
            a: u64::from(self.has_owner),
            b: self.owner,
            score: self.score,
            name: self.name,
        }
    }
    pub fn from_dto(row: Row) -> ashroot::Result<Self> {
        if row.a > 1 {
            return Err(ashroot::Error::InvalidKey);
        }
        Ok(Self {
            has_owner: row.a != 0,
            owner: row.b,
            score: row.score,
            name: row.name,
        })
    }
}
pub struct Fleet;
pub struct People;
pub struct Cars;
pub struct Passes;
pub struct Tags;
pub struct Receipts;
pub struct Score;
pub struct Name;
pub struct Age;
pub struct CarOwner;
pub struct AttachedName;
pub struct PassCar;
pub struct TagCar;
pub struct TagReceipt;
pub struct TagName;
pub struct ReceiptPass;
pub struct ReceiptTag;
const POLICY: [u8; 32] = cdk_rsx_memory_abi::semantic_contract(
    "ashroot-probe/schema-v3",
    &[include_str!("v3.rs"), include_str!("../api.rs")],
    &[
        if cfg!(feature = "mixed") {
            [0x61; 32]
        } else {
            [0x62; 32]
        },
        if cfg!(feature = "v3-missing-parent") {
            [0x93; 32]
        } else {
            [0x94; 32]
        },
        if cfg!(feature = "v3-hylix-car") {
            [0x95; 32]
        } else {
            [0x96; 32]
        },
    ],
);
impl DatabaseSpec for Fleet {
    type Key = u64;
    type Tables = ashroot::list![Passes, People, Tags, Cars, Receipts];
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
#[cfg(feature = "v3-hylix-car")]
type CarsBackend = Stable;
#[cfg(not(feature = "v3-hylix-car"))]
type CarsBackend = Slots;
macro_rules! table {
    ($table:ty,$position:ty,$backend:ty,$indexes:ty) => {
        // SAFETY: Row is resource-free and immutable through shared access; every
        // projector below is pure, with complete interpretation captured in POLICY.
        unsafe impl TableSpec for $table {
            type Key = u64;
            type Row = Row;
            type Backend = $backend;
            type Position = $position;
            type Indexes = $indexes;
            const POLICY: [u8; 32] = POLICY;
        }
    };
}
table!(
    Passes,
    I0,
    ashroot::backend::Nyxus,
    ashroot::list![Foreign<PassCar,Cars,Cascade>]
);
table!(
    People,
    I1,
    Stable,
    ashroot::list![Descending<Score>, Unique<Name>, Ordered<Age>]
);
table!(
    Tags,
    I2,
    Stable,
    ashroot::list![Foreign<TagCar,Cars,Cascade>,Foreign<TagReceipt,Receipts,Cascade>,Unique<TagName>]
);
table!(
    Receipts,
    I4,
    Slots,
    ashroot::list![Foreign<ReceiptPass,Passes,Cascade>,Foreign<ReceiptTag,Tags,Cascade>]
);
// SAFETY: CarRow is a portable resource-free record. Its projections, validation
// and nullable setter are pure and preserve all unrelated fields exactly.
unsafe impl TableSpec for Cars {
    type Key = u64;
    type Row = CarRow;
    type Backend = CarsBackend;
    type Position = I3;
    type Indexes = ashroot::list![Foreign<CarOwner,People,SetNull>,Unique<AttachedName>];
    const POLICY: [u8; 32] = POLICY;
    fn validate(row: &CarRow) -> ashroot::Result<()> {
        if !row.has_owner && row.owner != 0 {
            Err(ashroot::Error::InvalidKey)
        } else {
            Ok(())
        }
    }
}
macro_rules! field {
    ($project:ty,$table:ty,$position:ty,$field:ident) => {
        impl Projection<$table> for $project {
            type Key = u64;
            type Position = $position;
            const POLICY: [u8; 32] = POLICY;
            fn project(row: &Row) -> ashroot::Result<Option<u64>> {
                Ok(Some(row.$field))
            }
        }
    };
}
field!(Name, People, I1, name);
field!(Age, People, I2, a);
field!(PassCar, Passes, I0, b);
field!(TagCar, Tags, I0, a);
field!(TagName, Tags, I2, name);
field!(ReceiptPass, Receipts, I0, a);
macro_rules! optional {
    ($project:ty,$table:ty,$position:ty) => {
        impl Projection<$table> for $project {
            type Key = u64;
            type Position = $position;
            const POLICY: [u8; 32] = POLICY;
            fn project(row: &Row) -> ashroot::Result<Option<u64>> {
                Ok((row.b != 0).then_some(row.b))
            }
        }
    };
}
optional!(TagReceipt, Tags, I1);
optional!(ReceiptTag, Receipts, I1);
impl Projection<People> for Score {
    type Key = u64;
    type Position = I0;
    const POLICY: [u8; 32] = POLICY;
    fn project(row: &Row) -> ashroot::Result<Option<u64>> {
        Ok(Some(row.score / 10))
    }
}
impl Projection<Cars> for CarOwner {
    type Key = u64;
    type Position = I0;
    const POLICY: [u8; 32] = POLICY;
    fn project(row: &CarRow) -> ashroot::Result<Option<u64>> {
        Ok(row.has_owner.then_some(row.owner))
    }
}
impl Projection<Cars> for AttachedName {
    type Key = u64;
    type Position = I1;
    const POLICY: [u8; 32] = POLICY;
    fn project(row: &CarRow) -> ashroot::Result<Option<u64>> {
        Ok(Some(if row.has_owner { row.name } else { 0 }))
    }
}
// SAFETY: copying this resource-free row creates no aliases/owners. Preview and
// commit clear exactly the flag and owner; score/name and every other row stay.
unsafe impl NullableProjection<Cars> for CarOwner {
    fn preview<R>(
        row: &CarRow,
        read: impl FnOnce(&CarRow) -> ashroot::Result<R>,
    ) -> ashroot::Result<R> {
        let mut row = *row;
        Self::clear(&mut row);
        read(&row)
    }
    fn clear(row: &mut CarRow) {
        row.has_owner = false;
        row.owner = 0;
    }
}
