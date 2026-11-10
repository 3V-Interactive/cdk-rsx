//! Concise declarations retain the ordinary owner-private module contract.
use cdk_rsx_store::{Actor, Catalog, ModuleMemory, Store, catalog};

mod ordinary {
    use cdk_rsx_store::{Detached, ModuleRef, Result, Scope};

    #[cdk_rsx_store::memory(owner = crate::ordinary, data = u64)]
    pub struct Memory;

    pub fn create<'s>(scope: &Scope<'s>, value: u64) -> Result<Detached<'s, Memory>> {
        scope.create(&KEY, value)
    }

    pub fn read(memory: ModuleRef<Memory>, scope: &impl cdk_rsx_store::Access) -> Result<u64> {
        Ok(*memory.read(scope, &KEY)?)
    }
}

mod generic {
    use cdk_rsx_store::{Detached, ModuleRef, NyxusData, Result, Scope};

    pub trait Meaning: NyxusData {
        const POLICY: [u8; 32];
    }
    impl Meaning for u64 {
        const POLICY: [u8; 32] = [17; 32];
    }
    impl Meaning for u128 {
        const POLICY: [u8; 32] = [19; 32];
    }

    #[cdk_rsx_store::memory(owner = crate::generic, data = T, dependencies = [T::POLICY])]
    pub struct Memory<T: Meaning>;

    pub fn create<'s, T: Meaning>(scope: &Scope<'s>, value: T) -> Result<Detached<'s, Memory<T>>> {
        scope.create(&Memory::<T>::KEY, value)
    }

    pub fn read(memory: ModuleRef<Memory<u64>>, scope: &impl cdk_rsx_store::Access) -> Result<u64> {
        Ok(*memory.read(scope, &Memory::<u64>::KEY)?)
    }
}

trait Select {
    type Memory: ModuleMemory;
}
struct Selected;
impl Select for Selected {
    type Memory = generic::Memory<u64>;
}

mod root {
    use super::*;
    use cdk_rsx_store::{Result, Scope};

    const POLICY: [u8; 32] = [23; 32];
    const RULES: &str = "frozen extra interpretation input";

    cdk_rsx_store::module_memory! {
        owner = crate::root,
        data = u64,
        sources = [RULES],
        dependencies = [POLICY];
        pub struct Memory;
        pub struct Children {
            ordinary: ordinary::Memory,
            selected: <Selected as Select>::Memory,
        }
    }

    pub fn install(store: &Store) -> Actor<Memory> {
        store
            .install(&KEY, |scope| {
                let root = scope.create(&KEY, 5)?;
                let children = root.reference().children(scope, &KEY)?;
                children
                    .ordinary
                    .attach(scope, ordinary::create(scope, 7)?)?;
                children
                    .selected
                    .attach(scope, generic::create(scope, 11u64)?)?;
                Ok(root)
            })
            .unwrap()
    }

    pub fn total(actor: &Actor<Memory>) -> u64 {
        actor
            .read(|scope, root| {
                let children = root.children(scope, &KEY)?;
                Ok(*root.read(scope, &KEY)?
                    + ordinary::read(children.ordinary.reference(scope)?.unwrap(), scope)?
                    + generic::read(children.selected.reference(scope)?.unwrap(), scope)?)
            })
            .unwrap()
    }

    pub fn replace_selected(actor: &Actor<Memory>) -> Result<()> {
        actor.with(|scope: &Scope<'_>, root| {
            root.children(scope, &KEY)?
                .selected
                .attach(scope, generic::create(scope, 29u64)?)?;
            Ok(())
        })
    }

    pub const EXPECTED: [u8; 32] = cdk_rsx_store::__private::semantic_contract(
        concat!(module_path!(), "::Memory"),
        &[include_str!("module_memory.rs"), RULES],
        &[cdk_rsx_store::__private::MODULE_MEMORY_POLICY, POLICY],
    );
}

mod alternate {
    cdk_rsx_store::module_memory! {
        owner = crate::alternate,
        data = (),
        dependencies = [];
        pub struct Memory;
        pub struct Children {
            ordinary: super::ordinary::Memory,
            selected: super::generic::Memory<u128>,
        }
    }
}

#[test]
fn concrete_and_projected_generic_children_keep_exact_catalogs() {
    const ROOT: Catalog = catalog::<root::Memory>();
    const ALTERNATE: Catalog = catalog::<alternate::Memory>();
    assert_eq!(ROOT.module_count(), 3);
    assert_eq!(ALTERNATE.module_count(), 3);
    assert_ne!(ROOT.digest(&[]), ALTERNATE.digest(&[]));
    assert_eq!(core::mem::size_of::<root::Memory>(), 0);
    assert_eq!(<root::Memory as ModuleMemory>::CONTRACT, root::EXPECTED);
}

#[test]
fn generated_slots_share_one_scope_and_keep_child_services_private() {
    let actor = root::install(&Store::default());
    assert_eq!(root::total(&actor), 23);
    root::replace_selected(&actor).unwrap();
    assert_eq!(root::total(&actor), 41);
}
