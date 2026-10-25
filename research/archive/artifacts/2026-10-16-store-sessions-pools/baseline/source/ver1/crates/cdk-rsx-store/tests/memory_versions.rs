#![cfg(feature = "derive")]

mod support;
use cdk_rsx_store::collections::cell::Cell;
use cdk_rsx_store::module::{MigrationPhase, Module, UpgradeContext, UpgradePlan, WorkBudget};
use cdk_rsx_store::{Codec, Error, MemoryContract, Result, Store, StoreWrite, VecMemory};

mod v1 {
    use super::*;

    #[derive(cdk_rsx_store::Persistent, cdk_rsx_store::MemoryContract)]
    pub struct Memory {
        pub balance: u64,
        pub control: Cell<u64>,
    }
}

mod v2 {
    use super::*;

    #[derive(cdk_rsx_store::Persistent, cdk_rsx_store::MemoryContract)]
    pub struct Memory {
        pub balance: u64,
        pub control: Cell<u64>,
    }

    // The representation is unchanged, but the unit is now one hundredth of
    // the old unit. The explicit module revision requires this conversion.
    pub fn upgrade(_: &mut UpgradeContext<'_>, old: &v1::Memory) -> Result<Memory> {
        Ok(Memory {
            balance: old.balance * 100,
            control: old.control,
        })
    }
}

mod v3 {
    use super::*;

    #[derive(cdk_rsx_store::Persistent, cdk_rsx_store::MemoryContract)]
    pub struct Memory {
        pub balance: u64,
        pub control: Cell<u64>,
    }
}

const PLAN_ID: [u8; 32] = [71; 32];
const PLAN: UpgradePlan<v1::Memory, v2::Memory> = UpgradePlan::new(PLAN_ID, v2::upgrade);

// A boundary derive depends on Record's contract, not on another derive's syntax.
mod v4 {
    use super::*;

    #[derive(MemoryContract)]
    pub struct Manual(pub u64);

    impl Codec for Manual {
        const SCHEMA: u64 = u64::SCHEMA;
        const MAX_SIZE: usize = u64::MAX_SIZE;

        fn encode(&self, out: &mut Vec<u8>) -> Result<()> {
            self.0.encode(out)
        }

        fn decode(bytes: &[u8]) -> Result<Self> {
            Ok(Self(u64::decode(bytes)?))
        }
    }

    impl cdk_rsx_store::Record for Manual {
        fn schema() -> cdk_rsx_store::Schema {
            cdk_rsx_store::Schema {
                fingerprint: Self::SCHEMA,
                fields: vec![],
                variants: vec![],
            }
        }
    }
}

#[test]
fn boundary_derive_accepts_a_handwritten_record_contract() {
    assert_eq!(v4::Manual::VERSION, 4);
    let mut store = Store::format(VecMemory::new()).unwrap();
    Module::create(&mut store, |_| Ok(v4::Manual(42))).unwrap();
    let store = Store::open(store.into_memory()).unwrap();
    assert_eq!(
        Module::<v4::Manual>::open(&store)
            .unwrap()
            .read(&store, |_, memory| Ok(memory.0)),
        Ok(42)
    );
}

fn initial() -> (Store<VecMemory>, Module<v1::Memory>) {
    let mut store = Store::format(VecMemory::new()).unwrap();
    let old = Module::create(&mut store, |write| {
        Ok(v1::Memory {
            balance: 25,
            control: Cell::new(write, 123)?,
        })
    })
    .unwrap();
    (store, old)
}

fn reopen(store: &mut Store<VecMemory>) {
    let previous = core::mem::replace(store, Store::format(VecMemory::new()).unwrap());
    *store = Store::open(previous.into_memory()).unwrap();
}

fn finish(store: &mut Store<VecMemory>) {
    for _ in 0..100 {
        reopen(store);
        let job = PLAN.open(store).unwrap();
        let owner = job.owner();
        if job.step(store, WorkBudget::new(2, 8192)).unwrap().phase == MigrationPhase::Complete {
            for _ in 0..100 {
                if store.write(owner, |write| write.reclaim_step(8)).unwrap() == 0 {
                    return;
                }
            }
            panic!("old root reclamation did not finish");
        }
    }
    panic!("same-schema upgrade did not finish");
}

#[test]
fn versioned_modules_infer_revision_without_changing_structural_schema() {
    assert_eq!(v1::Memory::VERSION, 1);
    assert_eq!(v2::Memory::VERSION, 2);
    assert_eq!(v3::Memory::VERSION, 3);
    assert_eq!(v1::Memory::SCHEMA, v2::Memory::SCHEMA);
    assert_eq!(v2::Memory::SCHEMA, v3::Memory::SCHEMA);
    let (store, old) = initial();
    let before = store.memory().as_bytes().to_vec();
    assert_eq!(
        Module::<v2::Memory>::open(&store).unwrap_err(),
        Error::SchemaMismatch
    );
    assert_eq!(store.memory().as_bytes(), before);
    assert_eq!(old.read(&store, |_, root| Ok(root.balance)), Ok(25));
}

#[test]
fn same_schema_semantic_conversion_runs_atomically_and_rejects_old_revision() {
    let (mut store, old) = initial();
    let baseline = store.stats().unwrap().live_resources;
    let child = old
        .read(&store, |_, root| Ok(root.control.resource()))
        .unwrap();
    let (new, cleanup) = PLAN
        .apply(&old, &mut store, WorkBudget::new(2, 8192))
        .unwrap();
    assert_eq!(
        cleanup.progress(&store).unwrap().phase,
        MigrationPhase::Cleanup
    );
    assert_eq!(old.read(&store, |_, _| Ok(())), Err(Error::StaleHandle));
    assert_eq!(
        Module::<v1::Memory>::open(&store).unwrap_err(),
        Error::SchemaMismatch
    );
    new.read(&store, |read, root| {
        assert_eq!(root.balance, 2500);
        assert_eq!(root.control.resource(), child);
        assert_eq!(root.control.get(read)?, 123);
        Ok(())
    })
    .unwrap();
    finish(&mut store);
    assert_eq!(store.stats().unwrap().live_resources, baseline);
    assert_eq!(store.stats().unwrap().retired_resources, 0);
    let new = Module::<v2::Memory>::open(&store).unwrap();
    assert_eq!(new.read(&store, |_, root| Ok(root.balance)), Ok(2500));
}

#[test]
fn same_schema_semantic_conversion_resumes_with_exact_source_and_target_revisions() {
    let (mut store, old) = initial();
    let baseline = store.stats().unwrap().live_resources;
    PLAN.begin(&old, &mut store).unwrap();
    reopen(&mut store);
    assert_eq!(
        support::call(&mut store, |store| old.update(store, |_, _| Ok(()))),
        Err(Error::Busy)
    );
    assert_eq!(
        Module::<v2::Memory>::open(&store).unwrap_err(),
        Error::SchemaMismatch
    );
    let wrong_revision =
        UpgradePlan::new(PLAN_ID, |_: &mut UpgradeContext<'_>, old: &v1::Memory| {
            Ok(v3::Memory {
                balance: old.balance * 100,
                control: old.control,
            })
        });
    let before = store.memory().as_bytes().to_vec();
    assert!(matches!(
        wrong_revision.open(&store),
        Err(Error::SchemaMismatch)
    ));
    let wrong_source_revision =
        UpgradePlan::new(PLAN_ID, |_: &mut UpgradeContext<'_>, old: &v2::Memory| {
            Ok(v3::Memory {
                balance: old.balance * 100,
                control: old.control,
            })
        });
    assert!(matches!(
        wrong_source_revision.open(&store),
        Err(Error::SchemaMismatch)
    ));
    assert_eq!(store.memory().as_bytes(), before);
    finish(&mut store);
    let new = Module::<v2::Memory>::open(&store).unwrap();
    assert_eq!(new.read(&store, |_, root| Ok(root.balance)), Ok(2500));
    assert_eq!(store.stats().unwrap().live_resources, baseline);
    assert_eq!(
        Module::<v1::Memory>::open(&store).unwrap_err(),
        Error::SchemaMismatch
    );
}
