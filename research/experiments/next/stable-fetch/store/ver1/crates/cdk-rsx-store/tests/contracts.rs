#![cfg(feature = "derive")]
use cdk_rsx_store::collections::{cell::Cell, map::Map};
use cdk_rsx_store::module::{Migration, Module};
use cdk_rsx_store::{Codec, Error, Persistent, Result, Store, VecMemory};

#[derive(Clone)]
struct Leaf<const N: usize>(u8);
impl<const N: usize> Codec for Leaf<N> {
    const SCHEMA: u64 = 12345; // Deliberately identical legacy-width identity.
    const MAX_SIZE: usize = N;
    const REFERENCE_DEPTH: Option<u32> = Some(0);
    fn encode(&self, out: &mut Vec<u8>) -> Result<()> {
        self.0.encode(out)
    }
    fn decode(bytes: &[u8]) -> Result<Self> {
        Ok(Self(u8::decode(bytes)?))
    }
}
#[derive(Persistent)]
struct Installed {
    entries: Map<u64, Cell<Leaf<1>>>,
}
impl cdk_rsx_store::MemoryContract for Installed {
    const VERSION: u32 = 1;
}
#[derive(Persistent)]
struct Changed {
    entries: Map<u64, Cell<Leaf<2>>>,
}
impl cdk_rsx_store::MemoryContract for Changed {
    const VERSION: u32 = 1;
}
#[derive(Persistent)]
struct Next {
    entries: Map<u64, Cell<Leaf<2>>>,
}
impl cdk_rsx_store::MemoryContract for Next {
    const VERSION: u32 = 2;
}

#[test]
fn nested_contract_change_is_rejected_even_when_u64_schema_matches() -> Result<()> {
    assert_eq!(Installed::SCHEMA, Changed::SCHEMA);
    assert_eq!(Installed::MAX_SIZE, Changed::MAX_SIZE);
    assert_ne!(Installed::CONTRACT, Changed::CONTRACT);
    let mut k = Store::format(VecMemory::new())?;
    Module::<Installed>::create(&mut k, |tx| {
        Ok(Installed {
            entries: Map::new(tx)?,
        })
    })?;
    assert!(matches!(
        Module::<Changed>::open(&k),
        Err(Error::SchemaMismatch)
    ));
    // Reusing a source handle through the incorrect typed contract is impossible:
    // the binding rejects before any user conversion can be invoked.
    let source = Module::<Installed>::open(&k)?;
    let migration = Migration::<Installed, Next>::begin(&source, &mut k, [71; 32], |tx, _| {
        Ok(Next {
            entries: Map::new(tx)?,
        })
    })?;
    assert!(matches!(
        Migration::<Changed, Next>::open(&k, [71; 32]),
        Err(Error::SchemaMismatch)
    ));
    migration.abort(&mut k)?;
    Ok(())
}
#[derive(Persistent)]
struct Ordered {
    alpha: u64,
    beta: Option<Leaf<1>>,
}
#[derive(Persistent)]
struct Reordered {
    beta: Option<Leaf<1>>,
    alpha: u64,
}
#[derive(Persistent)]
struct Renamed {
    alpha: u64,
    gamma: Option<Leaf<1>>,
}
#[derive(Persistent)]
enum First {
    Ready,
    Waiting(Leaf<1>),
}
#[derive(Persistent)]
enum Reorder {
    Waiting(Leaf<1>),
    Ready,
}
#[derive(Persistent)]
enum Different {
    Ready,
    Waiting(Leaf<2>),
}
#[test]
fn contracts_preserve_source_reordering_and_propagate_payload_changes() {
    assert_eq!(Ordered::CONTRACT, Reordered::CONTRACT);
    assert_ne!(Ordered::CONTRACT, Renamed::CONTRACT);
    assert_eq!(First::CONTRACT, Reorder::CONTRACT);
    assert_eq!(First::SCHEMA, Different::SCHEMA);
    assert_ne!(First::CONTRACT, Different::CONTRACT);
    assert_ne!(<(Leaf<1>,)>::CONTRACT, <(Leaf<2>,)>::CONTRACT);
    assert_ne!(
        <cdk_rsx_store::codec::BoundedVec<Leaf<1>, 4>>::CONTRACT,
        <cdk_rsx_store::codec::BoundedVec<Leaf<2>, 4>>::CONTRACT
    );
}
