use cdk_rsx_store::{Catalog, ModuleMemory, catalog};

mod leaf {
    #[cdk_rsx_store::memory(owner = crate::leaf, data = u64)]
    pub struct Memory;
}

mod branch {
    cdk_rsx_store::module_children! { pub struct Children {
        leaves: cdk_rsx_store::ChildMap<u64, super::leaf::Memory>,
        other: cdk_rsx_store::ChildSlot<super::leaf::Memory>,
    } }
    #[cdk_rsx_store::memory(owner = crate::branch, data = (), children = Children)]
    pub struct Memory;
}

mod root {
    cdk_rsx_store::module_children! { pub struct Children {
        branch: cdk_rsx_store::ChildSlot<super::branch::Memory>,
        leaf: cdk_rsx_store::ChildSlot<super::leaf::Memory>,
    } }
    #[cdk_rsx_store::memory(owner = crate::root, data = (), children = Children)]
    pub struct Memory;
}

mod recursive {
    cdk_rsx_store::module_children! { pub struct Children {
        nodes: cdk_rsx_store::ChildMap<u64, Memory>,
    } }
    #[cdk_rsx_store::memory(owner = crate::recursive, data = u64, children = Children)]
    pub struct Memory;
}

mod first {
    #[cdk_rsx_store::memory(owner = crate::first, data = u64, contract = "same-identity", dependencies = [[1; 32]])]
    pub struct Memory;
}
mod changed_semantic {
    #[cdk_rsx_store::memory(owner = crate::changed_semantic, data = u64, contract = "same-identity", dependencies = [[2; 32]])]
    pub struct Memory;
}

mod hylix_first {
    #[cdk_rsx_store::memory(owner = crate::hylix_first, data = u64, hylix, contract = "same-hylix-identity")]
    pub struct Memory;
}
mod hylix_wider {
    #[cdk_rsx_store::memory(owner = crate::hylix_wider, data = u128, hylix, contract = "same-hylix-identity")]
    pub struct Memory;
}

mod generic {
    pub trait Meaning: cdk_rsx_store::NyxusData {
        const CONTRACT: [u8; 32];
    }
    #[repr(C)]
    pub struct First(pub u64);
    #[repr(C)]
    pub struct Changed(pub u64);
    unsafe impl cdk_rsx_store::NyxusData for First {
        const __NYXUS_POLICY: [u8; 32] = [0; 32];
    }
    unsafe impl cdk_rsx_store::NyxusData for Changed {
        const __NYXUS_POLICY: [u8; 32] = [0; 32];
    }
    impl Meaning for First {
        const CONTRACT: [u8; 32] = [1; 32];
    }
    impl Meaning for Changed {
        const CONTRACT: [u8; 32] = [2; 32];
    }

    #[cdk_rsx_store::memory(owner = crate::generic, data = T, dependencies = [T::CONTRACT])]
    pub struct Memory<T>
    where
        T: Meaning;

    // A parameter can affect interpretation without being physically saved.
    #[cdk_rsx_store::memory(owner = crate::generic, data = u64, dependencies = [T::CONTRACT])]
    pub struct Interpreted<T: Meaning>;

    #[cdk_rsx_store::memory(owner = crate::generic, data = [T; N], dependencies = [T::CONTRACT])]
    pub struct Array<T: Meaning = First, const N: usize = 2>;

    pub fn install(store: &cdk_rsx_store::Store) -> cdk_rsx_store::Actor<Memory<First>> {
        store
            .install(&Memory::<First>::KEY, |scope| {
                scope.create(&Memory::<First>::KEY, First(17))
            })
            .unwrap()
    }
    pub fn value(actor: &cdk_rsx_store::Actor<Memory<First>>) -> u64 {
        actor
            .read(|scope, root| Ok(root.read(scope, &Memory::<First>::KEY)?.0))
            .unwrap()
    }
}

mod hylix_generic {
    pub trait Meaning: cdk_rsx_engine_hylix::HylixValue {
        const CONTRACT: [u8; 32];
    }
    // Unsigned scalar meaning is the same; actual byte widths are certified
    // separately, even when the selected semantic dependency is equal.
    impl Meaning for u64 {
        const CONTRACT: [u8; 32] = [0; 32];
    }
    impl Meaning for u128 {
        const CONTRACT: [u8; 32] = [0; 32];
    }
    #[cdk_rsx_store::memory(owner = crate::hylix_generic, data = T, hylix, dependencies = [T::CONTRACT])]
    pub struct Memory<T>
    where
        T: Meaning;
}

#[test]
fn declaration_is_opaque_and_zero_size() {
    const LAYOUT: cdk_rsx_memory_abi::Physical = cdk_rsx_memory_abi::physical::<leaf::Memory>();
    assert!(LAYOUT.node_count() >= 2);
    assert_eq!(core::mem::size_of::<leaf::Memory>(), 0);
}

#[test]
fn rooted_closure_covers_nested_maps_deduplicates_and_terminates_cycles() {
    const ROOT: Catalog = catalog::<root::Memory>();
    const RECURSIVE: Catalog = catalog::<recursive::Memory>();
    assert_eq!(ROOT.module_count(), 3);
    assert_eq!(RECURSIVE.module_count(), 1);
    assert_ne!(ROOT.digest(&[]), RECURSIVE.digest(&[]));
    assert_eq!(ROOT.digest(&[]), ROOT.digest(&[]));
    assert_ne!(ROOT.digest(&[]), ROOT.digest(&[[99; 32]]));
}

#[test]
fn explicit_interpretation_dependency_changes_without_native_layout_change() {
    const FIRST: Catalog = catalog::<first::Memory>();
    const CHANGED: Catalog = catalog::<changed_semantic::Memory>();
    assert_eq!(
        first::Memory::physical_contract(),
        changed_semantic::Memory::physical_contract()
    );
    assert_ne!(FIRST.digest(&[]), CHANGED.digest(&[]));
}

#[test]
fn hylix_format_size_participates_beyond_equal_native_descriptors() {
    const FIRST: Catalog = catalog::<hylix_first::Memory>();
    const WIDER: Catalog = catalog::<hylix_wider::Memory>();
    assert_eq!(hylix_first::Memory::CONTRACT, hylix_wider::Memory::CONTRACT);
    assert_eq!(
        hylix_first::Memory::physical_contract(),
        hylix_wider::Memory::physical_contract()
    );
    assert_ne!(FIRST.digest(&[]), WIDER.digest(&[]));
}

#[test]
fn generic_keys_bind_exact_owner_and_monomorphized_layouts() {
    let store = cdk_rsx_store::Store::default();
    let actor = generic::install(&store);
    assert_eq!(generic::value(&actor), 17);
    const ARRAY: Catalog = catalog::<generic::Array>();
    assert_eq!(ARRAY.module_count(), 1);
    assert_ne!(
        generic::Array::<generic::First, 2>::physical_contract(),
        generic::Array::<generic::First, 3>::physical_contract()
    );
}

#[test]
fn generic_semantic_dependencies_change_equal_physical_contracts() {
    type First = generic::Memory<generic::First>;
    type Changed = generic::Memory<generic::Changed>;
    const FIRST: Catalog = catalog::<First>();
    const CHANGED: Catalog = catalog::<Changed>();
    assert_eq!(First::physical_contract(), Changed::physical_contract());
    assert_ne!(FIRST.digest(&[]), CHANGED.digest(&[]));
    const INTERPRETED: Catalog = catalog::<generic::Interpreted<generic::First>>();
    assert_eq!(INTERPRETED.module_count(), 1);
}

#[test]
fn generic_hylix_record_size_is_not_the_native_descriptor_size() {
    type First = hylix_generic::Memory<u64>;
    type Wider = hylix_generic::Memory<u128>;
    const FIRST: Catalog = catalog::<First>();
    const WIDER: Catalog = catalog::<Wider>();
    assert_eq!(First::physical_contract(), Wider::physical_contract());
    assert_ne!(FIRST.digest(&[]), WIDER.digest(&[]));
}

// Keep the declaration file and owner identity identical. Only the imported
// alias changes, so the owner must capture its source even at equal width.
#[path = "catalog/signed.rs"]
mod signed;
#[path = "catalog/unsigned.rs"]
mod unsigned;

#[derive(cdk_rsx_engine_hylix::Codec, cdk_rsx_engine_hylix::HylixValue)]
struct Row<T> {
    value: T,
}

#[cdk_rsx_store::memory(
    owner = crate, key = FIRST_KEY, hylix, data = Row<unsigned::Number>,
    contract = "row-v1", sources = [include_str!("catalog/unsigned.rs")]
)]
struct UnsignedRow;

#[cdk_rsx_store::memory(
    owner = crate, key = SECOND_KEY, hylix, data = Row<signed::Number>,
    contract = "row-v1", sources = [include_str!("catalog/signed.rs")]
)]
struct SignedRow;

#[test]
fn owner_sources_pin_the_scalar_alias_inside_a_generic_hylix_record() {
    const FIRST: Catalog = catalog::<UnsignedRow>();
    const SECOND: Catalog = catalog::<SignedRow>();
    assert_eq!(
        UnsignedRow::physical_contract(),
        SignedRow::physical_contract()
    );
    assert_ne!(UnsignedRow::CONTRACT, SignedRow::CONTRACT);
    assert_ne!(FIRST.digest(&[]), SECOND.digest(&[]));
}
