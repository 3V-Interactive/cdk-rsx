use cdk_rsx_store::{HybridMemory, Storage, Store, StoreRead, StoreWrite, VecMemory};

#[test]
fn stable_child_placement_survives_reopen_and_later_admission() {
    let mut store = Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new())).unwrap();
    let workflows = crate::root::create(&mut store, ()).unwrap();
    workflows
        .update(&mut store, |app| app.admit(1, 3, b"first input"))
        .unwrap();

    let (retained, stable) = store.into_memory().into_parts();
    let mut store = Store::open(HybridMemory::new(
        VecMemory::from_bytes(retained.into_bytes()),
        VecMemory::from_bytes(stable.into_bytes()),
    ))
    .unwrap();
    let workflows = crate::root::open(&store).unwrap();
    workflows
        .update(&mut store, |app| {
            assert_eq!(
                app.memory.create(|tx| Ok(tx.current_storage()))?,
                Storage::Stable
            );
            app.admit(2, 3, b"later input")
        })
        .unwrap();

    let workflow = workflows.read(&store, |app| app.memory.get()).unwrap();
    let module =
        cdk_rsx_store::module::Module::<crate::root::memory::current::Memory>::open(&store)
            .unwrap();
    store
        .read(module.owner(), |read| {
            assert_eq!(read.storage(workflow.executions.id())?, Storage::Stable);
            for id in [1, 2] {
                let execution = workflow.executions.get(read, &id)?.unwrap();
                for resource in [
                    execution.input.resource_id(),
                    execution.nodes.id(),
                    execution.ready.id(),
                    execution.history.id(),
                ] {
                    assert_eq!(read.storage(resource)?, Storage::Stable);
                }
                for node in 0..3 {
                    assert_eq!(
                        read.storage(execution.nodes.get(read, &node)?.unwrap().resource())?,
                        Storage::Stable
                    );
                }
            }
            Ok(())
        })
        .unwrap();
}
