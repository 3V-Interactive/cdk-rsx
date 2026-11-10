//! Identical physical rows/projections for direct and checked implementations.
use cdk_rsx_ashroot::{Error, Key, PrimaryKey, Result, Text};
use core::{
    cmp::Ordering,
    ops::{Deref, DerefMut},
};

pub mod counts {
    pub const ID_COMPARE: usize = 0;
    pub const KEY_DECODE: usize = 1;
    pub const VALUE_DECODE: usize = 2;
    pub const VALUE_ENCODE: usize = 3;
    pub const VALUE_RETIRE: usize = 4;
    pub const VALIDATE: usize = 5;
    pub const PROJECT: usize = 6;
    pub const FACTORY: usize = 7;
    pub const BODY_BYTES: usize = 8;
    pub const OWNER_RETIRE: usize = 9;
    #[cfg(all(feature = "counted", not(target_family = "wasm")))]
    thread_local! { static COUNTS: core::cell::Cell<[u64; 10]> = const { core::cell::Cell::new([0; 10]) }; }
    #[inline(always)]
    pub fn add(_kind: usize, _n: u64) {
        #[cfg(all(feature = "counted", not(target_family = "wasm")))]
        COUNTS.with(|c| {
            let mut n = c.get();
            n[_kind] += _n;
            c.set(n);
        });
    }
    pub fn reset() {
        #[cfg(all(feature = "counted", not(target_family = "wasm")))]
        COUNTS.with(|c| c.set([0; 10]));
    }
    pub fn get() -> [u64; 10] {
        #[cfg(all(feature = "counted", not(target_family = "wasm")))]
        {
            COUNTS.with(core::cell::Cell::get)
        }
        #[cfg(not(all(feature = "counted", not(target_family = "wasm"))))]
        {
            [0; 10]
        }
    }
}

#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Id(pub u64);
impl PartialOrd for Id {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
impl Ord for Id {
    fn cmp(&self, other: &Self) -> Ordering {
        counts::add(counts::ID_COMPARE, 1);
        self.0.cmp(&other.0)
    }
}
// SAFETY: one resource-free integer, deterministic ordering/encoding. Counted
// native builds only observe comparisons; they never alter their result.
unsafe impl cdk_rsx_engine_nyxus::NyxusData for Id {
    const __NYXUS_POLICY: [u8; 32] = <u64 as Key>::POLICY;
}
unsafe impl Key for Id {
    const WIDTH: usize = 8;
    const POLICY: [u8; 32] = <u64 as Key>::POLICY;
    fn encode(&self, out: &mut [u8]) {
        <u64 as Key>::encode(&self.0, out)
    }
    fn decode(bytes: &[u8]) -> Result<Self> {
        counts::add(counts::KEY_DECODE, 1);
        <u64 as Key>::decode(bytes).map(Self)
    }
}
unsafe impl PrimaryKey for Id {
    const MIN: Self = Self(0);
    const MAX: Self = Self(u64::MAX);
}

cdk_rsx_ashroot::record! {
    #[repr(C)]
    pub struct Record {
        pub age:u64,
        pub name:Text<24>,
        pub country:u64,
        pub score:u64,
        pub owner:u64,
        pub car:u64,
        pub has_owner:bool,
        pub has_car:bool,
        pub enabled:bool,
    }
}

#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Row(pub Record);
impl Deref for Row {
    type Target = Record;
    fn deref(&self) -> &Record {
        &self.0
    }
}
impl DerefMut for Row {
    fn deref_mut(&mut self) -> &mut Record {
        &mut self.0
    }
}
// SAFETY: the transparent field is the admitted resource-free Record.
unsafe impl cdk_rsx_engine_nyxus::NyxusData for Row {
    const __NYXUS_POLICY: [u8; 32] = Record::ASHROOT_POLICY;
}
impl Row {
    pub fn from_input(row: &crate::api::Row) -> Result<Self> {
        Ok(Self(Record {
            age: row.age,
            name: Text::new(&row.name)?,
            country: row.country,
            score: row.score,
            owner: row.owner,
            car: row.car,
            has_owner: row.has_owner,
            has_car: row.has_car,
            enabled: row.enabled,
        }))
    }
    pub fn output(&self) -> crate::api::Row {
        crate::api::Row {
            age: self.age,
            name: self.name.as_str().to_owned(),
            country: self.country,
            score: self.score,
            owner: self.owner,
            car: self.car,
            has_owner: self.has_owner,
            has_car: self.has_car,
            enabled: self.enabled,
            bonus: 0,
        }
    }
    pub fn digest(&self, out: &mut crate::api::Outcome, kind: u8) {
        out.mix(self.score);
        if kind != 0 {
            out.mix(self.age);
            out.mix(self.country);
            out.mix(self.owner);
            out.mix(self.car);
            out.mix(self.has_owner as u64);
            out.mix(self.has_car as u64);
            out.mix(self.enabled as u64);
            out.mix(self.name.len() as u64);
            for &b in self.name.as_bytes() {
                out.mix(b as u64)
            }
        }
    }
    #[cfg(feature = "hylix")]
    pub fn into_stable<'s>(
        self,
        owners: &'s cdk_rsx_collections::hylix::ownership::Owners,
    ) -> cdk_rsx_collections::hylix::ownership::Owned<'s, Self> {
        // SAFETY: every field is resource-free; no decoded owning edge exists.
        unsafe { owners.__produce(|| self) }
    }
}

#[cfg(feature = "hylix")]
impl cdk_rsx_engine_hylix::Codec for Row {
    const SIZE: usize = <Record as cdk_rsx_engine_hylix::Codec>::SIZE;
    const __CODEC_POLICY: [u8; 32] = Record::ASHROOT_POLICY;
    fn encode(&self, out: &mut [u8]) {
        counts::add(counts::VALUE_ENCODE, 1);
        cdk_rsx_engine_hylix::Codec::encode(&self.0, out)
    }
    fn decode(bytes: &[u8]) -> cdk_rsx_engine_hylix::Result<Self> {
        counts::add(counts::VALUE_DECODE, 1);
        cdk_rsx_engine_hylix::Codec::decode(bytes).map(Self)
    }
}
#[cfg(feature = "hylix")]
unsafe impl cdk_rsx_engine_hylix::HylixValue for Row {
    fn retire(
        self,
        storage: &mut dyn cdk_rsx_engine_hylix::Storage,
    ) -> cdk_rsx_engine_hylix::Result<()> {
        counts::add(counts::VALUE_RETIRE, 1);
        cdk_rsx_engine_hylix::HylixValue::retire(self.0, storage)
    }
}
#[cfg(feature = "minima")]
impl cdk_rsx_engine_minima::Fixed for Row {
    const WIDTH: usize = <Record as cdk_rsx_engine_minima::Fixed>::WIDTH;
    const CONTRACT: [u8; 32] = Record::ASHROOT_POLICY;
    fn encode(&self, out: &mut [u8]) {
        counts::add(counts::VALUE_ENCODE, 1);
        cdk_rsx_engine_minima::Fixed::encode(&self.0, out)
    }
    fn decode(bytes: &[u8]) -> cdk_rsx_engine_minima::Result<Self> {
        counts::add(counts::VALUE_DECODE, 1);
        cdk_rsx_engine_minima::Fixed::decode(bytes).map(Self)
    }
}

pub fn validate(row: &Row) -> Result<()> {
    counts::add(counts::VALIDATE, 1);
    if row.age > 200
        || row.country > 999
        || (!row.has_owner && row.owner != 0)
        || (!row.has_car && row.car != 0)
    {
        Err(Error::InvalidKey)
    } else {
        Ok(())
    }
}
pub fn age(row: &Row) -> u64 {
    counts::add(counts::PROJECT, 1);
    row.age
}
pub fn name(row: &Row) -> Text<24> {
    counts::add(counts::PROJECT, 1);
    row.name
}
pub fn country(row: &Row) -> u64 {
    counts::add(counts::PROJECT, 1);
    row.country
}
pub fn score(row: &Row) -> u64 {
    counts::add(counts::PROJECT, 1);
    row.score
}
pub fn sparse(row: &Row) -> Option<u64> {
    counts::add(counts::PROJECT, 1);
    row.enabled.then_some(row.score)
}
pub fn owner(row: &Row) -> Option<Id> {
    counts::add(counts::PROJECT, 1);
    row.has_owner.then_some(Id(row.owner))
}
pub fn car(row: &Row) -> Option<Id> {
    counts::add(counts::PROJECT, 1);
    row.has_car.then_some(Id(row.car))
}
pub fn composite(row: &Row) -> (u64, u64) {
    counts::add(counts::PROJECT, 1);
    (row.country, row.score)
}
pub fn owner_score(row: &Row) -> (u64, u64) {
    counts::add(counts::PROJECT, 1);
    (row.owner, row.score)
}

#[path = "model_v2.rs"]
mod v2;
pub use v2::VersionedRow;

/// Same fixed key representation as the private Ashroot adapter, for direct SDK controls.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Encoded<K: Key>(pub K);
#[cfg(feature = "hylix")]
impl<K: Key> cdk_rsx_engine_hylix::Codec for Encoded<K> {
    const SIZE: usize = K::WIDTH;
    const __CODEC_POLICY: [u8; 32] = K::POLICY;
    fn encode(&self, out: &mut [u8]) {
        K::encode(&self.0, out)
    }
    fn decode(bytes: &[u8]) -> cdk_rsx_engine_hylix::Result<Self> {
        K::decode(bytes)
            .map(Self)
            .map_err(|_| cdk_rsx_engine_hylix::Error::Bounds)
    }
}
#[cfg(feature = "hylix")]
unsafe impl<K: Key> cdk_rsx_engine_hylix::HylixValue for Encoded<K> {
    fn retire(self, _: &mut dyn cdk_rsx_engine_hylix::Storage) -> cdk_rsx_engine_hylix::Result<()> {
        Ok(())
    }
}
