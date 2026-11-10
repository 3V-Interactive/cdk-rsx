//! New source generation: reordered/added/dropped tables and changed policies.
use crate::api::Row;
use cdk_rsx_ashroot::{
    Cascade, DatabaseSpec, Descending, Foreign, I0, I1, I2, I3, I4, Ordered, SetNull, TableSpec,
    Unique,
};
cdk_rsx_ashroot::record! { pub struct CarRow {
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
    pub fn from_dto(row: Row) -> cdk_rsx_ashroot::Result<Self> {
        if row.a > 1 {
            return Err(cdk_rsx_ashroot::Error::InvalidKey);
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
pub struct Passes;
pub struct Tags;
pub struct Receipts;
const POLICY: [u8; 32] = cdk_rsx_memory_abi::semantic_contract(
    "ashroot-probe/schema-v3",
    &[],
    &[
        cdk_rsx_source_policy::source_policy!("v3.rs", "../../api.rs"),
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
    type Tables = cdk_rsx_ashroot::list![Passes, People, Tags, Cars, Receipts];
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
    cdk_rsx_ashroot::backend::Nyxus,
    cdk_rsx_ashroot::list![Foreign<PassCar,Cars,Cascade>]
);
table!(
    People,
    I1,
    Stable,
    cdk_rsx_ashroot::list![Descending<Score>, Unique<Name>, Ordered<Age>]
);
table!(
    Tags,
    I2,
    Stable,
    cdk_rsx_ashroot::list![Foreign<TagCar,Cars,Cascade>,Foreign<TagReceipt,Receipts,Cascade>,Unique<TagName>]
);
table!(
    Receipts,
    I4,
    Slots,
    cdk_rsx_ashroot::list![Foreign<ReceiptPass,Passes,Cascade>,Foreign<ReceiptTag,Tags,Cascade>]
);
// SAFETY: CarRow is a portable resource-free record. Its projections, validation
// and nullable setter are pure and preserve all unrelated fields exactly.
cdk_rsx_ashroot::table! { unsafe pub Cars {
    key: u64, row: CarRow, backend: CarsBackend, position: I3,
    indexes: cdk_rsx_ashroot::list![Foreign<CarOwner,People,SetNull>,Unique<AttachedName>],
    policy: POLICY,
    validate: |row| {
        if !row.has_owner && row.owner != 0 {
            Err(cdk_rsx_ashroot::Error::InvalidKey)
        } else {
            Ok(())
        }
    },
} }

cdk_rsx_ashroot::projection! { pub Score for People[I0] -> u64 {
    dependencies: [POLICY], project: |row| Ok(Some(row.score / 10))
} }
cdk_rsx_ashroot::projection! { pub Name for People[I1] -> u64 {
    dependencies: [POLICY], project: |row| Ok(Some(row.name))
} }
cdk_rsx_ashroot::projection! { pub Age for People[I2] -> u64 {
    dependencies: [POLICY], project: |row| Ok(Some(row.a))
} }
cdk_rsx_ashroot::projection! { pub PassCar for Passes[I0] -> u64 {
    dependencies: [POLICY], project: |row| Ok(Some(row.b))
} }
cdk_rsx_ashroot::projection! { pub TagCar for Tags[I0] -> u64 {
    dependencies: [POLICY], project: |row| Ok(Some(row.a))
} }
cdk_rsx_ashroot::projection! { pub TagName for Tags[I2] -> u64 {
    dependencies: [POLICY], project: |row| Ok(Some(row.name))
} }
cdk_rsx_ashroot::projection! { pub ReceiptPass for Receipts[I0] -> u64 {
    dependencies: [POLICY], project: |row| Ok(Some(row.a))
} }
cdk_rsx_ashroot::projection! { pub TagReceipt for Tags[I1] -> u64 {
    dependencies: [POLICY], project: |row| Ok((row.b != 0).then_some(row.b))
} }
cdk_rsx_ashroot::projection! { pub ReceiptTag for Receipts[I1] -> u64 {
    dependencies: [POLICY], project: |row| Ok((row.b != 0).then_some(row.b))
} }
cdk_rsx_ashroot::projection! { pub AttachedName for Cars[I1] -> u64 {
    dependencies: [POLICY], project: |row| Ok(Some(if row.has_owner { row.name } else { 0 }))
} }
cdk_rsx_ashroot::nullable_projection! { pub CarOwner for Cars[I0] {
    present: has_owner, key: owner, dependencies: [POLICY]
} }

macro_rules! migrate_from {
    ($name:ident, $source:ident) => {
        pub(crate) fn $name<'s>(
            upgrade: &cdk_rsx_store::Upgrade<'s>,
            source: cdk_rsx_store::Detached<'s, cdk_rsx_ashroot::Memory<super::$source::Fleet>>,
            resources: &cdk_rsx_ashroot::backend::Resources,
        ) -> cdk_rsx_store::Detached<'s, cdk_rsx_ashroot::Memory<Fleet>> {
            #[cfg(feature = "mixed")]
            let maps = cdk_rsx_ashroot::mappers!(
                cdk_rsx_ashroot::migration::from::<crate::fleet::memory::$source::Passes, _>(
                    cdk_rsx_ashroot::migration::Recode(v3_pass)
                ),
                cdk_rsx_ashroot::migration::from::<crate::fleet::memory::$source::People, _>(
                    cdk_rsx_ashroot::migration::Recode(v3_person)
                ),
                cdk_rsx_ashroot::migration::New,
                cdk_rsx_ashroot::migration::from::<crate::fleet::memory::$source::Cars, _>(
                    cdk_rsx_ashroot::migration::Recode(v3_car)
                ),
                cdk_rsx_ashroot::migration::New
            );
            #[cfg(not(feature = "mixed"))]
            let maps = cdk_rsx_ashroot::mappers!(
                cdk_rsx_ashroot::migration::from::<crate::fleet::memory::$source::Passes, _>(
                    cdk_rsx_ashroot::migration::Reindex
                ),
                cdk_rsx_ashroot::migration::from::<crate::fleet::memory::$source::People, _>(
                    cdk_rsx_ashroot::migration::Reindex
                ),
                cdk_rsx_ashroot::migration::New,
                cdk_rsx_ashroot::migration::from::<crate::fleet::memory::$source::Cars, _>(
                    cdk_rsx_ashroot::migration::NativeValues(native_car)
                ),
                cdk_rsx_ashroot::migration::New
            );
            cdk_rsx_ashroot::migration::migrate::<
                crate::fleet::memory::$source::Fleet,
                crate::fleet::memory::v3::Fleet,
                _,
            >(
                upgrade,
                source,
                resources,
                maps,
                cdk_rsx_ashroot::Limits {
                    rows: 2_000_000,
                    edges: 10_000_000,
                    bytes: 256 << 20,
                },
            )
        }
    };
}
migrate_from!(from_v1, v1);
migrate_from!(from_v2, v2);
#[cfg(all(feature = "v3", feature = "mixed"))]
fn v3_person(
    row: &crate::api::Row,
    sink: &mut cdk_rsx_ashroot::migration::Sink<'_, '_, crate::fleet::memory::v3::People>,
) -> cdk_rsx_ashroot::Result<()> {
    cdk_rsx_collections::hylix::ownership::scope(|owners| {
        sink.store(crate::api::Row::from_owned_fields(
            owners,
            crate::api::RowFields {
                a: owners.plain(row.a),
                b: owners.plain(row.b),
                score: owners.plain(row.score),
                name: owners.plain(row.name),
            },
        ))
    })
}
#[cfg(all(feature = "v3", feature = "mixed"))]
fn v3_pass(
    row: &crate::api::Row,
    sink: &mut cdk_rsx_ashroot::migration::Sink<'_, '_, crate::fleet::memory::v3::Passes>,
) -> cdk_rsx_ashroot::Result<()> {
    sink.store(*row)
}
#[cfg(all(feature = "v3", feature = "mixed"))]
fn v3_car(
    row: &crate::api::Row,
    sink: &mut cdk_rsx_ashroot::migration::Sink<'_, '_, crate::fleet::memory::v3::Cars>,
) -> cdk_rsx_ashroot::Result<()> {
    let row = car(row);
    #[cfg(feature = "v3-hylix-car")]
    {
        cdk_rsx_collections::hylix::ownership::scope(|o| sink.store(row.into_stable(o)))
    }
    #[cfg(not(feature = "v3-hylix-car"))]
    {
        sink.store(row)
    }
}

#[cfg(not(feature = "mixed"))]
fn native_car(row: crate::api::Row) -> cdk_rsx_ashroot::Result<CarRow> {
    Ok(car(&row))
}

fn car(row: &crate::api::Row) -> CarRow {
    CarRow {
        has_owner: true,
        owner: if cfg!(feature = "v3-missing-parent") {
            u64::MAX
        } else {
            row.a
        },
        score: row.score,
        name: row.name,
    }
}
