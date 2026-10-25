#![cfg(feature = "derive")]

mod support;
use cdk_rsx_store::codec::{BoundedString, to_bytes};
use cdk_rsx_store::collections::cell::Cell;
use cdk_rsx_store::module::Module;
use cdk_rsx_store::{Codec, Error, Persistent, Record, Store, VecMemory};

mod original {
    pub mod v1 {
        use super::super::*;

        // Child records describe a representation without declaring a module
        // version or registering an independent root.
        #[derive(Debug, PartialEq, Persistent)]
        pub struct Inventory {
            pub title: BoundedString<32>,
            pub quantity: Cell<u64>,
        }

        #[derive(Debug, PartialEq, Persistent, cdk_rsx_store::MemoryContract)]
        pub struct Memory {
            pub inventory: Inventory,
            pub enabled: bool,
        }
    }
}

mod relocated {
    pub mod v1 {
        use super::super::*;

        #[derive(Debug, PartialEq, Persistent)]
        pub struct Stock {
            pub quantity: Cell<u64>,
            pub title: BoundedString<32>,
        }

        #[derive(Debug, PartialEq, Persistent, cdk_rsx_store::MemoryContract)]
        pub struct ActorStore {
            pub enabled: bool,
            pub inventory: Stock,
        }
    }
}

#[derive(Debug, PartialEq, Persistent)]
struct Entry {
    title: BoundedString<32>,
    count: u64,
}

#[derive(Debug, PartialEq, Persistent)]
struct ReorderedEntry {
    count: u64,
    title: BoundedString<32>,
}

#[derive(Debug, PartialEq, Persistent)]
struct RenamedField {
    name: BoundedString<32>,
    count: u64,
}

#[derive(Debug, PartialEq, Persistent)]
struct ChangedType {
    title: BoundedString<32>,
    count: i64,
}

#[derive(Debug, PartialEq, Persistent)]
struct ChangedBound {
    title: BoundedString<64>,
    count: u64,
}

#[derive(Debug, PartialEq, Persistent)]
struct Envelope<T> {
    entry: T,
}

#[derive(Debug, PartialEq, Persistent)]
enum State {
    Waiting,
    Ready(Entry),
}

#[derive(Debug, PartialEq, Persistent)]
enum RelocatedState {
    Ready(ReorderedEntry),
    Waiting,
}

#[derive(Debug, PartialEq, Persistent)]
struct IncompatibleRoot {
    unrelated: u64,
}

impl cdk_rsx_store::MemoryContract for IncompatibleRoot {
    const VERSION: u32 = 1;
}

#[test]
fn type_names_and_field_order_do_not_change_representation_or_metadata() {
    let original = Entry {
        title: "matching shape".try_into().unwrap(),
        count: 37,
    };
    let renamed = ReorderedEntry {
        count: 37,
        title: "matching shape".try_into().unwrap(),
    };
    assert_eq!(Entry::SCHEMA, ReorderedEntry::SCHEMA);
    assert_eq!(Entry::MAX_SIZE, ReorderedEntry::MAX_SIZE);
    assert_eq!(Entry::schema(), ReorderedEntry::schema());
    assert_eq!(to_bytes(&original).unwrap(), to_bytes(&renamed).unwrap());
    assert_eq!(
        ReorderedEntry::decode(&to_bytes(&original).unwrap()).unwrap(),
        renamed
    );
    assert_eq!(
        Entry::decode(&to_bytes(&renamed).unwrap()).unwrap(),
        original
    );
}

#[test]
fn nested_representation_depends_on_child_shape_not_child_rust_type() {
    let old = Envelope {
        entry: Entry {
            title: "nested".try_into().unwrap(),
            count: 51,
        },
    };
    let new = Envelope {
        entry: ReorderedEntry {
            title: "nested".try_into().unwrap(),
            count: 51,
        },
    };
    assert_eq!(
        Envelope::<Entry>::SCHEMA,
        Envelope::<ReorderedEntry>::SCHEMA
    );
    assert_eq!(to_bytes(&old).unwrap(), to_bytes(&new).unwrap());
    assert_eq!(
        Envelope::<ReorderedEntry>::decode(&to_bytes(&old).unwrap()).unwrap(),
        new
    );
}

#[test]
fn variant_order_and_enum_type_name_do_not_change_representation() {
    assert_eq!(State::SCHEMA, RelocatedState::SCHEMA);
    assert_eq!(State::schema(), RelocatedState::schema());
    let old = State::Ready(Entry {
        title: "ready".try_into().unwrap(),
        count: 9,
    });
    let expected = RelocatedState::Ready(ReorderedEntry {
        title: "ready".try_into().unwrap(),
        count: 9,
    });
    assert_eq!(
        RelocatedState::decode(&to_bytes(&old).unwrap()).unwrap(),
        expected
    );
    assert_eq!(
        to_bytes(&State::Waiting).unwrap(),
        to_bytes(&RelocatedState::Waiting).unwrap()
    );
}

#[test]
fn field_name_type_and_bound_changes_are_incompatible_even_for_small_values() {
    let bytes = to_bytes(&Entry {
        title: "fits both bounds".try_into().unwrap(),
        count: 4,
    })
    .unwrap();
    // Same-sized u64/i64 and a value fitting both string bounds must still
    // reject the old representation: they declare different contracts.
    for fingerprint in [
        RenamedField::SCHEMA,
        ChangedType::SCHEMA,
        ChangedBound::SCHEMA,
    ] {
        assert_ne!(Entry::SCHEMA, fingerprint);
    }
    assert_eq!(RenamedField::decode(&bytes), Err(Error::SchemaMismatch));
    assert_eq!(ChangedType::decode(&bytes), Err(Error::SchemaMismatch));
    assert_eq!(ChangedBound::decode(&bytes), Err(Error::SchemaMismatch));
}

#[test]
fn nested_child_contract_changes_propagate_to_parent_representation() {
    let bytes = to_bytes(&Envelope {
        entry: Entry {
            title: "child".try_into().unwrap(),
            count: 7,
        },
    })
    .unwrap();
    assert_ne!(Envelope::<Entry>::SCHEMA, Envelope::<ChangedType>::SCHEMA);
    assert_eq!(
        Envelope::<ChangedType>::decode(&bytes),
        Err(Error::SchemaMismatch)
    );
}

#[test]
fn root_reopens_after_type_and_module_rename_with_unchanged_child_handles() {
    let mut store = Store::format(VecMemory::new()).unwrap();
    let original = Module::<original::v1::Memory>::create(&mut store, |write| {
        Ok(original::v1::Memory {
            inventory: original::v1::Inventory {
                title: "apples".try_into().unwrap(),
                quantity: Cell::new(write, 12)?,
            },
            enabled: true,
        })
    })
    .unwrap();
    let child = original
        .read(&store, |_, root| Ok(root.inventory.quantity.resource()))
        .unwrap();
    let mut store = Store::open(store.into_memory()).unwrap();
    let renamed = Module::<relocated::v1::ActorStore>::open(&store).unwrap();
    assert_eq!(original.owner(), renamed.owner());
    assert_eq!(original.generation(), renamed.generation());
    renamed
        .read(&store, |read, root| {
            assert_eq!(root.inventory.title.as_ref(), "apples");
            assert_eq!(root.inventory.quantity.resource(), child);
            assert_eq!(root.inventory.quantity.get(read)?, 12);
            assert!(root.enabled);
            Ok(())
        })
        .unwrap();
    renamed
        .update(&mut store, |write, root| {
            root.inventory.quantity.set(write, 29)?;
            root.enabled = false;
            Ok(())
        })
        .unwrap();
    let store = Store::open(store.into_memory()).unwrap();
    let original = Module::<original::v1::Memory>::open(&store).unwrap();
    assert_eq!(
        original.read(&store, |read, root| {
            Ok((root.inventory.quantity.get(read)?, root.enabled))
        }),
        Ok((29, false))
    );
}

#[test]
fn a_default_root_is_unique_regardless_of_rust_type_or_structural_schema() {
    let mut store = Store::format(VecMemory::new()).unwrap();
    Module::<original::v1::Memory>::create(&mut store, |write| {
        Ok(original::v1::Memory {
            inventory: original::v1::Inventory {
                title: "existing".try_into().unwrap(),
                quantity: Cell::new(write, 16)?,
            },
            enabled: true,
        })
    })
    .unwrap();
    let before = store.memory().as_bytes().to_vec();
    let renamed = support::call(&mut store, |store| {
        Module::<relocated::v1::ActorStore>::create(store, |_| {
            panic!("a renamed type must not initialize a second default root")
        })
    });
    assert_eq!(renamed.unwrap_err(), Error::AlreadyExists);
    let incompatible = support::call(&mut store, |store| {
        Module::<IncompatibleRoot>::create(store, |_| {
            panic!("a different schema must not initialize a second default root")
        })
    });
    assert_eq!(incompatible.unwrap_err(), Error::AlreadyExists);
    assert_eq!(store.memory().as_bytes(), before);
}

#[test]
fn a_structural_root_mismatch_is_read_only_and_never_resets_state() {
    let mut store = Store::format(VecMemory::new()).unwrap();
    let root =
        Module::<IncompatibleRoot>::create(&mut store, |_| Ok(IncompatibleRoot { unrelated: 103 }))
            .unwrap();
    let before = store.memory().as_bytes().to_vec();
    assert_eq!(
        Module::<original::v1::Memory>::open(&store).unwrap_err(),
        Error::SchemaMismatch
    );
    assert_eq!(store.memory().as_bytes(), before);
    assert_eq!(root.read(&store, |_, root| Ok(root.unrelated)), Ok(103));
    let store = Store::open(store.into_memory()).unwrap();
    assert_eq!(
        Module::<IncompatibleRoot>::open(&store)
            .unwrap()
            .read(&store, |_, root| Ok(root.unrelated)),
        Ok(103)
    );
}
