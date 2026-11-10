//! Successor adds an age index; the engine companion explicitly recodes rows.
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
    "ashroot-probe/schema-v2",
    &[],
    &[
        cdk_rsx_source_policy::source_policy!("v2.rs", "../../api.rs"),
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
    type Tables = cdk_rsx_ashroot::list![People, Cars, Passes, Locks];
    const POLICY: [u8; 32] = POLICY;
}

#[cfg(feature = "v2-engine")]
type PeopleBackend = cdk_rsx_ashroot::backend::Hylix;
#[cfg(not(feature = "v2-engine"))]
type PeopleBackend = cdk_rsx_ashroot::backend::Nyxus;
#[cfg(feature = "v2-engine")]
type CarsBackend = cdk_rsx_ashroot::backend::Minima;
#[cfg(all(feature = "mixed", not(feature = "v2-engine")))]
type CarsBackend = cdk_rsx_ashroot::backend::Hylix;
#[cfg(not(feature = "mixed"))]
type CarsBackend = cdk_rsx_ashroot::backend::Nyxus;
#[cfg(all(feature = "mixed", not(feature = "v2-engine")))]
type PassesBackend = cdk_rsx_ashroot::backend::Minima;
#[cfg(any(not(feature = "mixed"), feature = "v2-engine"))]
type PassesBackend = cdk_rsx_ashroot::backend::Nyxus;
#[cfg(feature = "mixed")]
type LocksBackend = cdk_rsx_ashroot::backend::Hylix;
#[cfg(not(feature = "mixed"))]
type LocksBackend = cdk_rsx_ashroot::backend::Nyxus;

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
    cdk_rsx_ashroot::list![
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
    cdk_rsx_ashroot::list![Foreign<CarOwner, People, Cascade>]
);
table!(
    Passes,
    I2,
    PassesBackend,
    cdk_rsx_ashroot::list![
        Foreign<PassOwner, People, Cascade>,
        Foreign<PassCar, Cars, Cascade>
    ]
);
table!(
    Locks,
    I3,
    LocksBackend,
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
cdk_rsx_ashroot::projection! { pub Age for People[I3] -> u64 {
    dependencies: [POLICY], project: |row| Ok(Some(row.a))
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

/// Whole conversion belongs to the target's interpretation policy.
pub(crate) fn migrate<'s>(
    upgrade: &cdk_rsx_store::Upgrade<'s>,
    source: cdk_rsx_store::Detached<'s, cdk_rsx_ashroot::Memory<super::v1::Fleet>>,
    resources: &cdk_rsx_ashroot::backend::Resources,
) -> cdk_rsx_store::Detached<'s, cdk_rsx_ashroot::Memory<Fleet>> {
    let limits = cdk_rsx_ashroot::Limits {
        rows: 16_384,
        edges: 65_536,
        bytes: 8 << 20,
    };
    #[cfg(not(feature = "v2-engine"))]
    let maps = cdk_rsx_ashroot::mappers!(
        cdk_rsx_ashroot::migration::from::<crate::fleet::memory::v1::People, _>(
            cdk_rsx_ashroot::migration::Reindex
        ),
        cdk_rsx_ashroot::migration::from::<crate::fleet::memory::v1::Cars, _>(
            cdk_rsx_ashroot::migration::Reindex
        ),
        cdk_rsx_ashroot::migration::from::<crate::fleet::memory::v1::Passes, _>(
            cdk_rsx_ashroot::migration::Reindex
        ),
        cdk_rsx_ashroot::migration::from::<crate::fleet::memory::v1::Locks, _>(
            cdk_rsx_ashroot::migration::Reindex
        )
    );
    #[cfg(feature = "v2-engine")]
    let maps = cdk_rsx_ashroot::mappers!(
        cdk_rsx_ashroot::migration::from::<crate::fleet::memory::v1::People, _>(
            cdk_rsx_ashroot::migration::Recode(to_people)
        ),
        cdk_rsx_ashroot::migration::from::<crate::fleet::memory::v1::Cars, _>(
            cdk_rsx_ashroot::migration::Recode(to_cars)
        ),
        cdk_rsx_ashroot::migration::from::<crate::fleet::memory::v1::Passes, _>(
            cdk_rsx_ashroot::migration::Recode(to_passes)
        ),
        cdk_rsx_ashroot::migration::from::<crate::fleet::memory::v1::Locks, _>(
            cdk_rsx_ashroot::migration::Reindex
        ),
    );
    cdk_rsx_ashroot::migration::migrate::<
        crate::fleet::memory::v1::Fleet,
        crate::fleet::memory::v2::Fleet,
        _,
    >(upgrade, source, resources, maps, limits)
}
#[cfg(feature = "v2-engine")]
fn to_people(
    row: &crate::api::Row,
    sink: &mut cdk_rsx_ashroot::migration::Sink<'_, '_, crate::fleet::memory::v2::People>,
) -> cdk_rsx_ashroot::Result<()> {
    use cdk_rsx_collections::hylix::ownership;
    ownership::scope(|owners| {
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
#[cfg(feature = "v2-engine")]
fn to_cars(
    row: &crate::api::Row,
    sink: &mut cdk_rsx_ashroot::migration::Sink<'_, '_, crate::fleet::memory::v2::Cars>,
) -> cdk_rsx_ashroot::Result<()> {
    sink.store(*row)
}
#[cfg(feature = "v2-engine")]
fn to_passes(
    row: &crate::api::Row,
    sink: &mut cdk_rsx_ashroot::migration::Sink<'_, '_, crate::fleet::memory::v2::Passes>,
) -> cdk_rsx_ashroot::Result<()> {
    sink.store(*row)
}
