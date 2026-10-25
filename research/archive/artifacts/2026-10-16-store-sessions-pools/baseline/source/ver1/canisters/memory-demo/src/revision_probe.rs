//! An unchanged structural schema still needs an explicit module revision when
//! its meaning changes. This fixture survives a real retained binary upgrade.
use super::{checked, reply, store};
use cdk_rsx_store::module::{MigrationPhase, Module, UpgradeContext, UpgradePlan, WorkBudget};
use cdk_rsx_store::{Codec, Error, MemoryContract, Persistent, Result, StoreWrite};

mod v1 {
    use super::*;
    #[derive(Persistent, MemoryContract)]
    pub(super) struct Memory {
        // Amount in cents.
        pub amount: u64,
    }
}
mod v2 {
    use super::*;
    #[derive(Persistent, MemoryContract)]
    pub(super) struct Memory {
        // Amount in tenths of a cent; identical representation, new meaning.
        pub amount: u64,
    }
}

const NAME: &str = "semantic-revision";
const PLAN: UpgradePlan<v1::Memory, v2::Memory> = cdk_rsx_store::upgrade_plan!(
    v1::Memory => v2::Memory,
    convert,
    sources = ["src/revision_probe.rs"],
);

fn convert(_: &mut UpgradeContext<'_>, old: &v1::Memory) -> Result<v2::Memory> {
    Ok(v2::Memory {
        amount: old.amount * 10,
    })
}

#[unsafe(export_name = "canister_update revision_probe_init")]
pub extern "C" fn init() {
    assert_eq!(v1::Memory::SCHEMA, v2::Memory::SCHEMA);
    assert_eq!(v1::Memory::VERSION, 1);
    assert_eq!(v2::Memory::VERSION, 2);
    let mut k = store();
    checked(Module::create_named(&mut k, NAME, |_| {
        Ok(v1::Memory { amount: 1250 })
    }));
    assert!(matches!(
        Module::<v2::Memory>::open_named(&k, NAME),
        Err(Error::SchemaMismatch)
    ));
    reply(&[1]);
}

#[unsafe(export_name = "canister_update revision_probe_apply")]
pub extern "C" fn apply() {
    let mut k = store();
    let source = checked(Module::<v1::Memory>::open_named(&k, NAME));
    assert_eq!(checked(source.read(&k, |_, root| Ok(root.amount))), 1250);
    assert!(matches!(
        Module::<v2::Memory>::open_named(&k, NAME),
        Err(Error::SchemaMismatch)
    ));
    let live_before = checked(k.stats()).live_resources;
    let (target, cleanup) = checked(PLAN.apply(&source, &mut k, WorkBudget::new(2, 4096)));
    assert_eq!(checked(target.read(&k, |_, root| Ok(root.amount))), 12500);
    assert!(matches!(
        source.read(&k, |_, _| Ok(())),
        Err(Error::StaleHandle)
    ));
    assert!(matches!(
        Module::<v1::Memory>::open_named(&k, NAME),
        Err(Error::SchemaMismatch)
    ));
    let mut complete = false;
    for _ in 0..128 {
        if checked(cleanup.step(&mut k, WorkBudget::new(2, 4096))).phase == MigrationPhase::Complete
        {
            complete = true;
            break;
        }
    }
    assert!(complete);
    for _ in 0..128 {
        if checked(k.stats()).retired_resources == 0 {
            break;
        }
        checked(k.write(target.owner(), |write| write.reclaim_step(2)));
    }
    assert_eq!(checked(k.stats()).retired_resources, 0);
    assert_eq!(checked(k.stats()).live_resources, live_before);
    assert!(matches!(PLAN.open_named(&k, NAME), Err(Error::NotFound)));
    let reopened = checked(Module::<v2::Memory>::open_named(&k, NAME));
    reply(&checked(reopened.read(&k, |_, root| Ok(root.amount))).to_le_bytes());
}
