use cdk_rsx_store::{Catalog, catalog};

mod owner {
    use cdk_rsx_engine_minima::{Arena, BLOCK_BYTES, Collection, Root};
    use cdk_rsx_engine_nyxus::NyxusData;
    use cdk_rsx_platform::memory::VecMemory;
    use cdk_rsx_store::Store;

    #[repr(C)]
    #[derive(NyxusData)]
    pub struct Data {
        root: Root,
        collection: Collection,
    }

    #[cdk_rsx_store::memory(owner = crate::owner, dependencies = [cdk_rsx_engine_minima::MINIMA_POLICY])]
    pub struct Memory;

    pub fn exercise() {
        let mut arena = Arena::format(VecMemory::new()).unwrap();
        let root = arena.root();
        let collection = Collection::new(&mut arena).unwrap();
        let store = Store::default();
        let actor = store
            .install(&KEY, |scope| {
                scope.create(
                    &KEY,
                    Data {
                        root: root.clone(),
                        collection,
                    },
                )
            })
            .unwrap();
        actor
            .with(|scope, owner| {
                let mut data = owner.write(scope, &KEY)?;
                data.collection.ensure_nodes(&mut arena, 37 * 16).unwrap();
                for index in 0..37u64 {
                    data.collection
                        .write_at(&mut arena, index * BLOCK_BYTES, &[index as u8 + 1])
                        .unwrap();
                }
                data.collection.truncate_nodes(&mut arena, 13 * 16).unwrap();
                data.collection.ensure_nodes(&mut arena, 17 * 16).unwrap();
                for index in 0..17u64 {
                    let mut byte = [255];
                    data.collection
                        .read_at(&arena, index * BLOCK_BYTES, &mut byte)
                        .unwrap();
                    assert_eq!(byte, [if index < 13 { index as u8 + 1 } else { 0 }]);
                }
                assert_eq!(data.root.allocated_blocks(), 17);
                data.collection.truncate_nodes(&mut arena, 0).unwrap();
                assert_eq!(data.root.allocated_blocks(), 0);
                Ok(())
            })
            .unwrap();
    }
}

// Force native ABI admission of the complete owner/private directory graph.
// This catches unsupported carriers before the actual Wasm contract build.
const CATALOG: Catalog = catalog::<owner::Memory>();

#[test]
fn collection_owner_compiles_its_complete_native_memory_contract() {
    assert_eq!(CATALOG.module_count(), 1);
    let _ = CATALOG.digest(&[]);
    owner::exercise();
}
